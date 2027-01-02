# spacedub — spec

Written 2026-12-26. Status: milestones 1 to 4 and the bonus list
([section 16](#16-from-outside)) are built, and only milestone 1 has been
heard (see [`STATE.md`](STATE.md)). The reasoning
behind these choices is in [`brief.md`](brief.md). This file says what gets
built.

## 1. What it is

A machine that plays dub continuously on Eli's Linux desktop. It generates a
full synthesized reggae band internally and dubs it live through a simulated
mixing desk. What you hear is what the desk lets through.

The sound, in Eli's words: **deep, throbbing, relentless, psychedelic, chill.**
The model is Zion's dub in *Neuromancer*, which never stops. Stylistically it
sits closer to Rhythm & Sound than to King Tubby, at Ghost Dubs weight.

There is no single target track. The references in [section 12](#12-references)
are for calibration, and the sound gets found by iterating.

### Goals

- Sounds good for hours through the big subwoofer, pushed hard.
- The band is synthesized, every voice. Two things in the output are not
  made from nothing, both asked for by Eli on 2026-12-26 and both kept at
  the edge of the mix ([section 16](#16-from-outside)): pieces of what he
  records on his phone, heard in the echo, and the day's headlines, which
  only shape a synthesized chord and are never heard themselves. No
  records and no sample packs.
- The composition is a function of the wall clock, so starting the machine
  joins a broadcast that has in effect always been playing.
- Eli can listen and turn dials from his phone over Tailscale, with the
  speakers silent.

### Not in version one

- Samples of records or instruments in the output. Eli's position was
  "limited, or no to start". What he has since asked for is his own
  microphone and a vocoder ([section 16](#16-from-outside)), each on a
  desk strip of its own.
- Streaming to the rest of the house.
- A dedicated subwoofer output channel. The desktop has one stereo analog out.
- Any GUI on the desktop itself. The phone panel is the only interface.

## 2. Decisions so far

| Question | Decision |
| --- | --- |
| Style axis | Lean Rhythm & Sound. Start with roots structure (full riddim, skank, one-drop / rockers / steppers) and adjust by ear. |
| Samples | No records or sample packs in the output. Real records allowed as development input. Eli's own phone recordings and vocoded headlines since 2026-12-26 (section 16). |
| Voices | Yes, synthesized. |
| Playback | Desktop only, through the big sub. |
| Remote | Phone listening and a control panel, private to the tailnet. |
| Clock-driven composition | Yes, from the start. |
| Synthesis engine | SuperCollider, with Faust for the spring (and any custom oversampled DSP that needs single-sample feedback). |

## 3. The playback chain

What the machine found on the desktop (2026-12-26):

- Ubuntu 26.04, PipeWire at 48 kHz, 24 cores.
- One output: the motherboard's analog stereo out.
- **Easy Effects and a `bassboost` filter chain are in the audio graph.** The
  engine must connect straight to the hardware sink and bypass both, or the
  bass gets processed twice by something outside the project's control.

What Eli described downstream:

```
desktop analog out
  -> Fosi P4 preamp (gain switch, bass and treble knobs)
       -> Rockville RPA9 power amp, bridged (800 W RMS @ 8 ohm), volume dial, no crossover
            -> big passive subwoofer, ported, 15", 8 ohm, 32–130 Hz, 250 W RMS
       -> speaker amp with an adjustable low-pass / high-pass filter
            -> two medium speakers, each with a small sub
```

Consequences:

- **The engine does its own bass management.** With no crossover, the sub and
  the speakers get the same full-range signal. The engine keeps everything
  below about 100 Hz mono and decides exactly what goes down there.
- **High-pass the medium speakers at the amp.** Eli is willing to set this
  up. Starting point: high-pass around 80 Hz, tuned during calibration. The
  big sub then owns the bottom octaves alone, the medium speakers stop
  spending their headroom on bass they cannot do well, and the sub can be
  pushed harder without the mains distorting first.
- **The sub's level is its amp's volume dial.** It is set during calibration
  and its position recorded. The sub still receives a full-range signal, so
  the engine keeps what it sends above the bass range clean.
- **The hardware is set once and left.** Preamp bass and treble, preamp gain,
  the sub dial and the amp's filter. If those move, every tuning decision
  moves with them. The settings get written down in this repo, along with
  what they were before, so any change can be undone.
- **A steep subsonic filter (expected around 30–34 Hz, matching the sub's
  32 Hz rated floor) and a limiter sit on the output** to protect the sub
  and the headroom. The exact filter frequency comes out of calibration.

### The sub gets a full-range signal

**Update 2026-12-26: the sub amp has a 150 Hz low-pass after all.** Eli
found it while dubbing. Whether it is switched in, and how steep it is, is
not recorded yet. If it is in, the bleed described below is mostly dealt
with in hardware and the crossover in section 15 may not be needed. The
rest of this section is what was believed before.

Neither the preamp nor the RPA9 has a low-pass, so mids and highs reach the
sub. Decided 2026-12-26: **start with it as it is and listen.**

- The engine keeps its own output above the bass range clean, and the sub's
  natural roll-off does the rest.
- In dub, the snare, chord stabs, spring, and echo carry heavy 150–800 Hz
  energy where a large woofer still projects loudly and spends amp headroom,
  so Milestone 0 calibration checks mid-band bleed explicitly.
- If the bass turns out muddy or the sub is easy to locate by ear, the next
  things to try, in order:
  1. A cheap inline passive RCA low-pass (e.g. 70–100 Hz FMOD) or a small
     active crossover in front of the RPA9. Fixes it for both spacedub and
     the home theater without touching Linux's audio profile.
  2. A dedicated subwoofer output from the desktop's surround jacks,
     low-passed in software. Cleanest control, but it changes the desktop's
     audio profile and cabling, so it touches the home theater.

### Protecting the sub

The driver is a **15" 8-ohm ported sub rated 32–130 Hz, 250 W RMS**, driven
by a **bridged Rockville RPA9 (rated 800 W RMS @ 8 ohms)** with no limiter —
more than 3× the driver's thermal rating. (Note: a single unbridged RPA9
channel is rated 250 W RMS @ 8 ohms, an exact match if a hardware thermal
ceiling is ever wanted.) Sustained low sine bass played for hours is both an
**excursion** hazard and a **thermal** hazard (low crest factor, which a peak
limiter alone does not bound). So:

- **Calibration finds the limits by ear, from quiet upward.** The sweep
  starts at low level. The lowest usable frequency is where output drops
  away or the driver starts to sound strained, and the subsonic filter goes
  just below it (expected around 30–34 Hz given the 32 Hz spec; bass roots
  will likely sit in the sweet spot from D1 / 36.7 Hz up to A1 / 55 Hz).
  Calibration sweeps (20–120 Hz) may bypass the subsonic filter *only* under
  a hard-capped low calibration gain and behind a UI safety unlock.
- **Until calibration is done, the subsonic filter sits at a conservative
  35 Hz** and the limiter ceiling is low.
- **Calibrated 2026-12-26: the filter stays at 35 Hz, with a sharper
  knee.** 39 Hz was the lowest tone Eli heard well through the first filter
  shape, which was 9 dB down at its corner. The port tuning could not be
  found by hand, so the corner was not lowered. At Eli's word the shape
  became a 6th-order Butterworth instead: still 36 dB/oct below 35 Hz, but
  only 2 dB down at D1. **The lowest bass root is D1 (36.7 Hz).** Nothing
  below it is used.
- **The box is ported.** Below the port's tuning frequency the driver is
  unloaded and can be damaged with little audible warning. Calibration finds
  the tuning by ear and by hand: sweeping down, the air moving at the port
  is strongest at tuning, and below it the port goes quiet while the cone
  visibly moves much more. The subsonic filter is steep (36 dB/oct) and sits
  at or just above that frequency. Nothing the engine plays goes below it.
- **The riddim generator never picks a root below the filter.** The lowest
  bass note is set by this sub, not by taste.
- **Thermal guard and crash watchdog.** The master bus includes a gentle
  sub-band RMS ceiling in addition to the brickwall peak limiter. `sclang`
  sends a periodic heartbeat to `scsynth`; if it stops for more than 2 s
  (hang or crash), `scsynth` ramps speaker output to zero so a stuck bass
  note or runaway echo cannot sit on the bridged amp.
- "Push it hard" is the goal, and it is reached by raising the ceiling in
  steps after calibration, not by starting there.
- **All of this protects the sub from the engine only.** Films and every
  other app reach the bridged amp through Easy Effects and the bass boost,
  with none of these filters. That is how it already was, and the sub dial
  is the only protection there.

### Sharing the system with the home theater

The same desktop and speakers are Eli's home theater. That must keep working
exactly as it does now.

- **The engine changes nothing system-wide.** It does not touch the default
  output, the PipeWire sample rate or buffer settings, Easy Effects, or the
  bass boost. It adds one stream of its own and connects it to the hardware.
- **Other apps are unaffected.** Films and everything else keep going through
  Easy Effects and the bass boost as before, and PipeWire mixes the two at
  the hardware.
- **System volume check.** Milestone 0 verifies whether Ubuntu's volume keys
  control Easy Effects or the raw ALSA hardware sink — if they move the raw
  sink, the engine's software ceiling is only fixed relative to digital
  0 dBFS, and that gets documented alongside the hardware knobs.
  Found 2026-12-26: the keys move the raw ALSA sink's hardware mixer, which
  scales everything linked to the sink, the engine included.
- **The main volume is the engine's volume** (Eli's word, 2026-12-26). The
  engine has no speaker volume and no ceiling of its own: its output
  reaches the sink peaking at the limiter and the volume keys scale it, as
  they do any other app. It first cancelled the keys out and had a slider
  on the panel, but that left it 13 dB or more under a record at the same
  knob settings, and the preamp gain that made up for it hissed. Every
  limit in `config/safety.yaml` is now in dBFS before the main volume, the
  calibration tones included, so calibration is valid for the main volume
  it was done at and the hardware knob positions together.
- **Hardware changes are shared.** The amp's high-pass, the sub dial and the
  preamp knobs affect films too. A high-pass on the mains with the big sub
  carrying the bass is a normal home theater arrangement, but Eli should
  check a film after setting it. If the theater sounds worse, the theater
  wins and the engine adapts in software.
- **Yield.** The engine watches for other apps playing audio and fades its
  speaker output to silence while they do, then fades back after they have
  been quiet for a while. To avoid cutting out on notification dings or brief
  previews, Yield ignores system event streams and requires sustained audio
  (~1–2 s active) before fading out, and ~5–10 s of quiet before fading back
  in. The stream to the phone keeps going. This is on by default and can be
  switched off in the panel.

### Calibration

A page in the control panel (behind a safety unlock), used once at the start
and again if the room or gear changes:

- Sine tones and a slow sweep from 20 to 120 Hz, to find where the sub stops
  being useful, where the port is tuned, and where the room booms.
- Mid-band check tones (200, 400, 800 Hz) to hear how much midrange the sub
  bleeds without a hardware low-pass.
- Pink noise for setting the sub's level against the speakers.
- A left / right balance on the speaker output, to check that both
  channels reach the sub. It sits after the mono stage, only turns a
  channel down, and goes back to both when the page locks.
- The results go in a `calibration` file: lowest usable frequency, problem
  frequencies, preamp and amp settings (and baseline home-theater positions).
  The riddim generator reads it when choosing keys.

## 4. Architecture

Three processes, each a systemd user service.

| Process | Job | Built with |
| --- | --- | --- |
| **Engine** | All sound and all musical decisions | SuperCollider (`scsynth` + `sclang`), headless |
| **Panel** | Web page with dials, OSC bridge, PipeWire Yield watcher | Python, one static HTML page, WebSocket to OSC |
| **Stream** | Encodes the engine's phone bus over HTTP | ffmpeg as a JACK client under `pw-jack`, with a small Python relay |

- The engine is one language on purpose. Sequencing, the desk and the
  conductor all live in `sclang`.
- **`scsynth` exposes 4 output channels.** Channels 1–2 connect straight to
  the hardware ALSA sink (Yield fade, sub-calibrated filter
  and ceiling, watchdog). Channels 3–4 link to `ffmpeg`'s own JACK input
  ports for the phone stream, always live regardless of speaker mute or
  Yield. There is no virtual sink: one would show up in the desktop's list
  of output devices, and this way nothing new does.
- **Links are made by name.** `scsynth` connects itself to nothing. The
  engine runs `scripts/link.sh` every 3 seconds, so links return after any
  process restarts. `link_speakers` in `config/system.yaml` decides whether
  outputs 1–2 are linked to the hardware at all.
- **The stream is MP3**, 192 kb/s. `ffmpeg` serves one HTTP client at a
  time, so `panel/stream_relay.py` reads its output and relays it to any
  number of listeners.
- The panel talks to the engine over OSC on localhost and monitors PipeWire
  for other active audio streams to drive Yield. The engine works with the
  panel stopped, with one cost: Yield lives in the panel, so with the panel
  down the engine plays over films. The panel service restarts itself
  automatically for that reason.
- **HTTPS.** `scripts/serve-https.sh` puts `tailscale serve` in front of
  the panel: `https://<machine name>:8448/`, tailnet only. The phone's
  microphone needs it, and it is the address for the home screen. The
  stream is offered through the panel at `/stream.mp3` for that address,
  because a secure page may not play a plain HTTP stream.
- The panel and stream bind to the Tailscale address only, and the panel
  to localhost as well, which is where `tailscale serve` reaches it.
  Nothing listens on the LAN or the internet, with one exception that
  cannot be configured away: `sclang` opens its UDP ports (57120 and 57141) on every interface.
  The engine's OSC handlers ignore anything not sent from 127.0.0.1.
- **The kitchen.** "Kitchen only" on the Listen tab turns the speakers and
  this page's stream off and has another computer play the phone stream.
  The other output buttons turn it off again, because it runs seconds
  behind the speakers. The panel runs `kitchen_cmd` from
  `config/local.yaml` (see the example file); without it, and on a dev
  panel, the button is hidden. Turning the engine off turns it off too.
  It has its own volume, and nothing here switches an amplifier.
- **Off.** `scsynth` costs the same idle as playing, so the Listen tab has
  "Turn the engine off": it stops the sound, waits for the tails and stops
  the engine and stream services. The panel stays up, to turn them on
  again, but stops watching PipeWire and speaking headlines. Off is the
  file `state/off`: the two units do not start while it exists, so it
  lasts through a reboot. The engine comes back silent.
- **Start and Stop are the power too** (2026-12-30, his ask: one control,
  not two). On the live panel Stop takes the show down, waits for the
  tails and turns the engine off as above; Start, with the engine off,
  turns it on, waits for the sequencer to say what it has, and plays.
  The button reads STARTING… and STOPPING… and takes no second press
  meanwhile. A phone that was listening when the engine went off gets
  its stream back when it comes on (the browser may ask for a tap). The
  Listen tab's button is still there. `ask_show` and `show_with_power`
  in `panel/server.py`; a dev panel only starts and stops the show.
- Ports: panel 8460, stream 8461, engine OSC 57141, panel OSC 57142
  (`config/system.yaml`).

### To install (Eli runs this, it needs sudo)

Checked against Ubuntu 26.04's package lists on 2026-12-26. None of these
were installed.

```
sudo apt install --no-install-recommends \
  supercollider-server supercollider-language supercollider-dev \
  sc3-plugins-server sc3-plugins-language \
  faust pipewire-jack cmake
```

- **No `supercollider` metapackage.** It pulls in the desktop IDE and can
  pull in the standalone JACK daemon, which is not wanted.
- **`pipewire-jack` is used through the `pw-jack` wrapper only.** It is not
  made the system-wide JACK library, so nothing else on the desktop changes.
- **`sclang` is built against Qt.** It runs headless with
  `QT_QPA_PLATFORM=offscreen`. To be confirmed as the first step of
  milestone 0.
- `supercollider-dev` and `cmake` are for compiling the Faust spring and any
  plugin not packaged (PortedPlugins) into SuperCollider. Needed at
  milestone 1.

No sudo needed: the panel's Python dependencies (a `uv` project in
`panel/`), the Faust spring (`scripts/build-dsp.sh`, which installs into
`~/.local/share/SuperCollider/Extensions/spacedub/`), and `demucs` for stem
separation. Plain `uv tool install demucs` does not work: it leaves out
numpy, and current torchaudio cannot save files. Installed 2026-12-26 with:

```
uv tool install --python 3.12 demucs --with 'torch<2.9' \
  --with 'torchaudio<2.9' --with 'numpy<2.3' --with soundfile
```

## 5. The desk

Every voice goes through a channel strip. Each strip has:

- fader and mute
- a sweepable high-pass filter
- three sends: echo, spring, chamber

The returns come back as channels of their own, so the echo can be sent to
the spring, and to itself. Each effect send/return has tunable high-pass
(default ~120–250 Hz) and low-pass shaping so reverb and delay tails stay out
of the sub unless intentionally thrown there. Feedback loops (echo, spring)
include DC blockers so driven saturation cannot accumulate DC offset or
subsonic rumble. The desk also provides optional gentle kick-to-bass ducking
so the kick and sub stay out of each other's way.

| Effect | Character | Built with |
| --- | --- | --- |
| Tape echo | Filter, DC blocker and saturation inside the feedback loop, feedback rideable past unity, wow and flutter, delay time movable while sounding | SuperCollider first (instant tuning; check `sc3-plugins` / `PortedPlugins` for tape saturation); move to Faust later only if custom oversampled tape physics is needed |
| Spring | Splashy, dispersive tank, can be "struck" as a gesture | Faust (or verified existing UGen) |
| Chamber | Long, dark, for the far distance | SuperCollider built-ins or sc3-plugins |
| Phaser | Mainly for hats | SuperCollider |

The four drum strips (kick, snare, hat, hand drums) go to the desk across
a bus of their own, which has a drive and a compressor (`x_drum_squash`,
`x_drum_drive`, `x_drum_snap`; "The drum bus" below). At 0 it adds nothing.

The master bus, in strict order: shared saturation → mono below ~100 Hz →
steep subsonic HPF (36 dB/oct in all) + DC blocker → glue compression → gentle
sub-band RMS ceiling → final safety HPF + DC blocker + brickwall true-peak
limiter → watchdog gate.

As built at milestone 0 (`engine/main.scd`), the protective stages only:

- Mono below 100 Hz, 24 dB/oct split.
- Subsonic HPF at `subsonic_hz`: a 6th-order Butterworth, 36 dB/oct, in
  three sections. Two sit here and the third is the final safety HPF below.
  It is -3 dB at the corner, about -2 dB at D1, -9 dB at 30 Hz and -29 dB
  at 20 Hz.
- Sub-band RMS ceiling on the band below 160 Hz. It has its own split,
  higher than the mono split, so sustained bass cannot leak around it.
- Final safety HPF (the third section) and a DC blocker at about 4 Hz.
- Limiter at −1 dBFS. It is SuperCollider's look-ahead `Limiter`, not a
  true-peak limiter yet.
- Speaker path only: output switch, Yield fade, watchdog gate. No volume:
  the computer's main volume sets the level. The phone path is the limiter's
  output, untouched.
- Calibration tones that bypass the subsonic filter join just before the
  limiter, hard-clipped at `cal_bypass_cap_db`. Tones that go through the
  filter have their own, higher cap, `cal_cap_db`.

Every limit is in `config/safety.yaml`, is compiled into the SynthDefs when
the engine starts, and cannot be changed over OSC. The engine refuses to
start if a value is outside hard-coded bounds. `scripts/check-safety.py`
measures all of this from the engine's output ports.

As built at milestone 1 (`engine/desk.scd`, `dsp/SdSpring.dsp`):

- **Strips**: one per band voice, two for outside sound (`mic` and `news`,
  section 16), one per tape file, then room tone, then the three returns.
  Each has a fader, a mute, a 24 dB/oct high-pass that switches out at the
  bottom of its range, three sends, and a switch that takes the sends from
  before the fader and mute. A **throw** is a second, momentary send level.
- **Returns are strips**, so any return can be sent to any effect, itself
  included. Those sends arrive one block (1.3 ms) late. Every effect
  soft-clips its input, so no loop between effects can grow without bound.
- **Tape echo**: one head, mono. The loop holds the delay, a high-pass and
  a low-pass, a DC blocker and `tanh` saturation. Feedback goes to 1.25 on
  the dial and to `echo.run_fb` (up to 2) while Runaway is held. A runaway
  settles at a level set by the drive: about -10 dBFS at the default 6 dB.
  Time changes are slewed, which bends the pitch of what is in the loop.
- **Spring**: Faust, after Välimäki, Parker and Abel (2010). Three springs,
  each a feedback delay loop holding 100 stretched allpass filters (the
  low chirps) beside a quieter loop of 200 plain ones (the high chirps).
  The loop gain is below 1 at every setting. The strike is a short thump
  and rattle put straight into the tank. If the plugin is not installed
  the engine says so and uses a crude stand-in.
- **Chamber**: `JPverb` from sc3-plugins behind a pre-delay, low-passed.
- **Room tone**: 50 Hz hum and harmonics, low-passed pink noise, hiss.
  Off when the engine starts. The hiss is at -70 dB and the crackle is off:
  at their first levels (-46 and -14) Eli heard both as faults once the
  main volume became the volume. Since 2026-12-29 eleven presets have
  them back in small amounts, by his ask ("Hiss and crackle, back in
  small amounts", in section 6).
- **Desk out**: a 24 dB/oct high-pass to sweep over the whole mix, then the
  shared saturation, which never raises the level. It sits on the desk's
  output and not inside the master, so calibration tones stay clean.
- **Glue compression** is in the master where the order above puts it. It
  is switched out while a calibration tone plays.
- **Not built yet**: low-pass shaping on the sends (the returns have it).
  The kick's duck of the bass and the hat's phaser are experiments, off
  until turned up (see "Experiments").
- **Every control is a named parameter** with a range, set by `/sd/p name
  value`. "Save tuning" on the Desk tab writes them to `config/desk.yaml`,
  which the engine reads at start. Mutes, throws, the sweep and the room
  tone switch are not saved: the engine always starts unmuted and silent.
- **The dials are remembered.** Whatever the panel sets is written within
  three seconds to `state/desk-last.yaml` (not committed) and read at
  start, over `config/desk.yaml`. The conductor's own moves are not
  remembered. "Reset every dial" puts each back to the saved tuning, or
  the built-in value, and empties the file. The engine still starts with nothing
  playing.

**Tape in** as built: `scripts/prepare-tape.sh FILE [--stems]` writes 48 kHz
files to `reference/tape/` (gitignored). With four stems there the engine
plays them on four strips from one synth, so they stay in step; otherwise
it plays `mix.wav` on one. The tape starts stopped and loops.

**Tape in** accepts external audio on up to four temporary development strips
(either a stereo track or 4 locally stem-separated channels — drums, bass,
vocals, other — split locally with `demucs` from a reference record kept out
of the repo). In Milestone 1 this enables true multitrack dubbing on the desk
before building any synthesized voices. It is muted in normal running, and is
also where recorded material would enter if that is ever allowed.

## 6. The band

Thirteen voices, all synthesized, and since the contemporary batch a
fourteenth (the drone: see "Contemporary dub" below). The first eight are
needed for the first riddim. The rest follow.

| # | Voice | Role | Approach |
| --- | --- | --- | --- |
| 1 | Bass | The melody of the track | Sine with light saturation, real fundamentals from the mid 30s Hz, slides and ghost notes |
| 2 | Kick | Weight, kept clear of the bass | Pitch-swept sine, short click |
| 3 | Snare / rim | Backbeat / one-drop accent, main echo target | Noise plus tuned resonators |
| 4 | Hat | Pulse | Metallic oscillators and noise, through the phaser |
| 5 | Chord stab | The Rhythm & Sound signature | Detuned saws, resonant low-pass, short envelope |
| 6 | Skank | Offbeat chop | Rhodes / clav / organ / filtered-chord chops (damped plucked string as one flavour) |
| 7 | Organ bubble | Motion between the beats | Additive drawbar tones |
| 8 | Room tone | Hum, air, hiss; feeds the echo when the band is muted | Filtered noise and low sines |
| 9 | Lead hook | Melodica-like fragment | Reed-style oscillator |
| 10 | Percussion | Shaker, tuned hand drum | Noise bursts, resonators |
| 11 | Voice | Wordless, mostly drowned in echo | Formant synthesis |
| 12 | Counter-line | Horn-ish answer to the hook | Filtered saw with breath noise |
| 13 | Siren and one-shots | Desk punctuation | Swept oscillators |

As built (`engine/band.scd`): voices 1 to 7, each note a short-lived synth
on its own desk strip (the bass on three: see "The bass is the
protagonist" below). Voice 8 is in the desk. Levels were set against the
stems of the reference record by measurement. `band_trim` (-8 dB) is
headroom for the whole band. Voices 9 to 13 are built as
**visitors** (`melodica`, `perc`, `sigh`, `horn`, `siren`): each has a
strip, is silent until a reveal lets it in, and is off until its dial on
the Lab tab is raised (see "New ideas" and "Newest ideas" below). Voice
12, the counter-line, is the horn: it comes only with the melodica. The hat's phaser is an experiment (`x_phaser`, off at 0).

### Character

Six dials, each 0 to 1, named for what Eli asked for on first hearing the
band (2026-12-26): "crunchier, sparser, a lot slower, deeper, less synth,
less melodic". At 0 everything is as first built (for Synth and Melodic,
at 1: see below). They are on the Listen
tab, are saved with the desk's tuning, and their defaults are the current
guess at his sound.

| Dial | Parameter | Default | What it does |
| --- | --- | --- | --- |
| Crunchier | `feel_crunch` | 0.5 | Every voice is clipped, then played back at a low sample rate and few bits. The bass keeps a clean sine and gains a clipped layer above it. |
| Deeper | `feel_deep` | 0.65 | Kick tuned down and longer, drums tuned down, every filter lower, bass rounder with a longer release. |
| Synth | `feel_synth` | 0.3 | Down from 1, where it is as first built. Stab: saws become struck tines. Skank: pulses become damped plucked strings. Hat: squares become noise. Organ loses its upper drawbars. The chord voices drop by up to 5 dB at 0. |
| Bass presence | `bass_presence` | 0.7 | Moves part of each bass note from the fundamental to its second and third harmonics (70 to 200 Hz). At 0 the body is the bare sine it was first built as. The peak level does not change. |
| Slower | `feel_slow` | 0.65 | Tempo, down to 55% of the first range. The default gives a grid of 82 to 102 BPM, felt at 41 to 51. |
| Sparser | `feel_sparse` | 0.65 | Fewer kicks, hats, chops, bubbles, fills and bass notes, and the conductor keeps more of the band out. |
| Melodic | `feel_melodic` | 0.3 | Down from 1, where it is as first built: more one-chord riddims; the bass stays on the root and fifth, in its bottom octave, and stops varying its odd bars. |
| Shorter songs | `feel_short` | 1 | How long a riddim lives: 10 to 20 minutes at 0, as first built, and 3 to 6 at 1, where it rests (Eli, 2026-12-27: "why are these songs so long? ... 3-6 minutes all"). A preset that does not name it gets 1. |
| Gap between tracks | `feel_gap` | 0.4 | How long the echo is left alone between two riddims, as a share of what it was. At 1: an airlock of 5 to 9 s (rounded up to whole bars) after the wash's last quarter, two bars, with every voice out. Below 1 both shrink by the dial: the airlock's seconds, never under a bar, and the share of the wash with every voice out. It rests at 0.4 (Eli, 2026-12-28: "too long ... about half as long"): at twelve moments of a `tech house` day the airlock went from 5.7 to 9.8 s (mean 8.0) to 3.7 to 3.9 s, and the bars before it with every voice out from two (3.8 s) to four fifths of one (1.5 s). The airlock is still the moment the sequencer sets its clock by the wall clock. Moving it deals the day again, as Slower does. The tests hold it at 1, the gap their fixtures were posted with. |

Synth and Melodic were "Less synth" (`feel_organic`) and "Less melodic"
(`feel_static`) until 2026-12-28, when Eli asked for no dial to be named
for less of a thing. Each is 1 less the old one, every preset was turned
over with them and plays as it did (the browser engine renders the same
samples), and a file that still names an old dial is read as the new one.
Inside both engines the old senses remain (`organic`, `static`).

Crunchier, Deeper, Synth and Bass presence are read at every note. The last three, and Bass
and Restless below, are inputs to the generator, like the lean: the riddim
playing is written again and heard at once. Slower and Shorter songs move the
timetable, so they make the music jump to another place.

### Experiments

Everything built from `NEXT_STEPS.md` on 2026-12-26 has a switch or a
fader on the Lab tab, so that Eli can turn
one thing on and hear what it does. None has been heard yet. The rule:
**at its default a control leaves the music exactly as it was before the
control existed**, note for note and gesture for gesture
(`/sd/dev/dump` posts every note and gesture of the playing riddim, and
two dumps that match are the same music). Each experiment that makes
choices has a random generator of its own, drawn from whether or not its
dial asks for anything, so moving one dial leaves the others' choices
where they were.

The first six were built at a fixed amount before they had controls.
Their defaults are those amounts.

| Control | Name | Default | What it does |
| --- | --- | --- | --- |
| Bass personalities | `x_persona` | 0.67 | The power the five personalities' weights are raised to: the third at 0 (a blend of all five), the seventh at the default, the fortieth at 1. On one riddim the personality ahead had 45%, 57% and 82% of the bass on average. |
| Drift | `x_drift` | 0.7 | How far the stab's filter (0.8 of an octave either way at the default), the hat's length and the snare's tone wander, each on its own period. |
| Echo width | `echo.width` | 0.5 | Two short allpasses, one a side, spread the echo's repeats. The loop is still mono. On the Desk tab. |
| Throws of the bass's character | `x_bass_throw` | 0.14 | The odds that a throw is one note of `growl`, from the downbeat. |
| Phrygian | `x_phrygian` | 0.2 | The odds that a natural minor riddim is Phrygian (half that on a warm day, twice on a cold one, by the lean). It changes the notes only where the second chord is on the fifth or the seventh degree. |
| Your voice at tape speed | `x_varispeed` | 0.45 | How many slices of a recording play slow: five in nine of those at half speed, the rest down a fifth. |
| Off the one | `x_offbeat` | 0 | The odds, for each chapter of the plan, that its bass phrase starts on the "and" of one or on beat two. The downbeat note waits and is that much shorter. |
| Four-bar phrases | `x_phrase4` | 0 | The odds that a chapter's phrase is four bars: first, second, first, and an empty bar. |
| Odd cycles | `x_poly` | 0 | The odds that a chapter's phrase goes round in three bars (first, second, first) or in five beats (the first bar and the next downbeat, twenty sixteenths), against the drums' four. |
| One bass note at a time | `x_mono_bass` | off | A bass note that would still sound when the next begins is cut to end there, with a 30 ms release. |
| Phaser on the hat | `x_phaser` | 0 | Four all-pass stages mixed with the dry hat. The notches move from note to note, over six bars. |
| Effects change colour | `x_fx_colour` | 0 | The conductor moves `echo.hi`, `echo.lo`, `echo.wow`, `echo.flutter`, `spring.decay` and `chamber.lpf` around wherever the hand left them: darker at night, brighter with tension, and a runaway opens as it goes. Since 2026-12-29 (Eli's ask: more of the effects should change as a track goes) it also moves the phasers (`x_phase_hat`, `x_phase_chords`, `x_phase_echo`, `x_phase_fb`), the tunnel, the cloud, the ring modulator, the chorus and the second echo head (`x_tunnel`, `x_cloud`, `x_ring`, `x_chorus`, `echo.head2`), each up to 40% either way on a slow noise of its own, and the phasers' speed from half to twice; and now and then one of them **swells**: over two or four bars into a line of four it rides up, 40 to 90% of the way from where the hand left it to full, and drops back (more often with the dial and with tension, never two within sixteen bars, "hat phaser swell" and so on in "Doing now"). Only where a hand has that effect up (a twentieth or more): one that is off stays off. All of them are dials of sound ("The kinds of dial", section 10). At 0, and on Stop, they go back to the hand's values. |
| Mix between tracks | `x_mix` | 0 | The band does not stop between two tracks: the share of the boundaries inside a set that are mixed. 0 is the wash after every track. With dials of its own (`x_mix_kind`, `x_mix_bars`, `x_mix_glide`, `x_mix_set`, `x_mix_echo` for more echo over every mix, and `x_mix_tease` for the next track's hook over a drum bridge, both on in the same presets). On at 100% in 34 dance presets since 2027-01-01. Section 9, "Mix between tracks". |
| Between tracks | `x_between` | 0 (50% in the presets) | Each riddim leans a few of the preset's dials one way or the other when it starts, and the next leans a different few: two at a touch of the dial, four at half, six at full. A dial that is off stays off; the tempo, the scale, the pickers, the switches and the levels never lean. "Now playing" says "This track: crunchier, more ghost notes, less melodica" and the board marks the dials in amber. Section 9, "Between tracks", has the list and the rules. At 0, and on Stop, every dial is where the hand left it. |
| Wander | `x_wander` | 0 | Seven dials of tone take a new place each track, all of them every track: Machine drums, Squelch, Reese movement, Crunchier, Warm grit, Break grit, Metal chords. Each goes as far as 45% of its range under where the hand left it and 25% over, never under 8% and never over the dial's top for a whole track (90% for Squelch, 80% for Reese movement, Crunchier, Break grit and Metal chords). A dial at the bottom stays there: a preset opts a dial in by having it up at all. Where it wanders, a dial is not one of Between tracks' few. "Now playing" says which way each went. Made from Eli's answers on the A/B page (`ab/THESES.md`, T15). Section 9, "Wander". |
| Wander inside the track | `x_wander_move` | 0 | The same seven leave their place for the track and come back while it plays, there and back in sixteen bars (Squelch, Reese movement, Break grit, Metal chords) or thirty-two (Machine drums, Crunchier, Warm grit), by up to 45% of the dial either way and as far as its ends. Not all track long: a dial moves on six tracks in ten, and on those in one stretch out of two. Works with Wander at 0, around where the hand left the dial. |
| One voice's high-pass sweeps | `x_strip_sweep` | 0 | A gesture: the high-pass of the stab, skank, organ, hat or snare alone rides up over two or four bars and drops back. |
| Voices recede | `x_recede` | 0 | A gesture: some of the chords, the snare or the hat drop 8 to 14 dB dry for four or eight bars while their sends come up to -12 dB. The dry gain is the strip's `ride`, after the sends are taken, so Eli's faders are not moved. |
| Throws of a thinned kick | `x_kick_throw` | 0 | The odds that a throw is one hit of the kick, with the kick strip's high-pass at 260 Hz for that hit, or of the second bass where the plan has one. |
| Gestures cause each other | `x_causal` | off | A sweep or a runaway within eight bars of the end of a drop moves to end on it; a drop nothing lands on gets a two-bar sweep one time in three; one throw in three is a ghost (the dry hit is taken out and only the effect is heard); and a voice that a drop has out is not thrown. |
| Headlines wait for a drop | `x_news_drops` | off | A headline moves to the start of the nearest stretch with the chords out, when one is within 24 bars. |
| The kick ducks the bass | `duck_db` | 0 | The bass and its character dip by up to 6 dB when the kick lands: down in 5 ms, held for 50, back over 200. |
| Low shelf on the bass | `bass_shelf_db` | 0 | Up to 6 dB at 80 Hz and under, on the bass strip. It is more level into the sub; the master's filter and ceilings are after it. |
| Makeup after the bus drive | `bus_makeup` | 0 | Up to 6 dB after the desk's saturation, which holds the mix under minus the drive. |
| The glue ignores the bass | `glue_sc_hpf` | off | The glue compressor's detector hears only what is above 120 Hz. |

A phrase's form shows in "Now playing": "off the one", "four bars", "in
threes", "in five beats".

The conductor borrows the controls it colours and sweeps: it remembers
where the hand left each and puts it back when it is done, when the dial
goes to 0, when the conductor is switched off and on Stop. A hand on one
takes it over until "Give the desk back", as with every control the
conductor plays.

Also built that day, without controls of their own:

- **Melodic above 0.3** (then Less melodic below 0.7) turns roots and octaves after a bar's first
  note into thirds and sevenths, and the odds of a single chord fall to
  none at 1. Before, the dial only moved the odds of a few choices, and on
  many riddims its whole range gave one bass line.

### New ideas: the second batch

Built on 2026-12-26 from `REVIEW.md`, section 3, under the same rule: every
one is off at 0, and at 0 the music is what it was (four riddims dumped
before and after, at Eli's `e1` settings, matched line for line). They are
on the Lab tab under "New ideas". None has been heard.

| Control | Name | What it does |
| --- | --- | --- |
| Melodica | `x_melodica` | How often the conductor lets the melodica in, for four or eight bars: a hook of three to five notes of the minor pentatonic (with the flat second in a Phrygian riddim), two bars long, mostly falling, ending on the root or the fifth. Its last time round it plays only its first notes. |
| Hand drums | `x_perc` | A low drum tuned to the key (one-two, one-two), a higher one that talks, different in each pair of bars, and a shaker on the offbeats. Eight bars at a time, and over a bass room (the drums out) at the dial's own odds. Nothing in it under 140 Hz. |
| Sigh | `x_sigh` | Two chord notes through three formants that go from "ah" to "oo" over two bars while the pitch sags by a third of a semitone. Four bars: two sighs. |
| Siren | `x_siren` | A square wave swept between two notes by an LFO in time with the riddim, through the last bar of a drop, into the echo. |
| Play one now | `visit_melodica` and the rest | The Lab's four buttons: that visitor at the next bar line for four bars (the siren for one), while the band plays. Not saved. |
| Second echo head | `echo.head2`, `echo.head2_ratio` | A second playback head on the same tape, at a multiple of the first head's time (1.33, a quarter note against the dotted eighth, by default). It is heard on the right while the first leans left, and is not fed back, so the loop's gain and a runaway are what they were. |
| Phaser on a strip | `x_phase_hat`, `x_phase_chords`, `x_phase_echo`, `x_phase_rate` | Six all-pass stages on the whole strip, swept between 350 Hz and 2.6 kHz by an LFO a quarter turn apart on the two sides, mixed half and half with the dry strip. On the hat, on the stab, skank and organ together, or on the echo's return. |
| Chord voicings | `x_voicing` | The odds, for each stretch of four bars, that the stab, skank and organ spread the chord another way: drop 2, open, first inversion, or the top note underneath. The notes are the same. |
| The drummer's hands | `x_ghosts` | Quiet rim taps on the sixteenths between the hits (a pattern of four bars that changes every sixteen), each hit up to 18% louder or softer and up to 10 ms late, and from the riddim's second third a soft kick on the "and" of four into every fourth bar. |
| Octave drops | `x_octave` | The odds, for each block of eight bars, that the bass phrase's downbeat is played an octave down. Only where that note is at or above the lowest the sub is allowed. |
| Tails | `x_tail` | Bass notes of a beat or longer bend down over their second half, by a semitone at 1. Never below the lowest note. |
| Versions | `x_versions` | How far apart the riddim's three thirds are. The leans on density, wetness and tension that each third already had are multiplied by up to 2.5; strip sweeps and receding move to the middle third; the melodica and the sigh to the last, the hand drums to the middle; and the last third's chamber is up to 1.8 times as long. |
| Tape brake | `x_brake` | The odds that a drop ends with the echo's time stretching to two or three times over its last bar, faster and faster, so that everything in the loop sinks in pitch, with one hit thrown in at the start. It springs back on the downbeat. |
| Your voice backwards | `x_reverse` | How many slices of a recording play from their end to their start. |
| Headlines pulse | `x_news_pulse` | The vocoder's carrier opens and closes on the riddim's eighth notes, by up to 85%. |

Measured on the private engine, on the riddim at 14:00 on 2026-12-26 (564
bars, about twenty minutes), with the visitors' dials and Versions and the
brake all at 30%: 10 melodica reveals, 10 sighs, 8 sirens, 7 brakes; and
at 100%: 17, 21, 23 and 22. The visitors' levels were set by measurement:
with their sends, each is 15 to 18 dB under the dry band while it plays,
and its peaks are a little under a stab's.

The Lab also has **A / B**: a button that loads the preset that was loaded
before this one, and so flips between two.

### Newest ideas: the third batch

The four things the second batch left, built later the same day under the
same rule (off at 0; four riddims dumped before and after, matched line
for line). They are on the Lab tab under "Newest ideas". None has been
heard.

| Control | Name | What it does |
| --- | --- | --- |
| Horn | `x_horn` | Voice 12, the counter-line. The odds that a visit of the melodica gets its answer, so it does nothing with `x_melodica` at 0. The horn plays an octave under the hook, from two steps after the hook reaches its last note to the end of the two bars: three notes where twelve or more sixteenths are left, two where six are, otherwise one. The hook mostly falls, so the answer climbs, and it ends on the fifth where the hook ended on the root, and on the root where it did not. Its last time round it plays one held note that falls off. Two saws through a low-pass that opens with the tongue, some breath, nothing under 130 Hz. |
| Hook and answer now | `visit_horn` | The melodica and the horn together at the next bar line, for four bars. Not saved. |
| Phaser feedback | `x_phase_fb` | Feedback round the strip phaser's six stages, for all three places it can be. 1 is a loop gain of 0.7. The server cannot close a loop of all-passes without a block of delay in it, which would make a comb, so the closed loop is worked out: the six stages, then a filter with their zeros and the loop's six poles (two first-order sections, two second-order). The notches stay where they were; the humps between them become peaks. |
| The kick by version | `x_kick_ver` | The first third of a riddim has the kick as written. For each of the other two the dial is the odds that it is played another way, one of four for its skeleton: a soft pickup into the next bar, a soft hit before the drop, or the skeleton next to it (a one-drop that gains its downbeat, a rockers on all four, a steppers that halves). The last third never has the middle third's. The loudest hit stays where it was, since that is the one the conductor throws. The added soft hits do not duck the bass. |
| The station | (a switch and two preset names, not dials) | Two presets and the clock: see section 9, "The station". |

Measured on the private engine:

- **Horn**: with the melodica and the horn at 100% on four riddims, 65
  hooks and 65 answers. Alone with its sends it is 17.7 dB under the dry
  band while it plays (the melodica 9 to 14, by the hook), with its
  energy from 130 Hz to 2 kHz.
- **Phaser feedback**: a tone through the stab strip, as the phaser sweeps
  past it. The most it reaches over the strip with no phaser is +3.0 dB
  with no feedback, +4.8 at 50%, +7.8 at 100%, at 400 Hz, 1 kHz and
  2.5 kHz alike; the least is 20 to 40 dB down at every setting. The
  mean level moves by under 2 dB. The safety check drives the desk hard
  with all three phasers and the feedback at full, and the limits hold.
- **The kick by version**, at 100%, on a rockers (kicks on one and three):
  bar 10 unchanged; bar 250 has a third, soft hit on the "and" of four;
  bar 400 has the kick on all four. At 0 all three bars are the
  same.

Fixed on the way: **two "now" buttons pressed within a bar of each other
could lose the second visitor** (the list of them was an array that adds
into a copy when full).

Bugs fixed the same day that change the music:

- **Phrygian had the same random number as Sparser's thinning of the
  kick**, so a Phrygian riddim was nearly always a one-drop. It has its own
  now. Which riddims are Phrygian has changed; nothing else about any
  riddim has. Of the day's 91 riddims 21 are Phrygian, 5 of them steppers.
- **"Now playing" says "phrygian"** where it said "minor".
- **With Gestures cause each other on**, a kick throw that is dropped
  because the kick is out takes its thinning with it, and the hit that
  feeds a moved runaway comes from a voice that has one in that bar.
- **One bass note at a time** looks into the next block for the next note.

### Contemporary dub: the fourth batch

From [`CONTEMPORARY_SOUNDS.md`](docs/CONTEMPORARY_SOUNDS.md): what dub has
learned since the seventies, from Basic Channel and Pole to King Midas
Sound and On-U Sound, as controls. The rule is the others' (off at 0, and
off is the music as it was), held harder: with every one of these at rest
the browser engine's output is the same file, bit for bit, as before they
were built, and the SuperCollider engine's dump of a riddim is the same
lines. They are at the bottom of the Lab tab under "Contemporary dub", in
three groups that open. None has been heard.

**Space and echo.** No new voices: these change the room every riddim is in.

| Control | Name | What it does |
| --- | --- | --- |
| Echo shifter | `echo.shift_hz` | -40 to 40 Hz. A frequency shifter in the echo's loop, after its filters: every repeat comes back that many Hertz from the one before. A few Hertz is a slow drift; fifteen is a spiral of tones that are harmonics of nothing. Single sideband: two chains of four all-passes a quarter turn apart (Olli Niemitalo's), each times one of two oscillators a quarter turn apart. What is shifted is high-passed at 140 Hz, so a shift down cannot walk the repeats into the sub. With "Effects change colour" up, the conductor moves a shift that a hand has set by up to 30% either way. |
| The kick ducks the space | `x_space_duck` | 0 to 9 dB. The kick's duck (`duck_db`), on the echo's, the spring's and the chamber's returns and on the room tone, by its own amount: down in 5 ms, held 50, back over a fifth of a second. The tails breathe with the kick. |
| Tunnel | `x_tunnel` | A pair of damped feedback combs, one a side, across the echo's return and the chamber's, after the effect and before the return's strip. Only what is above 160 Hz goes in (24 dB an octave) and only the ringing is added, so the return is otherwise as it was. Feedback 0.35 to 0.77 with the dial, never more; in the loop a low-pass, a DC blocker and a soft clip. |
| Tunnel size | `x_tunnel_tune` | Up to 50%: a cavity of a fixed size, 42 ms down to 14, the right side's a ninth shorter. 50 to 75%: tuned to the riddim, two octaves over its root, the two sides a little apart. Above 75%: three octaves over, with the fifth on the right. The sequencer tells the tunnel the key when a riddim starts. |
| Cloud | `x_cloud` | A granular delay beside the chamber. It hears what the chamber is sent and comes back on the chamber's return, so it needs no sends of its own and the chamber's fader, high-pass and duck are its too. The last two seconds are kept; four grains at a time are read from them, 80 to 240 ms each under a Hann window, from up to 1.6 s back, each somewhere across the stereo. Nothing under 180 Hz in or out, nothing over 5.5 kHz out. Half way up it is as loud as the chamber for the same send. |
| Cloud pitch | `x_cloud_pitch` | Below 35%: more and more grains at half speed, an octave down. 35 to 65%: as it was, three grains in ten backwards. Above 65%: more and more an octave up or a fifth. |
| Freeze | `x_freeze` | The odds (times 0.65) that the conductor freezes the cloud for the length of a drop of four bars or more that leaves a space (sub out, bass room, chords out): the cloud stops listening and goes on turning over what it last heard until the band is back. A gesture of the script (`freeze`), with a random generator of its own. Nothing is heard with the cloud at 0. |
| Freeze the cloud | `cloud_freeze_now` | The same by hand, until it is pressed again. Not saved; Stop lets go of it. |
| Kick rumble | `x_rumble` | Cavernous, sidechained dark techno kick rumble in place on the kick strip's input bus (ahead of its fader, mute and HPF). Feeds the kick's 55–420 Hz body into two allpass diffusers (`13.7` & `23.1 ms`) and a prime-spaced stereo damped feedback delay tank (`67.3` & `89.7 ms`, feedback capped at `0.72`), band-limited strictly to `52–250 Hz` and soft-saturated, then ducked by 92% on every kick transient (`4 ms` down, `65 ms` hold, `170 ms` swell back) so it roars in the pocket between beats. Pauses itself at 0. |

Measured (`web/crates/spacedub-core/tests/contemporary.rs` holds each to
its number, and the private SuperCollider engine was measured the same
way):

- **Shifter**, a 440 Hz tone into the echo at +15 Hz: the repeats at 455,
  470 and 485 Hz, each 3.4 dB under the last, the tone itself and the
  other sideband 45 dB or more under the first repeat (both engines; the
  levels agree within half a dB). At 0, the tone and nothing else.
- **The kick ducks the space**: a steady tone on the chamber's return
  dips 5.94 dB at 6 and 8.94 dB at 9, at each kick, in both engines. At 0
  it does not move.
- **Tunnel** at 80%, tuned, on a riddim in G: noise through it has peaks
  at 392, 588, 784 and 980 Hz, 5 to 7 dB over the troughs between (11 dB
  at 100%), its level within 0.3 dB of what went in and what is under
  130 Hz within 0.2 dB. In SuperCollider a tone on a tooth of the comb
  comes up 8.7 dB with the tunnel at 100% and one between two teeth goes
  down 2.6.
- **Cloud**: its two sides differ (their difference is 8 dB under their
  sum); under 150 Hz there is 29 dB less than above, even with the pitch
  dial at the bottom; with the dial at 90% there is 11 dB more above
  1 kHz, against the band below, than at 10%. Frozen, it is as loud ten
  seconds after its input stops; let go, it is silent in two.
- **Freeze**: on the riddim at 14:00 on 2026-12-26 at Eli's settings, no
  `freeze` gestures at 0 and 11 at 80%, the same 11 in both engines.
- **What they add to `e1`** (45 seconds from bar 60, the render with the
  dial up less the render without, against a mix at -16 dBFS): the
  tunnel at 100% -39 dBFS, the shifter at 15 Hz -40, the space duck at
  6 dB -47. `e1` sends little to the chamber, so the cloud is faint there
  until the chamber is sent more: the new presets do that.
- **Load**: the browser engine takes 8.7 to 9.2% of the audio thread on
  this desktop with every control of this batch at rest (as before they
  were built), and 11.0% with all of them up. `scsynth` idles at about a
  quarter of a core, as before: the tunnel and the cloud pause themselves
  at 0.

**Timbre and grit.**

| Control | Name | What it does |
| --- | --- | --- |
| Metal chords | `x_chord_fm` | Crossfades the stab, up to 85% of the way, to a struck metal chord: for each note a sine whose phase another sine bends, hard for the first tenth of a second and then not at all, a pair a little apart on the two sides, with a puff of band-passed noise on the front. It is over in half the time the stab was, so what is left is its echo. The bending sine's pitch against the note's is one of four for sixteen bars at a time: 2 (woody), 3 (glassy), 1.414 and 2.76 (a clang). The skank goes two fifths of the way. |
| FM / formant squelch | `x_squelch` | Audio-rate FM pitch chirps (`20–62 Hz`), dual-bandpass vowel formant sweeps (`F1`/`F2`), and gated stereo-duelling darkpsy/forest creature squelch bursts on the `perc` strip (`190 Hz` steep HPF, zero sub bleed). Also morphs the hypnotic sequence (`x_seq`) toward FM/formant snarl. |
| Fold | `x_fold` | A wavefold on the bass's character (`sdGrowl`), ahead of its filter: a sine of the signal, driven up to five and a half times. Where a soft clip flattens, a fold turns over, so the overtones are hollow and move as the note dies. All of it is above the character's 95 Hz high-pass: the body, which is the sub, never gets it, and neither does the second bass. |
| Console | `x_console` | A preamp ahead of the bus drive, pushed: a soft clip that is not the same both ways (so it adds the second harmonic), then up to 2.5 dB more around 650 Hz and 2 dB less above 6 kHz. |
| Drone | `x_drone` | Voice 14, a sixth visitor with a strip of its own (`drone`, at -14 dB, high-passed at 180 Hz, mostly into the chamber). Bowed glass: the riddim's root two octaves up, its fifth over that, and a ninth (the flat second where the riddim is Phrygian), each a pair of tones a third of a percent apart on the two sides, with two faint partials that are not quite harmonics, a slow unsteadiness, and a narrow band of noise at the pitch. It swells over two fifths of its length. The dial is how often: for eight bars at a phrase (seldom in a riddim's first third, most in its last, more so with Versions up, never within 32 bars of the last), and through a drop of four bars or more that leaves a space. |
| Drone now | `visit_drone` | The drone at the next bar line, for eight bars. Not saved. |

- **Metal chords** at 100%: a stab peaks within 2.5 dB of where it did,
  whichever colour it has (the four are not equally loud), and its energy
  is centred 25 ms in where it was 67. With the colour at 3 there is 6 dB
  more above 1 kHz against the band below. What is under 150 Hz is 30 dB
  or more under the rest.
- **Fold** at 80%, one note of the character alone: 4.6 dB more from 150
  Hz to 1.2 kHz, overtones up to 6 kHz where there were none, 18 dB less
  under 80 Hz, the peak 2 dB lower.
- **Console** at 100%, thirty seconds of `e1`: 35 to 160 Hz 0.2 dB down,
  400 Hz to 1 kHz 1.8 dB up, over 8 kHz 2.1 dB down.
- **Drone**: alone with its sends, 17.0 dB under the dry band at its
  fullest, 58 dB less under 140 Hz than above. On the riddim at 14:00 at
  85%, 18 visits; at 0, none.
- **Both engines, the same sixteen seconds**: the drone's loudest two
  seconds are -38.8 dBFS in the browser engine and -39.1 in
  SuperCollider; the folded character -43.5 and -43.1; the stab as metal
  -36.5 and -35.9; the skank within a dB; the console moves the same
  bands by the same amounts within half a dB.

**Micro-rhythm and form.** No new sound at all: notes and gestures.

| Control | Name | What it does |
| --- | --- | --- |
| Clicks and taps | `x_micro` | Two small sounds on the hand drums' strip, each going round in a cycle of its own, five sixteenths and seven, against the sixteen of the bar; which has which, and which steps of each sound, is new every sixteen bars, and the dial is how many do. A ping (a tone that dies in 18 to 55 ms, on a note of the riddim's pentatonic three or four octaves up, a few milliseconds late, to the right) and a tap (two modes of a block of wood and a tick of noise, to the left). Nothing under 300 Hz. They play through the drops and stop for the wash and the airlock. Never a steady crackle: every one is on a step. |
| Rolls | `x_stutter` | In about a third of fourth bars at 80%, a run of snare or rim hits into the turn that gets louder: four thirty-second notes from the "and" of four, or five that close up from beat four. The conductor throws about half of them into the echo (a `throw` named "roll to echo"). |
| Ninths and elevenths | `x_ext9` | The odds, for each four bars, that the stab, the skank and the organ play the chord with one note suspended: the ninth where the root was (a semitone lower where the scale has no whole tone there) six times in ten, otherwise the eleventh where the third was. The bass still has the root. |
| Flat second | `x_b2_bass` | On Phrygian riddims only, half the dial is the odds, for each two bars, that the bass's last note of a bar, where it is on beat three and a half or later, moves to the flat second in its own octave, and the next note slides down from it. Never the downbeat, never under D1. This makes Phrygian heard on a riddim with one chord. |
| Catch and hold | `x_aux_catch` | A gesture of the script (`auxcatch`): for the last two or four bars of a drop of four bars or more, or for two bars in the riddim's middle third where the tension is up, the spring's send to the echo rises to -10 dB, the echo's to the spring to -14, the echo's feedback to 0.88, and where the shifter is off it is given 6 Hz. All along the square of the way, so it builds late. On the downbeat a second gesture (`catchcut`) holds the feedback at 0.1 for three steps: the wash is cut. Never within 32 bars of another, never over a runaway or a tape brake. |
| Four on the floor | `x_four_floor` | Switch, off at 0. When on, every riddim uses the `steppers` four-on-the-floor kick (`0, 4, 8, 12`), snare/clap on beats two and four (`4, 12`), and zero swing and lag. Off leaves every riddim unchanged. |
| Faster | `x_fast` | 0 to 1, off at 0. Boosts tempo up to +25% (145–180 BPM at Slower 0; 0.72 gives 137–170 BPM, ~153 average for darkpsy/forest). Off leaves every tempo unchanged. |
| On the beat (Bass style 6) | `feel_bass` = 6 | Sixth Bass button on the Sound tab (Changing still cycles styles 1 to 5 only). Plays driving quarter-note bass on every beat (`0, 4, 8, 12`) and keeps the planner from moving, merging, dropping, or duetting away from beats 1–4, evolving note length (2.0–3.6 steps), timbre, dynamics, and upper layers instead. Styles 6 to 10 keep every onset whatever the form dials say: Four-bar phrases, the five-beat half of Odd cycles and Off the one are not applied to them (they once were: the fourth bar went empty, the figure walked round the bar, the downbeat moved), and "in threes" still is, since it only reorders whole bars. Psytrance triplets does replace their bass in its bars: that dial is asked for by name. With Four on the floor or Dancehall, the kick's versions (`x_kick_ver`) leave out the one that halves the kick. |
| Rolling 16ths (Bass style 7) | `feel_bass` = 7 | Seventh Bass button on the Sound tab (Changing still cycles styles 1 to 5 only). Plays psytrance K-B-B-B rolling sixteenth-note bass (`1, 2, 3, 5, 6, 7, 9, 10, 11, 13, 14, 15`) with snappy 4 ms attacks and locked rolling grid (planner evolves note length 0.65–0.92 steps, bar-2 turnaround accent, timbre, dynamics, and upper layers). |
| Offbeat pump (Bass style 8) | `feel_bass` = 8 | Eighth Bass button on the Sound tab (Changing still cycles styles 1 to 5 only). Plays driving K-B-K-B offbeat techno bass (`2, 6, 10, 14`) locking in the pocket between 4/4 kicks, with locked grid and evolving note length (1.2–2.0 steps). |
| Dark gallop (Bass style 9) | `feel_bass` = 9 | Ninth Bass button on the Sound tab (Changing still cycles styles 1 to 5 only). Plays forest psy / industrial K-.-B-B double-16th gallop (`2, 3, 6, 7, 10, 11, 14, 15`) with snappy 4 ms attacks and locked gallop grid. |
| Dancehall (Bass style 10) | `feel_bass` = 10 | Tenth Bass button on the Sound tab (Changing still cycles styles 1 to 5 only). Plays dembow 3-3-2 syncopated dancehall sub-bass bounce locked to the dancehall snare. |
| Driving hats | `x_drive_hat` | 0 to 1, off at 0. Turns offbeats (`2, 6, 10, 14`) into a driving metallic open hi-hat and fades in a rolling 16th-note closed-hat top-loop on the odd sixteenths above 25%. |
| Hypnotic seq | `x_seq` | 0 to 1, off at 0. Polymetric 7-, 9-, 11-, or 13-step dark resonant acid/modular synth sequence cycling against 4/4 on the `stab` strip, with unsynced 23- and 13-bar filter drift and steep `190 Hz` HPF. It is a part of its own: it plays through the blocks of the plan that rest the chord stab (it used to stop with it), and stops for the airlock and when the conductor cuts the stab strip. |
| Psytrance triplets | `x_triplets` | 0 to 1, off at 0. Switches 4-bar phrases into K-T-T 8th-note psytrance triplets (`1/3` and `2/3` of each beat inside 4/4) with matched triplet hi-hats and snappy 4 ms attacks (full-time triplets at 1.0). Where a build's drop lands in a triplet bar and Drop impact is up, the first beat of that bar is the phrase's, so the drop has its downbeat note and its heavy first note; the triplets go on from the second beat. |
| Dancehall dembow | `x_dancehall` | Switch, off at 0. Locks 4/4 kick, classic 3-3-2 dembow snare (`3, 6, 11, 14`), tight pocket, crisp bass returns, and rapid-fire dancehall MC toasting cadence (`1.32×–1.72×`, tighter MC bar gaps). |
| Crisp bass returns | `x_tight_drops` | Switch, off at 0 (auto-engaged with `x_four_floor` and `x_dancehall`). Quantizes `subout` drops cleanly to 4- or 8-bar phrase boundaries and skips the 2-bar `clearsub` growl mute so bass always slams back on the beat at full body+growl punch. All styles also use crisp `8 ms` strip unmute lag and force `4 ms` attack / full velocity on the returning bass hit after any bass drop. **The returning hit** is the first bass note that sounds after the bass has been out for half a bar or more, wherever in the bar it falls: cut by the conductor or by a hand, out for the airlock (so a riddim's first note is one), or through a bar its phrase leaves empty. Only that note is marked (the whole first beat once was, which hardened three notes of a rolling bass and missed a note that came in late), and in a triplet bar it is the first of the two. The cut on the bass, its character, the second bass and the kick opens 20 ms before the step, so the note's front is not under the cut's fade. |

- **Clicks and taps** at 70%, a minute from bar 40: 319 more notes and
  every other note as it was (151 at 20%, 363 at 100%). Alone on their
  strip they peak 14.9 dB under the snare alone. The two engines peak
  within 0.2 dB of each other.
- **Rolls** at 80%: in four minutes 46 snare hits more than the 140
  that were there, all of which still are; the added ones rise in level.
  Over the whole riddim 24 rolls are thrown into the echo.
- **Ninths and elevenths** at 100%: 282 of 378 chords in two minutes have
  a note moved, by a semitone or a tone (the organ, which plays three of
  the four notes, by a fourth). No other note moves.
- **Flat second** at 100%, four minutes of a riddim in D Phrygian: 34 of
  224 bass notes go to E flat, each at or over D1, each followed by a slide; on the hand-written
  riddim, which is not Phrygian, nothing changes.
- **Catch and hold** at 75% on that riddim: nine catches of two or four
  bars, each with its cut, 32 bars apart or more; the rest of the script
  is line for line what it was.
- **Dumps**: with every scripted control of this batch up, the two
  engines' dumps match line for line on two riddims, and for each of the
  five presets below.
- **The limits**: `tests/safety.rs` and `scripts/check-safety.py` drive
  the shifter, the tunnel, the cloud (frozen), the duck and the console at
  their most with the desk driven hard, and the band plays with every
  control of this batch at 1 and the shifter at 40 Hz either way: peaks
  at -1 dBFS or under, 30 dB or more less under 25 Hz than in the bass,
  and silence after Stop.

**Five presets** turn a few of these on each, over `e1` (none raises the
low shelf, the makeup, the bass fader, the glue's makeup or the band's
trim above `e1`'s). The fifteen older presets have every one of these
controls at rest. Forty-five seconds of each from bar 40 and from bar 200
of the riddim at 14:00 peak at -1.0 to -3.2 dBFS, with 49 dB or more less
under 25 Hz than in the bass.

| Preset | After | What is on |
| --- | --- | --- |
| `berlin chord` | Basic Channel, Rhythm & Sound, Deepchord | Metal chords, ninths, the shifter at 3 Hz, the duck, a little cloud an octave up. No visitors. |
| `tunnel dread` | King Midas Sound, Ghost Dubs, The Bug | The tunnel tuned to the key, the fold, the console, the drone, the flat second, catch and hold. Slow and deep. |
| `broken pole` | Pole, Vladislav Delay, Monolake | Clicks and taps, the cloud with its freeze, the shifter at -7.5 Hz, odd cycles. |
| `biokinetics` | Porter Ricks, Biosphere, Huerco S | A large untuned tunnel, the cloud an octave down, the drone, soft metal chords, a 14 s chamber. |
| `on-u live` | Adrian Sherwood, African Head Charge | Catch and hold, rolls, the console, clicks, the shifter at 16 Hz, hand drums, siren, brakes, voices backwards. |

**Where the build left the plan**, and why:

- The tunnel adds its ringing to the return and does not replace the
  return's top with a combed one. A filter steep enough to keep the comb
  out of the sub turns the phase so far that the two did not cancel, and
  the comb's peaks sat a quarter-tone sharp. Untuned, the right side's
  cavity is a ninth shorter (a hundredth was all but mono).
- The cloud is 6 dB over the chamber at the top of its dial, not level
  with it: `e1` and most presets send the chamber little.
- The fold is at 0.45 of its level: folded, far more of the note is above
  the character's high-pass, and the dial was one for loudness.
- The pings are a cosine under an envelope, not `Ringz` fed
  `Impulse.ar(0)`, which came out twice as loud in scsynth as the same
  sum in the browser engine.
- Random choices that go together (which roll, thrown or not; ninth or
  eleventh) are one number from the generator and others made out of it:
  two numbers from seeds a fixed step apart move together, and only 4
  rolls in 141 turns were thrown.

### Played together: the fifth batch

From `MUSICALITY_AND_PARITY_REVIEW.md` (2026-12-27), which asked for the
players and the desk to answer one another. Two of its proposals are
built, each behind a dial in the Lab's "Micro-rhythm & Form" group, each
off at 0, where every note is as it was (the dumps and the played
passages of `tests/parity.rs` were posted again with them at 0 and did
not change). Neither has been heard.

| Control | Parameter | What it does |
| --- | --- | --- |
| Shared pocket | `x_pocket` | 0 to 1. The upper parts keep the same small leans in every bar; the kick and the bass stay on the grid. A riddim with swing or lag gets the **dub pocket**: the rim 5 ms behind, the skank 4 ms ahead on two and 3 on four, the offbeat hat 2 ms behind, the organ's notes a quarter shorter and its shuffle notes 12% softer. A straight one (Four on the floor, Dancehall) gets the **club pocket**: closed hats 3 ms ahead and open ones 3 ms behind, the clap 2 ms behind, the skank 2 ms ahead, and in every second bar the clap on four 12% heavier and the hat after it 40% shorter. Those are the figures at 100%; the dial scales them. And the eighth bar of a block has, with the dial's odds, one departure, the same kind for sixteen bars: the hats rest from beat four, the rim adds a soft pickup on the last sixteenth, or one hit is missed (the skank's last chop; in the club pocket the last offbeat hat). Triplet bars are left alone. |
| Bass subject | `x_subject` | 0 to 1. On styles 1 to 5, a bass phrase has two or three landmarks: its first note, its last, and its longest. For the first blocks of a chapter (2 at the least, 6 at 100%) the planner leaves them alone, brings no old phrase back over them, and changes at most one note dimension a block (leaving any remaining novelty budget for spectrum, dynamics or density). A passing note, which the planner brings in quietly, is played by the bass's character alone for its first block and gets its body when it has grown (never withheld on a bass return). On locked styles 6 to 13, a chapter imprints a recurring two-bar accent and length contour on the fixed grid, preserves it with proportional length edits, and holds the turnaround pitch during early blocks. It is an input to the generator, like Restless: the riddim is written again. |

What was measured:

- **Shared pocket** at 100% over eight bars of `e1`: 89 of 185 notes
  moved in time, length or level, one skank chop missed at the turn, the
  kick and both basses exactly as they were. Over eight bars of `dub
  tech` one rim pickup added. SuperCollider and the browser engine play
  the same notes at the same times (three passages).
- **Bass subject**, over forty riddims at restless dials: in the six
  blocks after a chapter's first, the chapter's opening and closing notes
  were both still there in 47% of blocks without it, 86% at 50% and 98%
  at 100%; 327 passing notes came in without their body.

Not built from the review, and why. The desk answering the phrase, the
voice-leading pass, the visitors' and the MC's hooks, the paired
creatures and the room's memory (its sections 2.3 to 2.6) each change
what Eli has said he likes, and the review itself stages them after
these two have been listened to. The drummer's-hands timing (`x_ghosts`)
does repeat every three hits, as the review found (two hashes with seeds
a fixed step apart move together); it is part of `e1` as he approved it
and is left until he says the pocket should replace it.

### House: the sixth batch

Built 2026-12-27 (Eli: "go to town on house music"). The machine has no
samples, so each sound house takes from a drum machine, a workstation
keyboard or a record is synthesized here. Fourteen controls in a new
section of the Lab, **House**, three more Bass buttons, and three
presets. Every control is off at 0, where every note is as it was (all
thirteen dumps and ten played passages of `tests/parity.rs` are
unchanged). None of it has been heard.

Five new voices (`engine/band.scd`, `dsp/band.rs`), none with a strip of
its own: each plays on the strip of the voice it stands beside, so that
strip's fader, sends, cuts and throws are its.

| Voice | Strip | What it is |
| --- | --- | --- |
| Clap | snare | Three bursts of band-passed noise 8 ms apart with slight stereo spread, and a stereo tail that dies away over about 150 ms. Nothing under 400 Hz. |
| House bass | mid | A keyboard over the bass's body, transposed uniformly up an octave for low keys (by the riddim's root, keeping octave jumps intact), following glide and tail, high-passed twice at 85 Hz, and ducked by `duck_db` alongside `bass` and `growl`. Organ: hollow percussive M1-style organ (strong fundamental and percussively decaying 3rd harmonic, light 2nd/4th, key click). Pluck: a saw and a pulse through a resonant low-pass that closes. Reese: three saws ±1.1% apart with upper stereo spread under a low filter. |
| Piano | stab | Four notes, each a sine bent by another at the same pitch, hard at the hammer and hardly a moment later, an octave string over it, and the hammer's knock. Nothing under 180 Hz. |
| Vocal chop | melodica | A saw and a narrow pulse with a little air through three formants ("ah", "eh" or "oh", Q ~6–8 with a gentle F2 diphthong glide), with a scoop up into the note. Nothing under 250 Hz. |
| Sweep | sigh | Stereo noise through a resonant band-pass (`rq 0.38`) that climbs as it gets louder, or, falling, starts loud and bright and sinks. Nothing under 250 Hz. |

| Control | Parameter | What it does |
| --- | --- | --- |
| House tempo | `x_house_bpm` | Switch. The riddim's tempo is drawn from 120 to 128 BPM and not 116 to 144 (the same random draw, so nothing else about the riddim moves). Slower and Faster still scale it. An input to the generator: the day is dealt again. |
| Shuffle | `x_shuffle` | 0 to 1. Every odd sixteenth is later by up to a fifth of a step, for every voice, on top of the riddim's own swing (which Four on the floor sets to none). At 100% and 128 BPM that is 23 ms. |
| Kick punch | `x_kick_punch` | 0 to 1. The kick's pitch starts up to 90% higher and comes down a third sooner, the drum is up to 30% shorter, the click up to 3.5 times louder, and a knock (a tone falling from 330 to 150 Hz in 30 ms) is added. The note it settles on does not change. |
| Clap | `x_clap` | 0 to 1. The written snare hits at 0.75 or louder (the backbeat, not the fills, ghosts or rolls) go over to the clap by this much; at 100% the drum under it is left at 15%. |
| Lighter clap | `x_clap_ease` | 0 to 1, off at 0. The backbeat's clap (the written one and a break's, not the build's roll) is quieter by 6 dB at full, the one on two a further 30% under the one on four, its tail 35% shorter, and its two bands move up and down four semitones over eight bars (a triangle, lowest on the one of every eighth bar), so no two claps in a row are the same sound. At 70% on the five house presets (Eli, 2026-12-28: "too heavy ... kinda distracting"): the clap on four 4.2 dB down, on two 6.2 dB, the tail a quarter shorter, the tone 2.8 semitones each way. No SynthDef changed: these are the clap's own `amp`, `decay` and `pitch`. |
| Shaker | `x_shaker` | 0 to 1. A shaker on every sixteenth, loudest on the offbeat eighths, on the hat's strip (it is the hat's voice as plain noise), locked to the hat's `x_pocket` timing and bar-8 breath/missed hit. Out when the plan has the hat out, in triplet bars and in the airlock. |
| Congas | `x_congas` | 0 to 1. A two-bar loop on the hand drums' strip, one of four, another every sixteen bars: a low conga on the root two octaves up, a high one a fifth over it, a slap, and a tom. Below 50% only the hits at 0.7 or louder play; the dial is also the level. Sits out in triplet bars, on `x_pocket`'s bar-8 beat-4 breath, and when the conductor drops drums. |
| House chords | `x_house_chords` | 0 to 1. The stab plays a two-bar riff in place of its one or two written hits, the same riff for the whole riddim, and conductor `stab` throws aim at its actual hits. Each hit has a weight and plays when the weight is at least 1 less the dial. Shifted hits are built diatonically in the riddim's scale when `x_piano > 0.4`, or parallel-planed from the tonic chord (`chords[0]`, never double-transposing on bar 2) on synth/deep stabs; which two moves the riff has is new every sixteen bars. Voicings, ninths, Less synth, Metal chords and `x_pocket` act on it. When the plan has the stab sitting out, the riff sits out. |
| Which riff | `x_riff_busy` | 0 to 1. Six riffs from bare to busy: a single stab, long chords, three-three-two, offbeat stabs, dotted, piano riff. The dial picks a neighbouring pair and the riddim's seed one of the two. "Now playing" names it. |
| Piano | `x_piano` | 0 to 1. How much of the chord stab (either the house riff or the written dub stab when `x_house_chords` is 0) the piano plays in place of the stab, at full `trim` (not attenuated by Synth turned down). |
| Bass layer | `x_bass_layer` | 0 to 1. Every bass note also plays on the house bass, at this level against the body. Not in triplet bars. The body and the character under it are untouched (the growl has its own fader). |
| Bass layer is | `x_bass_kind` | Organ under 25%, pluck to 75%, reese above. |
| Pump | `x_pump` | 0 to 9 dB. The kick ducks the stab, skank, organ, melodica, sigh, horn and drone strips, with the same shape as it ducks the bass. |
| Riser | `x_riser` | 0 to 1. (With Breakdowns or Pitched riser up it leads only into drops that have a build: see "Builds and drops".) On the sigh's strip: with the conductor on, climbs for four bars into long drop returns (two bars into 2-bar drops) and crashes on the return downbeat, falling back to 16-bar phrase boundaries only when no drop is nearby and never building into a drop; with the conductor off, climbs into every sixteenth bar and crashes on the one. The dial is also the level (40% of full at its least). |
| Vocal chops | `x_vox` | 0 to 1. On the melodica's strip: a two-bar figure of four or five chops, one of four, another every sixteen bars with its notes (the riddim's pentatonic in vocal register, 200 to 400 Hz, below every vowel's F1) and vowels moved round. It plays in 25% to 85% of four-bar stretches by the dial, which is also the level, and sits out when the conductor drops chords. |

Three Bass buttons (`feel_bass` 11 to 13), locked like styles 6 to 10:
the planner never moves an onset, preserves the `+12` octave jump across
every key, and changes length, the last note of the second bar, timbre,
dynamics and the upper layers.

| Style | What it plays |
| --- | --- |
| 11 House roll | Tech house. One of four figures of six notes under a step and a half long, all between the kicks (none on a beat), one of them an octave up. |
| 12 Organ house | One of four figures of five or six notes, two to two and a half steps long, from the downbeat, with the octave, the fifth or the seventh in it. |
| 13 Deep sub | Deep house. One of four figures of three or four notes two to five steps long. |

Three presets, each `club 128` with the House section over it, Four on
the floor, crisp returns, the skank down and House tempo on. None raises
`bass_shelf_db`, `bus_makeup`, `bass.fader`, `glue_makeup` or `band_trim`
above `e1`.

- **`deep house`**: 117 to 125 BPM. Deep sub bass under a reese at 40%,
  the long-chords or three-three-two riff on the electric piano (Less
  synth 85%) with ninths, shuffle 45%, a soft clap, shaker, open hats on
  the offbeats, a few congas, a 2.6 s room, the chords pumped 5 dB,
  `x_pocket` 75%, `x_subject` 70%.
- **`tech house`**: 122 to 130 BPM. House roll bass with the pluck at
  75%, kick punch 80%, shuffle 60%, trimmed percussion/chops/risers for
  more negative space, sparse metal stab (`x_house_chords` 45%, `x_seq`
  off), a 1.4 s room, `x_pocket` 85%, `x_subject` 70%.
- **`piano house`**: 120 to 128 BPM. Organ house bass with the organ
  layer at 85%, the dotted or piano riff with the piano at 90% in
  diatonic chord progressions, organ bubble muted so chords never clash,
  clap, open hats, Crunchier at 30%, `x_pocket` 70%, `x_subject` 75%.
- **`club 128`** and **`ukg bounce`** also now use the House dials
  (`club 128`: House tempo, clap, kick punch, shuffle, pump, shaker,
  riser; `ukg bounce`: clap, kick punch, shaker, vocal chops, organ bass
  layer, pump).

What was measured (`tests/house.rs`, and the private SuperCollider engine
against the browser engine):

- **The two engines play the same notes**: sixteen bars of each preset,
  about 3,900 notes with every new voice in them, at the same times with
  the same arguments (`sc_perf_10` to `12`), and each preset's whole day
  and plan dumped from both, line for line.
- **And at the same levels**: each strip alone over the same twelve bars.
  The punched kick, the clap, the three bass layers, the piano riff and
  the hats with the shaker within 0.6 dB in every band; the riser the
  same to a tenth; the vocal chops within 2.5 dB (their formants are
  narrow).
- **Kick punch** at 100%: 35 to 70 Hz down 1.5 dB, 70 to 160 Hz down
  2.7, 160 Hz to 1 kHz up 2.4, 1 to 8 kHz up 3.5; the peak 0.6 dB higher.
- **Clap** at 100%: the snare strip peaks at -10.7 dB against the
  snare's -7.6, at about the same RMS level.
- **Bass layer** at 100%, the strip alone: organ -26.8 dB RMS, pluck
  -28.4, reese -28.5 (the growl alone on that passage: -41.9), each with
  38 dB less under 60 Hz than in all.
- **House chords** on the busiest riff: the stab strip 12 dB up on the
  stab as written (-28.7 against -40.5); on the piano -26.0. **Pump** at
  9 dB takes 2.3 dB off that strip.
- **Shuffle** at 100%: 119 of 696 notes in sixteen bars of `club 128`
  are later, by 22.9 ms, and no note is added or lost.
- **Shaker** at 100%: the hat strip 8 dB up. **Congas**: -33.4 dB RMS on
  their strip. **Riser**: peaks at -12.6 dB on its strip. **Vocal
  chops**: peak -17.0.
- **The limits hold** with every House dial at its most, the low shelf
  and the makeup at 6 dB and five faders up 6 dB, on all three presets
  (`tests/safety.rs`): the peak at -1.00 dBFS, under 160 Hz at -12.4 dB
  or less (the ceiling is -9), and under 25 Hz at -47.9 dB or less.

Found on the way: the pluck's filter at first opened in a jump a
millisecond into the note, which rang (the strip peaked 15 dB over the
other two layers in the browser engine). Its envelope now starts at the
top, in both engines.

### Builds and drops: the seventh batch

Built 2026-12-28 from `BUILDS_AND_DROPS_SPEC.md` (Eli: "we'll be building
out house music drops support ... go to town"). The House batch gave the
band its voices and its groove; the conductor was still a dub engineer,
whose drops are short and leave the kick or the bass in. This batch is
the arc a house record has: the floor goes for a **breakdown**, a
**build** leads out of it, there is a **breath** of silence, the band
**drops** back in, and for sixteen bars nothing is held back (the
**peak**). Six dials and a button, in both engines, and a seventh dial
that plays the same builds as a dub engineer would (see "The builds on
the dub presets", below). Every dial rests at
0, where every script, every note and every sample is what it was (see
"What was measured"). None of it has been heard.

| Name | Control | What it does |
| --- | --- | --- |
| Breakdowns | `x_breakdown` | 0 to 1. The conductor writes breakdowns into the script: the kick, the bass, its character and the second bass are cut for 4 to 16 bars while the chords, the chops and the visitors stay, and the band is back on a sixteen-bar line, into a peak of sixteen bars. The dial is how often (the odds at each sixteen-bar line are 25% + 65% of it), how long (4 or 8 bars under 35%; 8, 8, 12 or 16 to 75%; 8, 12, 16 or 16 above) and how much groove there must be between two (48 bars at the bottom of the dial, 32 in the middle, 16 at the top). From 40% a riddim of 64 bars or more has one at least. Half of them leave the hats, 35% take the hats too, and 15% take the snare as well until the build begins. |
| Snare build | `x_snare_build` | 0 to 1. Through the build the snare, and the clap with it by as much as Clap says, play a roll that doubles: over four bars a bar each of quarter notes, eighths and sixteenths and a last bar of sixteenths; over eight bars two of half notes, two of quarters, two of eighths and then the same two. From 45% the second half of the last bar is thirty-second notes, and from 70% three builds in ten end in triplets instead. Each hit is louder (from 30% of the roll's level to all of it), shorter (the noise from 140 ms to 45), brighter and higher (by up to 75% at full: a major sixth) than the one before. The dial is the roll's level, from 45% to all of it, and how far it climbs. The written snare, the ghost notes and the rolls into the echo stand down while it plays, and it stops at the breath. |
| Filter build | `x_build_filter` | 0 to 1. Through a breakdown the stab's filter goes from 32% of its cutoff to 215% (at full), the piano from dull to bright and the acid line's filter from 45% to 210% with more resonance, all along an eased curve; through the peak they stay a little open. And through the build the conductor rides the mix's high-pass up (from 60 Hz to 1680 at full), sends the snare, the stab and the melodica further into the chamber (toward -4 dB), brightens the chamber by up to 0.85 of an octave and opens the echo's feedback toward 0.78: all let go on the drop, or at the breath. |
| Pitched riser | `x_pitch_riser` | 0 to 1. A second layer of the riser, on the sigh's strip: two saws a little apart and a sine an octave over them, starting on the riddim's root (220 to 440 Hz) and climbing one octave over a four-bar build and two over an eight-bar one, faster toward the end, with a vibrato that speeds up, through a low-pass that opens. Nothing under 240 Hz. It plays with Riser at 0. |
| Pre-drop breath | `x_drop_gap` | 0 to 1. The last steps before the drop are silent: half a beat under 35%, a beat to 75%, and above that two beats before the return of a breakdown of eight bars or more six times in ten. Every voice is cut, the three returns are pulled down by 48 dB times the dial (their strips' `ride`, which was already there: no new processing), the mix's high-pass is let go, and for the breath's last two steps the echo's feedback is 0.15, so the build does not ring on over the drop. In a breath of a beat or more, with odds of 25% + 65% of the dial, one sound has it to itself, of whichever of these the dials have playing: a vocal chop on the root (two, a vowel apart, in a breath of two beats), a clap, the tonic chord with its filter open, or a spoken line or a recording. |
| Drop impact | `x_drop_impact` | 0 to 1. On the drop: a downward sweep with a splash of cymbal on its front (a bar long, a bar and a half over 50%), and from 15% a heavier kick: the one kick on the drop is up to 45% longer, falls from up to 25% higher and has a thump in it (180 to 65 Hz in 90 ms). It is the same drum on the same note, ahead of the same clipper, so its peak and its lowest note are what they always are. Over 25% the congas and the sixteenths of the driving hats are held back through the breakdown, and come in on the drop. And the first bass note after the drop is up to half as loud again (the body, the character and the layer), its body deeper with more of its harmonics on the front, and from 50% an octave down where the sub is allowed the note (Eli, hearing it: "extra attack extra deep and loud"). Where the bass's phrase has no note on the downbeat of the bar the drop lands in (a house roll plays between the kicks), the drop is given one: the phrase's lowest note, two and a half steps long, in place of what the phrase had before its third step, and that is the note made heavier. (Eli's mark of 2026-12-28, `tech house`, tagged "thin": the first bass note after the drop at bar 48 was a tenth of a second long and a sixteenth late. With the note on the downbeat, 35 to 100 Hz in the drop's first beat with the kick's fader down is 7.9 dB up, `tests/drops.rs`.) In the peak the vocal chops come more often (by 20% of the dial), over 50% nothing is played under 104% of its weight, and over 30% the spring is not struck on a drop that has this crash. |
| Crash bell | `x_crash_bell` | 0 to 1, resting at 1. The share of drops whose crash has the cymbal's four ringing tones under its noise (`sdCrashO`, `CrashO`: 1.4 to 5.3 kHz, which is heard as a bell). One draw a drop (the sequencer's `hash` of the bar, salt 977, times 29.3); where it is not taken the sweep is sent with `bell 0` and only the layer is left out: the crash's noise, the heavier kick and the bass note are on every drop as before. Every drop at 1, as it was. Eli, 2027-01-01: "the bell sound at the peak of drops in eg house genres is too common". 0.25 in the 61 presets that have a drop impact (not `biokinetics`). |
| Dub hand on the builds | `x_dub_build` | 0 to 1. The same builds, played the dub way. The breath keeps its echo: the returns are pulled down by so much less (not at all at full), and from 50% the echo is not emptied before the drop, so the band is cut and its tail hangs in the silence. On a share of the builds equal to the dial, the last beat before the breath is thrown into the echo (the snare, the stab and the skank; three times in ten the snare into the spring as well): "Now playing" says "throw into the breath". The crash on the drop is taken down by the dial, to nothing at full, and from 50% the spring is struck on a drop as the script has it, whatever Drop impact says. The roll climbs in pitch by so much less (not at all at full), and from 50% it never ends in thirty-second notes and ends in triplets six times in ten. And from 50% the sub's own return (`subout` of four bars or more, which leaves the kick and the bass's character in) is a drop a build leads out of, like the three that took the bass or the drums away. It does nothing alone: it needs one of the five dials above it. |
| Build & drop now | `build_now` | A button (the conductor's group on the Dials tab, and beside Strike on the Dub pads). The floor goes at the next bar line, the build is the last four bars before the drop, and the drop is on a four-bar line of the track: the first that leaves the build its four bars, so the floor is out for four to seven bars (it was always four, and the drop fell in whatever bar that made it). Then the breath, the drop and eight bars of peak, played with the dials as they stand. With the snare build, the filter build, the breath and the riser all at 0 it plays a build of its own (snare build and filter build at 60%, the breath at 50%, drop impact at 60%), so that it does something on any preset. It needs the band playing, does not start over one that is going, and does not go into the wash. With the conductor off only the notes of it are played (the roll, the riser, the crash): the cuts and the rides are the conductor's. Not saved. |

How it is put together:

- **One function says where a step stands in a build**
  (`buildAt` in `conductor.scd`, `build_info` in `conductor.rs`): in a
  breakdown, in its build, in the breath or in the peak, how far through
  each, and what this build's dials are. The conductor asks it for the
  desk and the sequencer for the notes. It is a function of the script,
  the builds asked for by hand, the dials and the step, and of nothing
  remembered, so joining a riddim in the middle of a build lands on the
  same roll, the same filter and the same breath.
- **A build leads out of a target.** A breakdown is one, and so is a build
  asked for by hand. With any of the five dials other than Breakdowns up,
  so is a dub drop of four bars or more that took the bass or the drums
  away (`bassdrop`, `bassroom`, `drumsonly`), over its last four bars:
  that is how one dial alone works on a dub preset. A drop that left the
  kick and the bass in (`chordsout`, `subout`, `drumsbass`) never is.
  (Later batches added two: the sub's own return, `subout`, from half the
  dub hand without crisp returns, and the intro.)
- **On a dance preset a drop comes back on an eight-bar line** (Eli,
  2027-01-01: "the _beat_ is right but sometimes it feels like they don't
  line up inside the 4 or 8 or 16 bars i would expect"). The plan's blocks
  are eight bars: the bass's phrase, who sits out and the dynamics change
  there. Breakdowns always came back on a sixteen-bar line, but the
  script's own drops began wherever the conductor stood on its walk of
  four bars at a time, so half of those with a build came back at the
  fifth bar of a block, and under the break a sub that had been out 5, 6,
  9 or 10 bars came back on any bar, with the roll and the crash. Now,
  where the returns are crisp (`x_tight_drops`, Four on the floor,
  Dancehall) or the break plays (`x_break`), a `bassdrop`, `bassroom`,
  `drumsonly` or `subout` of four bars or more is eight bars long from a
  line, and from the middle of a block four (twelve where nine or ten
  were drawn). No switch, at his word, and no number drawn for it. Drops
  of two bars, and those that leave the kick and the bass in
  (`chordsout`, `drumsbass`), are where they were; so is every drop of
  the dub presets. Over 60 tracks each of `tech house`, `techno`,
  `dubstep`, `grime`, `liquid` and `techstep`: every one of 1,209 drops
  with a build on an eight-bar line, half of them on a sixteen.
- **Breakdowns are a pass of their own at the end of the script**, with a
  generator of their own (three numbers for every sixteen-bar line and two
  more), so at 0 nothing is drawn. A breakdown has the script to itself
  from four bars before it to the end of its peak: every drop, strike,
  sweep, runaway, brake, freeze, catch, smear and receding that falls
  there is taken out. (The spec had the peak's second half open to them;
  a sweep into a return that was no longer there was the first thing the
  first dump showed.)
- **Each target has one number of its own**, from the step of its return,
  and the breath's length, the sound in it and the roll's ending are made
  out of that one. So they are the same on every hearing, they do not
  move when another dial does, and a build asked for by hand has them too.
- **In a breakdown the chords play** even where the riddim's plan has the
  stab sitting that block out, and in the peak nobody sits out. (The
  first passages posted had breakdowns with no chords in them at all: the
  plan had benched the stab for those eight bars.)
- **In the breath the sequencer plays nothing** but the one sound: a note
  begun there on a cut strip would ring on over the drop when the strip
  opened.
- **With Breakdowns or Pitched riser up, risers lead only into drops that
  have a build**: one sweep from the start of the build to the breath.
  The risers into every sixteenth bar, and into drops that left the kick
  in, are not played then. With both at 0 the riser is as it was.
- **The outside voices and a breakdown** (Eli, after hearing it: all
  three of these). No recording or spoken line of the script falls in the
  last two bars before a breakdown's drop: those are the roll's and the
  riser's. With "Headlines wait for a drop" on, a breakdown is a place
  they wait for: the nearest spoken line (a headline or an MC line)
  within 24 bars is moved to the breakdown's first bar, over the floating
  chords; over two presets' days about half of all breakdowns get one.
  And the voice that has the breath to itself (a spoken line or a
  recording) stops at the drop, without its held last vowel. Elsewhere
  the voices are as they were: their strips are not cut by a breakdown
  or a breath, so a line that is already being spoken is heard through
  it, dry.
- **Rides go home.** The returns' `ride` is set to 0 at every step outside
  a breath, on Stop, on a jump, on Reset, and when the conductor is
  switched off (which it was not, for any ride: see `BUGS.md`, 48).

Ten club presets use it (the dub presets' builds are below). The four house presets have the sigh's fader up (the riser and the
crash play on it): `tech house` from -8 to -4 dB, `piano house` from -10
to -5, `deep house` from -10 to -6, `club 128` from -12 to -6.

| Preset | Breakdowns | Snare build | Filter build | Pitched riser | Breath | Drop impact |
| --- | --- | --- | --- | --- | --- | --- |
| `tech house` | 50% | 80% | 65% | 55% | 85% | 80% |
| `piano house` | 50% | 65% | 75% | 70% | 60% | 75% |
| `deep house` | 40% | 15% | 70% | 25% | 35% | 45% |
| `club 128` | 45% | 55% | 70% | 40% | 65% | 65% |
| `techno` | 70% | 0 | 75% | 0 | 45% | 40% |
| `dark rumble` | 70% | 25% | 80% | 0 | 65% | 65% |
| `acid warehouse` | 20% | 50% | 85% | 30% | 70% | 70% |
| `ukg bounce` | 20% | 35% | 40% | 20% | 75% | 55% |
| `forest psy` | 50% | 60% | 80% | 50% | 70% | 75% |
| `darkpsy` | 45% | 45% | 85% | 30% | 70% | 80% |

Breakdowns was first 55% to 80% on the house presets, which Eli heard as
too many drops (at 80% a riddim was four breakdowns back to back). How
many a riddim has, over two days' riddims of about 154 bars: at 20%, one
in two of three riddims, none in one of six and two in one of six; at
40% to 50%, one or two about equally and never none; at 70%, one in a
third, two in half and three in a sixth. The second six presets (Eli:
"a couple drops per track" for `techno`, one for `acid warehouse`, two
for `dark rumble`, one for `ukg bounce`, and the two psy presets) have
the sigh's fader at -6 dB.

#### The builds on the dub presets

Built 2026-12-28 (Eli: "see if they could be adapted to the older dub
preset style ... make those presets a little more interesting"). The
builds already led out of a dub drop when one of the five dials was up;
no dub preset had one up. What a house build does that a dub engineer
would not is in the one new dial, `x_dub_build`, and eighteen dub presets
now have builds of their own, most with the dub hand at full, and each a
few of the House and techno voices at dub amounts. `e1`, `plain` and
`bare` are untouched. None of it has been heard.

| Preset | Breath | Drop impact | Filter build | Dub hand | And |
| --- | --- | --- | --- | --- | --- |
| `dub plate` | 45% | 50% | 30% | 100% | piano 35%, shaker 40%, mouth size 30%, other speakers 40% |
| `black ark` | 30% | 40% | 35% | 100% | congas 45%, shaker 45%, vocal chops 30%, squelch 12%, mouth size 50%, smear 40%, whisper 20% |
| `pressure` | 60% | 70% | 50% | 70% | kick rumble 25%, kick punch 30%, snare build 20%, crisp returns on |
| `nyabinghi` | 25% | 30% | 0 | 100% | piano 50%, congas 60%, shaker 40% |
| `ghost room` | 50% | 40% | 60% | 100% | vocal chops 40%, squelch 10% |
| `zion orbit` | 75% | 50% | 70% | 80% | riser 30%, mouth size 30%, held vowels 50%, ensemble 40% |
| `melodic` | 25% | 35% | 0 | 100% | piano 60%, shaker 30%, vocal chops 25% |
| `deep night` | 50% | 45% | 30% | 100% | kick rumble 35%, whisper 50%, held vowels 30% |
| `space echo` | 75% | 40% | 50% | 100% | riser 25%, smear 30%, held vowels 60% |
| `tunnel dread` | 50% | 60% | 40% | 100% | kick rumble 35%, mouth size 60%, whisper 60% |
| `call and answer` | 40% | 40% | 0 | 100% | piano 30%, vocal chops 50%, mouth size 30%, other speakers 60% |
| `on-u live` | 60% | 70% | 60% | 60% | squelch 8%, kick punch 40%, snare build 30% |
| `phrygian` | 35% | 40% | 40% | 100% | shaker 30% |
| `odd time` | 25% | 30% | 0 | 100% | congas 40% |
| `mc session` | 60% | 50% | 0 | 80% | vocal chops 30% |
| `berlin chord` | 25% | 30% | 60% | 100% | kick rumble 25%, pump 3 dB |
| `broken pole` | 50% | 30% | 30% | 100% | squelch 10% |
| `biokinetics` | 25% | 30% | 60% | 100% | kick rumble 40%, pump 2 dB |

What each borrowed voice is doing there:

- **Piano** (`x_piano`) takes a share of the written dub stab: the
  piano and the keyboard banging the chord together.
- **Congas and shaker** (`x_congas`, `x_shaker`) are the two-bar hand
  drum loop and the sixteenths, on the hand drums' and the hat's strips,
  so the spring and the chamber those strips feed are theirs.
- **Vocal chops** (`x_vox`) play on the melodica's strip, which feeds
  the echo; and a preset that has them may get one alone in a breath.
- **Squelch** (`x_squelch`) at a tenth is a creature now and then on the
  hand drums' strip. It is bright: at 20% it put 3 dB on 1 to 8 kHz of
  `dub plate`, which is why none has more than 12%.
- **Kick rumble** (`x_rumble`) under a one-drop kick is a long low room
  behind each kick; at 30% it adds 0.1 dB to 35 to 70 Hz.
- **Crisp returns** on `pressure` put the sub's returns on four- and
  eight-bar lines, where the breath and the heavy first note land.
- **The vocoder's colours** go to seven more presets that speak.
- **Not used**: the bass layer (at 30% it took 0.8 dB off 70 to 160 Hz
  of `dub plate`: its high-pass works against the bass's own second
  harmonic), the clap, the house riff, the driving hats, the acid
  sequence, the triplets, and Breakdowns (a breakdown clears the dub
  gestures out of some thirty bars around it: say if he wants to hear
  one on a dub preset).

What was measured:

- **The breath holds a tail** (`dub plate`, the bass drop that returns
  at bar 76, breath 50%): the last beat before the drop is at -53.4 dB
  with the dub hand at 0 and -29.7 at full, against -30.8 for the build
  before it; 35 to 100 Hz in the bar after the drop is -16.0 both ways.
  The SuperCollider engine over the same bars: -54.2 and -31.2, the
  build -31.1, the bar after -15.7 both ways.
- **The desk** in that breath: the band cut both ways; the returns at
  -24 dB and the echo emptied at 0, the returns at 0 dB, the echo left
  and the three throws opened for the beat before at full; nothing left
  open a bar later. One crash at 0, half its level at 50%, none at full.
- **The sub's return** is a drop from 50% and not below (`on-u live`,
  the sub out from bar 52 to 61), and the roll into it tops out a major
  third up at 50% and on its own pitch at full.
- **The two engines play the same notes** through three such returns
  (`sc_perf_16` to `18`: `dub plate`, `on-u live`, `pressure`), and with
  the dial at 0 the dev engine posts `sc_dump_1` and `sc_perf_3` as they
  were. `sc_dump_8` (`pressure`, now with crisp returns) and `sc_perf_9`
  (`melodic`, now with the piano, the chops and the shaker) were posted
  again.
- **Levels**, 150 s of each of the eighteen from bar 24 with the new
  settings against the old: the peak at or under -1.00 dBFS in all, 35
  to 70 Hz within 0.5 dB, 70 to 160 Hz within 0.5, 1 to 8 kHz up by at
  most 1.3 dB but for `on-u live` (2.9 before its squelch came down from
  12% to 8%), and under 25 Hz at -67 dB or less.
- **The limits hold** with the dub hand, the other build dials, the
  rumble, the punch, the congas and the chops at their most, the shelf
  and the makeup at 6 dB and five faders up 6 dB, over forty bars of
  `dub plate`, `on-u live`, `space echo` and `pressure`: the peak at
  -1.00 dBFS, under 160 Hz at -12.5 dB or less and -8.8 in its loudest
  second (`dub plate` with every one of those dials at rest: -8.4), and
  under 25 Hz at -47.5 dB or less.

What was measured (`tests/drops.rs`, `tests/safety.rs`, and the private
SuperCollider engine against the browser engine):

- **At 0 nothing changes.** The SuperCollider engine posts the dumps and
  passages it posted before (checked on six of them after the last
  change), and all thirteen older dumps and thirteen older passages of
  `tests/parity.rs` pass untouched but two: `sc_perf_11` and `12` each
  lose the one riser into a sixteenth bar that the two presets no longer
  play. The browser engine renders `e1`, `plain`, `techno`, `acid
  warehouse` and the four house presets with the dials at 0 (45 s each
  from bar 40) to the same samples as before, with the pools of voices at
  their old sizes. With the pools at their new sizes five of the eight
  differ: see "Found on the way".
- **The two engines play the same builds**: the whole script of each of
  the three house presets, breakdowns and peaks in it (`sc_dump_13` to
  `15`), and three passages through a breakdown, its build, its breath,
  the drop and the first bars of the peak, some 3,900 notes with every
  new argument in them (`sc_perf_13` to `15`).
- **And at the same levels**, each strip alone over a build and a drop of
  `tech house`: the riser with its pitched layer and the crash within
  0.7 dB in every band; the kick on the drop within 0.1 dB up to 1.6 kHz
  (2 dB in the band of its click, on one hit); the roll with its claps
  within 0.4 dB; the roll on the snare alone within 0.3 dB in all, with
  the rim's band (400 Hz to 1.6 kHz) 2 to 3 dB lower in SuperCollider.
- **Where breakdowns fall** (8,000 of them, six presets at six settings
  of the dial): the return on a sixteen-bar line, 4 to 16 bars long, a
  peak after each, the groove the dial asks for between two, and none of
  the script's own gestures from four bars before to the end of the peak.
- **The floor goes** (`tech house`, the riddim at 14:00): 35 to 100 Hz
  falls from -18.3 dB to -47.4 in the breakdown, and 250 Hz to 4 kHz is
  still there (-30.2 to -44.5). **The breath is quiet**: its second half
  is at -46.5 dB against -23.7 for the build before it, and with the dial
  at 0 the same stretch is at -19.8. **The band lands**: 35 to 100 Hz in
  the three bars after the drop is at -18.4.
- **The roll** over eight bars at 80%: 2, 2, 4, 4, 8, 8, 16 and 24 hits a
  bar, the pitch from 1.00 to 1.60, the level three times up.
- **Filter build** at full: the stab's cutoff from 420 Hz to 2,784
  through an eight-bar breakdown, and the chord strip's top (1.5 to
  8 kHz against 150 to 700 Hz) 12 dB up from its first two bars to its
  last two.
- **The pitched riser** alone at full: -36.9 dB in its second quarter and
  -24.8 in its last on its strip, with -81.7 under 200 Hz.
- **One dial alone on a dub preset**: `e1` with the breath at 50% has a
  breath before three of its drops' returns; 16 of 4,308 notes fall in
  them and are not played, and no other note moves.
- **A build asked for by hand** on `e1`, in both engines: the floor is cut
  on the next bar line, the high-pass climbs, the returns are pulled down
  for the breath, and on the drop everything is where it was. Stopped,
  switched off, reset or swapped for another preset in the middle of a
  breath, no ride is left down.
- **The limits hold** with all six dials, the riser, the clap and the
  kick punch at their most, the low shelf and the makeup at 6 dB and five
  faders up 6 dB, over forty bars of `tech house`, `piano house`, `deep
  house` and `acid warehouse` with a drop in them: the peak at -1.00
  dBFS, under 160 Hz at -14.3 dB or less and -9.9 in its loudest second
  (the ceiling is -9), and under 25 Hz at -46.2 dB or less. The
  SuperCollider engine over a breakdown and a drop of `tech house` and
  `piano house` at the same settings: -1.00, -10.5 in the loudest second,
  and -44.3 under 25 Hz.
- **The browser engine's load** is 9.9% of real time (`smoke.mjs`).

Found on the way:

- **The browser engine ran out of snares.** It had six, and a roll into
  the echo over ghost notes and a backbeat is more than six at once: the
  oldest was cut short. This batch needed more for the build's roll
  (ten, eight claps, four sweeps), and with them five of eight presets
  render differently from before with every new dial at 0. With the old
  pool sizes all eight are the same to the sample: the difference is the
  notes that are no longer cut. SuperCollider never had the limit.
- **The clap was 3 dB quieter in SuperCollider than in the browser**
  (`BUGS.md`, 49): fixed there.
- **A strip the conductor had pulled down stayed down when the conductor
  was switched off** (`BUGS.md`, 48): fixed in both.

### Jungle and drum and bass: the eighth batch

Built 2026-12-28 from `JUNGLE_DNB_PLAN.md` (Eli: "write the plan ... how
the presets would work", then "keep going do it all! i'll listen later").
The plan's one idea: **jungle is a dub riddim at half time with a break at
double time over it.** So the generator learns no new skeleton. The riddim
stays at 80 to 88 BPM, where the bass, the skank, the conductor and the
builds work as they do in dub, and one new layer in the sequencer, **the
break**, plays the drums at twice that. The same layer at the riddim's own
tempo is two-step garage, breakbeat and dubstep. Every dial rests at 0,
where every riddim, script, note and sample is what it was (see "What was
measured"). None of it has been heard. Nothing in it is a sample: the
break is the machine's own kick, snare and hat, played in a break's shape.

| Name | Control | What it does |
| --- | --- | --- |
| Tempo pin | `x_tempo_pin` | 0 to 180 BPM; under 60 is off. Every riddim's tempo is within 3% of the pin (the same random draw that picked a tempo before, so nothing else about a riddim moves), and Slower, Faster and House tempo are left out. Under a double-time break it is the half-time tempo: 86 is a break at 172. An input to the generator, so the day is dealt again; it rides in House tempo's place in the generator's inputs (0 off, 1 House tempo, 60 or more a pin), so the day's key and the script's key did not change. Tempo & form on the Dials tab. |
| Break | `x_break` | 0 to 1. Over 0 the break plays, and the written kick, snare, hats, ghost notes, the pocket's pickup and the rolls into the echo stand down. The dial is how much of it: every hit has a weight and plays when the weight is at least 1 less the dial, so the first kick and the backbeat are there from 1%, the other kicks by 30%, the hats or the ride by 50 to 60% and the last ghost note at 70%. |
| Double time | `x_break_double` | Switch. Off, a slot of the break is a sixteenth and a cycle of it is two bars. On, a slot is a thirty-second and a cycle is one bar: the break at twice the riddim's tempo. Then every voice plays straight (the riddim's swing leans what are the break's off eighths, and its lag would drag the break; Shuffle still works), and the pages show twice the riddim's tempo. |
| Which break | `x_break_kind` | 0 to 1. Six tables: halftime, two-step, roller, shuffle, funk break, tearout. A fifth of the dial apart they are one each; between two the riddim's seed picks. "Now playing" names it. With Second set of breaks on (`x_break_set`, batch 4 of New ground) the same dial picks from six more. |
| Chop | `x_break_chop` | 0 to 1. How often a cycle of the break is re-cut, and how hard: the dial times 0.15 in an ordinary cycle, 0.5 in the fourth and 0.9 in the eighth, never in the first of four. One of seven cuts: the second half replays the first; the third and seventh beats change places; the last four beats in the order 8, 7, 6, 5; the last two beats are the first beat four times at half its length; the last beat is four snare hits, each a semitone lower (eight over 60%); the last two beats are silent; the last two beats one and three semitones down. Over 60% two cuts may share a cycle. "Now playing" says "chopped". |
| Break pitch | `x_break_pitch` | -12 to 12 semitones. The kick's note, the snare's rim, body and noise and the hats' squares move together, and every decay is shorter or longer by the same ratio, as a sample's would be. (The band the hats are heard through moves by the square root, or an octave up would be above hearing.) The kick settles no lower than it ever did, whatever is asked. |
| Break swing | `x_break_swing` | 0 to 1. The break's odd slots later, by up to a third of a slot (29 ms at 86). Nothing else moves. |
| Break grit | `x_break_grit` | 0 to 1. The three drums' crunch up by half the dial and their decays down by a third, toward a twelve-bit sampler, each brought down by what the crunch adds (3.4, 1.9 and 1 dB at full) so that it peaks where it did. |

| Break squash | `x_break_squash` | 0 to 1. The quiet hits lifted toward the loud ones, as a break is that has been through a compressor: a hit's level is raised to the power of 1 less 0.7 times the dial, so a ghost note at a third of the snare's level is at seven tenths at full, and the ghosts have more of the drum in them. The snares, the ghosts and the tops only: not the kick, whose softer hits lifted would be more under the bass. Added after Eli first heard the break (2026-12-28: "it's awesome but ... the smaller drums that play in between the big hits are quiet, in the mix, for a dnb break"). On the roller the ghost notes are 10.2 dB under the backbeat and the hats 8.4 at 0; 5.9 and 5.0 at 60%, where the eight presets have it; 3.1 and 2.6 at full. |
| Reese movement | `x_reese_move` | 0 to 1. With the bass layer a reese (Bass layer is, from 75%), its low-pass rides over each note between 180 Hz and 180 Hz times two to the power of 3.5 times the dial (2 kHz at full), a little more resonant, on one of four shapes, another every eight bars: opening, closing, one swell, or a wobble in time that starts shut (a half, a quarter, an eighth or a triplet eighth of the riddim). Under the Wobble bass it is always the wobble. An open filter is a louder reese, so it comes down by up to 5 dB as it opens. "Now playing" says "reese opening" and so on. In the Bass group. |
| Sub roller, Reese steps, Wobble | `feel_bass` 14 to 16 | Three more Bass buttons, locked like the house styles (every onset kept; the plan changes length, weight and the upper layers). **Sub roller**: two or three notes a bar, 2.5 to 7.5 steps long, the first of each bar sliding in from the last of the bar before. **Reese steps**: one note of a bar and a half, then two or three short ones in the second bar, a third or a fifth away. **Wobble**: one held note a bar, the second bar sometimes two. The last two keep their lengths: the plan's length changes leave them alone. |
| Pad | `x_pad` | 0 to 1, its level. The chord (with its ninth or eleventh, as Ninths and elevenths says) held on the organ's voice and strip, with a slow front: from every fourth bar line or the chord's change to the next, four bars at the most, one voice on each side, the right one an octave up and half as loud. The front is half a bar to two bars, the same for eight bars, and never over six tenths of the note; the way out is half a bar, over the next one's front. It plays on where the plan has the chords sitting out (it is what is left then) and not in the airlock; the conductor's cuts of the organ's strip cut it. In Chords & melody. |
| Rave stabs | `x_rave` | Switch. With House chords up, the stab's riff is one of two of its own, by the riddim's seed, whatever Which riff says: three stabs and a rest (steps 0, 3, 6 and 16, 19, 22, with pickups), or stabs in pairs (2, 3; 10, 11; 18, 19; 26, 27). With Metal chords up they are the metal chord moved whole up and down, which is the sound of a sampled chord. No new voice. |
| Stretched | `x_mic_stretch` | 0 to 1, a share of the recordings. The old sampler's time stretch: the slice is played in grains of 40 to 90 ms at its own pitch, each begun only half to seven tenths of a grain after the one before, so it goes by that much slower and some of every grain is heard twice. A grain fades in and out over 3 ms, which is the buzz. On the Outside tab. |
| Fast chat | `x_mc_fast` | 0 to 1. The MC's ragga pace without the dembow: a share of the spoken lines equal to the dial are said at 1.32 to 1.72 times their speed, in the short phrases Dancehall dembow gives every line; and from 50% the conductor writes the lines as close together as it does under the dembow (with MC mode up). On the Outside tab. |
| Rewind | `x_rewind` | 0 to 1, a share of the builds. The tape brake over the build's last bar and through the breath: the echo's time stretches to 2.6 times, faster and faster, so everything in the loop sinks; the snare and the stab are thrown into the echo for the first half of the bar so that something is in it; the returns stay up through the breath and the echo is not emptied; and on the drop the time is let go, which is the tape catching up. It is the brake and the breath the conductor already had, aimed at a build. The clock does not move: a riddim's bar is a function of the time of day. "Now playing" says "rewind". It needs a build (one of the build dials up, or Build & drop now). In the conductor's group. |

The break's dials are a group of their own on the Dials tab, **The
break**, under Drums & groove.

How it is put together:

- **Six tables of thirty-two slots** (`breaks` in `seq.scd`, `BREAKS` in
  `seq.rs`), each hit a slot, a voice, a weight and a level. The voices
  are the kick, the snare, a ghost (the snare, soft and dull), a closed
  hat, the ride and an open hat. They are written from the shape of the
  styles and from no record; Eli's ears decide what stays.

  | Break | Kick | Snare | Ghost | Top |
  | --- | --- | --- | --- | --- |
  | Halftime | 0, 16; soft at 6, 19 | 8, 24 | 14, 30 | hats on the even slots, an open hat at 28 |
  | Two-step | 0, 10, 16, 26 | 4, 12, 20, 28 | 15, 31 | hats on the even slots, louder off the beat |
  | Roller | 0, 10, 16, 22, 26 | 4, 12, 20, 28 | 7, 14, 23, 30 | hats on every slot, accents on the even ones |
  | Shuffle | 0, 10, 16, 19, 26 | 4, 12, 20, 28 | 13, 29 | hats on every slot, the off ones loud |
  | Funk break | 0, 2, 10, 11, 16, 18, 26 | 4, 12, 20, 30 | 7, 9, 15, 23, 25, 28 | ride on the even slots, a crash on the one of every eighth cycle |
  | Tearout | 0, 6, 10, 16, 22, 27 | 4, 12, 15, 20, 28, 31 | 7, 9, 23, 25 | ride on the even slots, open hats at 14 and 30, the same crash |

  (The plan had the halftime's snare on slot 16 alone. That is the third
  beat of a bar only at double time; at sixteenths, where dubstep lives,
  it is the downbeat of the second bar. It is on 8 and 24: the third beat
  of each bar at sixteenths, two and four of the riddim at double time.
  And the plan's order had the funk break before the shuffle; they are
  swapped so that "funk break to tearout" is one stretch of the dial.)
- **One function gives a cycle of the break as it is played**, after the
  chop (`breakBar`, `break_bar`): it depends on the seed, the cycle and
  the dials and on nothing remembered. The sequencer plays it and the
  conductor aims its throws by it (`realHit`, `real_hit`): with the break
  on, a throw of the kick, the snare or the hat opens on the loudest hit
  of that voice the break really has in that bar, not on a written drum
  that no longer plays. The four dials that change the hits are in the
  script's key.
- **The hits go to the kick's, the snare's and the hat's own voices and
  strips**, so mutes, throws, the duck, the pump, the clap, the phaser and
  the builds act on the break without knowing it is there. Where the plan
  has a drum sitting out, the break's is out; it is silent in the airlock
  and in the breath; its snares stand down under the build's roll; a
  kick of weight 0.75 or over ducks what the kick ducks; the kick on a
  drop is Drop impact's. A breakdown cuts the kick's strip, so the break
  plays on through it as snares and ride.
- **The break's kick** is 60% as long as the riddim's and a fourth higher
  (75 Hz against 56, before Deeper), because there are up to seven to a
  bar where a one-drop has one. Its note is the kick's `freq`, which
  SuperCollider's drum always had and the browser engine's now reads.
- **The ride** is the hat with one new argument, `ring`: its six squares
  spread apart, its band-pass opens downward and the note is 0.4 s long.
  At 0 the hat is the hat it was. `tune` is the break's pitch. No new
  voice and no new strip. The **crash** is the sweep's cymbal splash,
  which the drops already had, on the sigh's strip.
- **The builds know the break** (`breakMode`, `break_mode`): the cycle a
  drop lands in and the one after it play clean and whole, whatever the
  dials (the kick of a drop on a full table); over the last two bars of a
  build the odds of a cut are the Chop dial itself; and the hole is not
  drawn where a breath follows. Under a break at double time the build's
  roll (`x_snare_build`) is one step faster, eighths to thirty-seconds of
  the riddim where it was quarters to sixteenths, and is tuned with the
  break.
- **The bass layer was taking level from the bass** (`BUGS.md`, 51): two
  high-passes at 85 Hz put its lowest octave in opposition to the body's
  second harmonic. It is turned over, in both engines. The plan asked for
  this to be measured before the reese was leaned on, and proposed moving
  the corner; turning the layer over fixes it at every corner.
- **The stretch is the recordings' only.** The plan had it on the spoken
  lines too. A spoken line is a vocoder's: the speech only opens and
  closes the bands of the riddim's chord, so playing it slower was
  already a change of pace and not of pitch (Vocoder variety does that).
- **The station and Totally random**: the pin and the double-time switch
  and Rave stabs jump at the half-way point and are not mixed (a tempo
  half way between 0 and 86 is not a tempo); a deal leaves the pin where
  it is and turns each of the two switches on three times in ten.

Presets (39 in all; `atmo dnb` was `atmospheric` and `techno` was `dub
tech` until Eli renamed them, 2026-12-28; `dubstep` is as he then saved it
from the panel):

| Preset | From | What it has |
| --- | --- | --- |
| `jungle dub` | `dub plate` | Pin 86, double time, Break 70%, the funk break, Chop 30%, swing 20%, grit 40%. Everything else is `dub plate`'s, the dub hand on the builds included: the pair to compare. |
| `ukg bounce` | itself | Break 80%, two-step at sixteenths, swing 55%, Chop 20%, grit 15%, in place of its written drums (it had "no two-step kick to switch to" since it was written). Its clap takes the break's backbeat. Its tempo is the draw's. |
| `ragga jungle` | `black ark` | Pin 84, double time, Break 85%, between the funk break and the tearout (the seed picks), Chop 65%, two semitones up, grit 60%, with the MC at 80%, Fast chat at 80% and the siren at 85%; four recordings in ten stretched; Rewind on half the builds; the congas kept. |
| `halftime` | `deep night` | Pin 85, double time, Break 55%, the halftime break (a backbeat on two and four of the riddim, hats at twice its pace), Chop 10%, grit 20%; the kick's rumble kept. |
| `techstep` | `tunnel dread` | Pin 86, double time, Break 80%, the two-step, two semitones down, grit 70%, Chop 25%; Reese steps under a reese layer at 80% moving 60%; Phrygian and the drone as its parent has them. |
| `atmo dnb` | `zion orbit` | Pin 82, double time, Break 75%, the roller, Chop 15%; Pad 70% with the organ's strip sent to the chamber; the sub roller bass; Breakdowns 40%; six recordings in ten stretched; the cloud and the ninths as its parent has them. |
| `liquid` | `melodic` | Pin 87, double time, Break 80%, the roller, Chop 20%; Pad 40%; its parent's piano and vocal chops; three recordings in ten stretched. |
| `dubstep` | `pressure` | Pin 140, the halftime break at sixteenths (the snare on three), Break 75%; the Wobble bass under a reese at 80% that wobbles at 85%; Drop impact 80%. |

Not built, from the plan's "later, and only if he asks": footwork (it
needs tables in triplets), a bus for the break (the kick's, the snare's
and the hat's strips through one drive and one compressor: the only thing
in the plan that would touch the signal path), and a hoover. Grit's "a few
dB further into the chamber" waits for that bus too.
(The bus was built on 2026-12-29, when he asked for hip hop's compressed
drums: "The drum bus" below. The sends are still taken ahead of it, so
Grit's few dB into the chamber are still not there.)

What was measured (`tests/jungle.rs`, `tests/drops.rs`, `tests/safety.rs`,
the dev SuperCollider engine):

- **At 0, nothing.** The older fixtures are untouched and all pass, and
  after each of the four batches the dev SuperCollider engine posted a
  few of them as they are (`sc_dump_1`, `8` and `14`, `sc_perf_2`, `3`,
  `12`, `14` and `16` among them). `scripts/dev-post.py` posts a fixture
  from the dev engine.
- **The two engines play the same notes**: sixteen bars of `jungle dub`
  (974 notes), the same with the tearout, the chop, the swing and the grit
  at full, the pitch five semitones down and the clap in (1,045 notes),
  sixteen bars of `ukg bounce` (956), and `jungle dub`'s day and script
  (`sc_perf_19` to `21`, `sc_dump_16`).
- **And the same sound**, each strip alone over the same seconds on the
  two engines: the kick within 0.2 dB in each band under 1 kHz, the snare
  within 0.5, the hats and the ride within 0.9 (the break pitched and
  gritty, and as it is).
- **The tables**: at 30% the funk break is 7 kicks and 4 snares; at 60%
  it has 4 of its ghosts and its 16 rides; at 100% all 33 hits.
- **Sixteen bars of `dub plate` at 86** are 16 kicks, 31 snares and 416
  hats; of `jungle dub`, 112 kicks, 160 snares and 512 hats. With Break at
  0 `jungle dub` is `dub plate` at 86, note for note. The bass and the
  chords are the same notes with the break on: only their swing and lag
  are gone.
- **Chop at 100%**, over 300 riddims: the first cycle of four is never
  cut, the eighth 540 times in 600, the fourth 299 in 600, the others 388
  in 2,400. At 0 and after a drop, never.
- **Break pitch**, each strip alone: the kick's energy centres on 57, 123
  and 305 Hz at -12, 0 and +12; the snare's on 263, 384 and 614; the
  hats' on 5.6, 6.1 and 7.1 kHz. An octave down with Deeper at 100% the
  kick has 12 dB less from 20 to 33 Hz than from 36 to 80.
- **Levels**, each strip alone at 86: the break's kick peaks 1.5 dB over
  the written one and is 5.5 dB up in level (seven hits for one); the
  snare 1.9 dB over; the hats the same. Grit at full moves no peak by
  more than 0.4 dB.
- **The limits hold, and the sub sees no more**: 40 bars of `jungle dub`
  and `ukg bounce` with the low shelf and the makeup at 6 dB, the drums'
  faders up, the break at full, an octave down, Deeper, chopped and
  gritty. Peak -1.00 dBFS. Under 160 Hz the whole passage is up to 1.1 dB
  louder than with the written drums (-11.3 against -12.4), and its
  loudest second is no louder (-9.2 to -9.7 against -9.2: the ceiling is
  -9).
- **No note is cut short** in the browser engine (which has pools of four
  kicks, ten snares and ten hats where SuperCollider has none): a minute
  of the tearout and of the roller at full with the shaker, the clap and
  the chop, counted by a counter the pools now keep
  (`dsp::band::cut_short`).
- **The bass layer**, the bass and its character and the layer alone,
  70 to 160 Hz with the layer at 0, 30, 60 and 100%: on `deep house` with
  the organ -27.3, -26.5, -25.9, -25.0 dB (it was -27.2, -28.0, -28.7,
  -29.6); the same shape for the pluck and the reese and on `dub plate`
  and `tech house`; 35 to 70 Hz within 0.1 dB throughout.
- **The reese as it moves**, the layer alone on a held note: 500 Hz to
  4 kHz is 9 dB up with the dial at 100% (-37.3 against -46.5), its
  colour (that band against 80 to 500 Hz) changes by 25 to 30 dB over
  the passage against 12 to 14 at rest, it peaks 3.3 dB over the reese
  at rest, and under 60 Hz it has nothing either way (-74 dB). On the
  two engines it is within 0.4 dB in every band, moving and at rest.
- **The three bass styles**, 60 riddims of each at 86: the sub roller
  2.8 notes a bar, 2.5 to 7.5 steps long, the first of every bar sliding
  in; reese steps a note of 16 to 22 steps and then two or three of 0.9
  to 2.5; the wobble 1.4 notes a bar, the middle one 10.6 steps long. No
  note under D1. Dumps and passages of `techstep` and `dubstep`, and of
  the sub roller with the reese at full, from the dev SuperCollider
  engine (`sc_dump_17` to `21`, `sc_perf_22` to `26`: `ragga jungle` and
  `halftime` are among them).
- **The held notes inside the limits**: forty bars of each style with
  the reese moving at full, the octave drop, the tails, Deeper and Drop
  impact at 100%, the low shelf and the makeup at 6 dB
  (`the_break_at_its_most_stays_inside_the_limits`).
- **The pad**, the organ's strip alone at 86: with the pad at 100% the
  strip is 4.3 dB up (-31.7 against -36.0 for the organ's bubble alone),
  peaks 5 dB under the skank and is 5 dB over it in level, has nothing
  under 150 Hz (-63 dB), and its level moves by 7 dB where the bubble's
  moves by 39. Its level at full is one number, set by that measurement
  (`padLevel`, `PAD_LEVEL`: 0.3). On `atmo dnb` the two engines are
  within 0.6 dB in every band. The browser engine has ten organ voices
  for it (it had four), and cuts none short in a minute.
- **The stretch**, a tone climbing from 300 Hz to 2.4 kHz as the
  recording, 1.7 s in: played plain it has got to 1,268 Hz; stretched to
  50, 60 and 70% it has got to 772, 882 and 992 Hz (a player at those
  speeds would be at 786, 883 and 980), at the clip's own pitch, within
  0.5 dB of the plain slice. On the dev SuperCollider engine the same
  clip stretched is within 0.2 dB of plain and sits lower in the climb.
- **Rave stabs** on `tech house`: the stab plays steps 2, 3, 10, 11, 18,
  19, 26, 27, 30, 31 of two bars. **Fast chat** on `mc session` with MC
  mode at 70%: 10 spoken lines in the script of the riddim at 14:00, and
  23 with Fast chat at 100%.
- **Fixtures for these**: `atmo dnb` and `liquid` (`sc_dump_22`, `23`,
  `sc_perf_27`, `28`), and sixteen bars of `tech house` with the rave
  stabs as a metal chord and the pad at full (`sc_perf_29`). `ragga
  jungle`'s were posted again with Fast chat in its script.
- **The roll at double time**: a four-bar build of `jungle dub` has 4, 8,
  16 and 24 hits a bar at sixteenths and 8, 16, 32 and 32 at double
  time, and with the break seven semitones up its first hit is at 1.50
  of its pitch. A passage through that build on the two engines, with
  the break cut hard into the drop and clean after it (`sc_perf_30`).
- **The rewind**, on a build asked for by hand (`tests/drops.rs`): the
  echo's time reaches 2.60 times its own with the echo's return at 0 dB,
  is back within a bar of the drop, and nothing is left behind after the
  peak; at 0 it does not move. On the dev SuperCollider engine the same
  build takes it from 0.437 s to 1.136 s (2.60 times) and back, with the
  returns up and "rewind" said.
- **The break through a breakdown** was not rendered apart: a breakdown
  mutes the kick's strip and leaves the snare's and the hat's, and the
  break's notes are on those strips.
- **The squash and the subsonic margin.** With the tearout an octave
  down, Deeper and the squash at full, the low shelf and the makeup at
  6 dB, what is left from 5 to 25 Hz after the subsonic filter is 29.4 dB
  under the bass (30.3 without the squash). The other tests of the band
  ask 30; this one asks 28, by Eli's word ("let's just drop the margin").
  The peak (-1.00 dBFS) and the sub's ceiling held throughout, and the
  filter, the limiter and the ceiling were not touched.
- **The browser engine's load** with the tearout at full at double time
  is 11.9% of real time against 9.8% without the break (`smoke.mjs`).

### Story: the ninth batch

Built 2026-12-28 from `STORY_PLAN.md` (Eli: the rising build "once per,
not twice"; "come into the drop with a new bass pattern, or with triplet
bass"; "what else can we add to the conductor such that tracks get a
little more of a story"). A track was a steady state: every build was the
same build, a drop almost never brought a new bass phrase, and nothing
had a beginning or an end. This batch gives every track **one main
drop** and eight dials that make the rest of the track point at it, in a
group of their own on the Dials tab (Story), in both engines. Every dial
rests at 0, where every script and every note is what it was. None of it
has been heard.

**The main drop** is one of the track's builds (`main_of` in
`conductor.rs`, `mainOf` in `conductor.scd`). With breakdowns it is the
last one that still has 24 bars of track after it, or the last. Without,
it is the longest dub drop a build leads out of, and of equals the one
nearest three fifths of the way through. A build asked for by hand is
always played as one. The intro's is never it. `build_info` answers
`main` for every step, and `story_at` / `storyAt` says where a bar stands
in the track.

| Name | Control | What it does |
| --- | --- | --- |
| Once a track | `x_once` | 0 to 1. A build that is not the main drop's is, on a share of them equal to the dial, a small one: no climbing tone in the riser and the noise at 60%, no rewind, the filter build at half its depth, the roll without its thirty-second or triplet ending and climbing half as far, a breath of half a beat with nothing alone in it, and the crash at half. The heavier first bass note stays. At full the pitched riser plays into the main drop and nowhere else. |
| Switch-up | `x_switch` | 0 to 1. The bass comes back from a drop with another phrase and keeps it for the peak (sixteen bars after a breakdown, eight after a dub drop) and from there until the plan's chapter ends, which is where the plan would have changed the bass itself. The main drop first: its odds are twice the dial, a lesser drop's twice the dial less one. Under a break, the break is the next of the six for the same bars. |
| Triplet drop | `x_drop_trip` | 0 to 1. The bars after a drop are in triplets: four after the main drop, two after another, with the same odds as Switch-up. The first beat of the drop's own bar is the phrase's, so the heavy note is on the one. Where the kick is four on the floor it is the gallop of Psytrance triplets (the second and third of each beat's three, and the hats with it), on the note the phrase would be holding and not on the root. Elsewhere it is six notes to the bar, each 2.2 steps long, on the notes the phrase would be holding, and the drums play straight. |
| Intro | `x_intro` | 0 to 1. The first 4 bars (under 35%), 8 (to 75%) or 16 (above, where the track has 96 bars) are an intro: the bass's three strips are cut for all of it, and for its first half the chords (a four-on-the-floor preset, where the snare waits with the bass), the break's kick (a preset with a break) or the organ and the stab (the rest). The bass's entrance is a build like any dub drop's, and never the main one. None of the script's own drops or desk moves (strike, sweep, runaway, brake, freeze, catch, smear, recede, strip sweep) falls in the intro, and no drop begins in the eight bars after it; throws of voices that are playing, visitors and the outside voices still do, and so can the signature move. Not on a track under 48 bars. |
| Arc | `x_arc` | 0 to 1. Breakdowns are placed: the last one drawn moves toward the sixteen-bar line nearest three fifths of the way through, the first of two or more toward a third of the way, each by the dial's share of the distance in steps of sixteen bars. A breakdown with no room before the main one is left out, so the main drop is the last. From 50% the main one is the longest the Breakdowns dial has and the first the shortest. Without breakdowns, from 50%, the dub drop nearest three fifths of the way is made eight bars long where the four bars before it are free. That drop is then the main one, whatever its length (below 50% the main drop without breakdowns is the longest dub drop); this needs one of the five build dials up, since a dub drop is a target only then. From 50% no other drop falls in the sixteen bars before the main one begins. And the tension climbs by 0.3 of the dial over the 24 bars to eight before that place, and sits 0.2 of the dial lower just after it, coming back over sixteen bars. |
| Saved for the drop | `x_saved` | 0 to 1. On a share of the tracks equal to the dial, one voice is silent until the main drop and plays from there on: one of the congas, the shaker, the piano, the vocal chops, the pad, the bass layer, the acid sequence and the driving hats, of those the preset has over 5%, by the riddim's seed. |
| Outro | `x_outro` | 0 to 1. The last 8 bars before the wash (16 from 75%, where the track has 96) are an outro: on a dub preset the chords are cut and the drums and bass play into the wash; on the others the bass is cut, and for the second half the chords and the snare (four on the floor) or the break's kick. Not over a breakdown or its peak, nor on a track under 64 bars. |
| Signature move | `x_motif` | 0 to 1. One figure belongs to the track: a throw of the snare, the stab or the skank into the echo, the spring or the chamber, in the same fourth bar of every sixteen, with odds of the dial each time; and after it nothing, the spring struck on the next downbeat, or a sweep through the bar. In the last third of the track the throw goes to the next effect. The script's own throws of those two bars stand down. "Now playing" calls it "signature". |

How it is put together:

- **Every chapter of the plan has a second phrase** (`switches` in the
  riddim record, from a generator of its own: twenty-eight numbers a
  chapter). It is the first of a list that is other notes than the
  chapter's phrase once both are written out. A free style (drone,
  answer, pulse, slide, walk) first tries three fresh phrases of its own
  style, each bar's first note put where the phrase has it. Then, and
  for a locked style, the phrase keeps its onsets and one thing on them
  changes: the last beat of the second bar answers on another note of
  the chord, every fourth note on the root goes up an octave, or the
  last beat of the second bar is left empty. (A change of octave can
  fold back onto the same note under the sub's ceiling, which is why
  the test is on the notes as written out.)
- **Each drop makes its choices out of its one number**, as a build
  does, so they are the same on every hearing.
- **The intro and the outro are cuts in the script** (`mute` gestures
  named `intro`, `intro layers`, `outro`, `outro layers`), written in
  passes of their own at the end, so everything that reads the script
  (the throws that are not sent to a cut voice, "the bass returns", the
  risers) treats them as it treats a drop. A riser does not climb into
  the outro.
- **Under a break the throws are aimed again**: where the second phrase
  plays, the drums' throws go to the hits of the break that plays there.
- **"Now playing"** says "intro", "main drop in 12 bars" (from sixteen
  bars out), "after the main drop", "outro", "new bass", "triplet drop",
  and which voice is saved for the drop.
- **Left alone, by Eli's word**: the Siren visitor and the tape brake,
  which still draw for each drop by themselves.

The presets (36 of 39; `e1`, `plain` and `bare` are untouched):

| Family | Once | Switch-up | Triplet drop | Intro | Arc | Saved | Outro | Motif |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `dub plate`, `black ark`, `nyabinghi`, `melodic`, `call and answer`, `odd time`, `phrygian`, `mc session`, `on-u live` | 100% | 35% | 15% | 40% | 50% | 50% | 50% | 60% |
| `deep night`, `ghost room`, `space echo`, `zion orbit`, `tunnel dread`, `berlin chord`, `broken pole`, `biokinetics`, `pressure` | 100% | 25% | 10% | 60% | 50% | 40% | 60% | 50% |
| `tech house`, `piano house`, `deep house`, `club 128`, `ukg bounce` | 100% | 60% | 15% (`deep house` 0) | 80% | 80% | 70% | 80% | 30% |
| `techno`, `dark rumble`, `acid warehouse` | 100% | 30% | 25% | 100% | 60% | 80% | 100% | 20% |
| `darkpsy`, `forest psy` | 100% | 60% | 75% | 60% | 80% | 50% | 60% | 20% |
| `jungle dub`, `ragga jungle`, `atmo dnb`, `liquid`, `techstep`, `halftime` | 100% | 70% | 20% (`halftime` 40%) | 90% | 70% | 60% | 60% | 40% |
| `dubstep` | 100% | 90% | 50% | 100% | 100% | 50% | 60% | 30% |
| `dark dancehall` | 100% | 40% | 30% | 50% | 50% | 50% | 50% | 50% |

So on a roots dub preset seven main drops in ten bring a new bass phrase
and three in ten are in triplets, and no lesser drop has either; on
`dubstep` every main drop has the new phrase and eight lesser drops in
ten.

What was measured (`tests/story.rs`, `tests/safety.rs`, `tests/parity.rs`,
and the private SuperCollider engine against the browser engine):

- **Before** (seventy-two tracks of every preset): 2.6 to 3.4 builds a
  track on the club presets and 3.8 to 5.2 on the dub ones, all played
  alike; and about one build in eight landing where the bass phrase
  changes, which is chance. `STORY_PLAN.md`, section 2, has the table.
- **At 0 nothing changes.** Every older dump and passage passed
  untouched before the presets were given the dials (`parity.rs`), and
  the dev SuperCollider engine posted `sc_dump_14` as it was.
- **The two engines write the same story and play it the same**: six
  scripts with the dials up, every chapter's second phrase in them
  (`sc_dump_24` to `29`: locked styles, free ones, the forms, a break),
  and six passages, some 2,850 notes (`sc_perf_31` to `36`: a small
  build, the main drop in a gallop and in broad triplets, the second
  phrase, an intro, the next break, a saved voice). Every fixture of a
  preset that got the dials was posted again from the dev engine.
- **Once a track**: 32 tracks of four club presets have 86 pitched
  risers with the dial at rest (2.7 a track) and 32 with it at full, each
  ending on the main drop; and every build but the main one is small.
- **Switch-up**: on five presets the bass in the four bars after the
  main drop is other notes than with the dial at rest, it is the
  chapter's second phrase to the end of the chapter and for the peak at
  least, and from the next chapter the notes are the plan's again.
- **Triplet drop**: sixty bars on five presets. Eight bass notes to the
  bar on thirds of the beat where the kick is four on the floor, six
  evenly spaced elsewhere, four bars and not five, and the drop's own
  bar begins on its downbeat.
- **Intro**: on five presets the bass is cut to the intro's last bar
  line and open on it, a voice that is not cut plays in every bar, and
  no drop of the script is in it or in the eight bars after.
- **Arc**: 120 placed breakdowns return on the sixteen-bar line nearest
  three fifths of the way through, each the track's last, with no dub
  drop in the sixteen bars before it; and 120 main dub drops with the
  same sixteen bars free.
- **Saved**: fewer notes before the main drop and the same notes after.
- **The limits hold** with Switch-up, Triplet drop, the intro, the arc,
  the outro and the signature move at their most, Once a track at rest
  (every build a full one), the build dials and the kick's punch at their
  most, the low shelf and the makeup at 6 dB and five faders up 6 dB, on
  `dub plate`, `pressure`, `tech house`, `techno`, `forest psy`, `jungle
  dub`, `dubstep` and `dark dancehall`, over forty bars from the first
  bar and forty from twelve before the main drop: the peak at -1.00 dBFS
  in all sixteen, under 160 Hz at -10.3 dB or less and -8.6 in its
  loudest second (`techno`'s intro; `dub plate` with no Story dial up was
  -8.4), and under 25 Hz at -42.9 dB or less.

Where the build left the plan:

- The Siren visitor and the tape brake are untouched, and the new phrase
  stays to the end of the chapter (Eli's answers to its questions).
- The second phrases are one for every chapter of the plan, in the
  chapter's own style, not two a riddim in a neighbouring style; and a
  locked style has three changes, not four (the long and the short
  notes of Reese steps and the wobble do not change places).
- The intro thins a break by cutting its kick, not by a high-pass. A
  filter that opens through the intro is the Filter build's, where the
  preset has it.
- Arc does not hold the density down through the intro, and a second
  breakdown is kept only before the main one.
- Saved for the drop has no row of switches for which voices may be
  saved, and the ride and the kick's rumble are not among them.
- **Not built**: the plan's 7.2, a spoken line moved into the intro and
  the outro.
- Known and left: a throw of the bass's character or of the hats in a
  bar of triplets is still aimed at the straight phrase's hit.

### New ground: the tenth batch onward

Built from [`NEW_GROUND_PLAN.md`](docs/NEW_GROUND_PLAN.md) (Eli,
2026-12-29: "why don't we build it all, eh? the key is to not lose the
essential character of what we have so far"). Nine batches, numbered 0
to 8 as the plan numbers them (eight until batch 6, "The desk decides",
was added on 2026-12-29 and the two after it moved down one), each a technique, the presets it unlocks,
and a light retrofit to a few presets that were there. The plan's section
2 is the rule for all of it: at rest nothing moves; `e1`, `plain`,
`bare`, `biokinetics` and `dubstep` are never touched; a retrofit is at
most five presets a technique and two techniques a preset.

**Who has what** (the retrofits; the plan asks for this table to be kept):

| Preset | Technique | Dial | Since |
| --- | --- | --- | --- |
| `piano house` | Key change | `x_key` 0.2, a tone | batch 1 |
| `club 128` | Key change | `x_key` 0.2, a tone | batch 1 |
| `liquid` | Key change | `x_key` 0.2, a tone or a minor third | batch 1 |
| `berlin chord` | Chorus | `x_chorus` 0.2, the chorus | batch 2 |
| `deep house` | Chorus | `x_chorus` 0.2, the chorus | batch 2 |
| `atmo dnb` | Supersaw | `x_super` 0.25 | batch 3 |
| `forest psy` | Arpeggio | `x_arp` 0.2, sixteenths, its own order, two octaves | batch 3 |
| `on-u live` | Gated room | `x_gate` 0.2 | batch 4 |
| `mc session` | Gated room | `x_gate` 0.2 | batch 4 |
| `dark dancehall` | Machine drums | `x_kit` 0.33 | batch 4 |
| `club 128` | Machine percussion (its second: it is full) | `x_machine_perc` 0.3 | batch 4 |
| `halftime` | 808 | `x_808` 0.3 | batch 5 |
| `dark dancehall` | 808 (its second: it is full) | `x_808` 0.25 | batch 5 |
| `black ark` | The brake decides the key | `x_brake_key` 0.4 | batch 6 |
| `space echo` | The brake decides the key | `x_brake_key` 0.4 | batch 6 |
| `zion orbit` | Key change, led by the held chord | `x_key` 0.25, `x_hold_key` 1 | batch 6 |
| `dub plate` | Bass on the echo's rhythm | `x_echo_bass` 0.4 | batch 6 |
| `on-u live` | Bass on the echo's rhythm (its second: it is full) | `x_echo_bass` 0.4 | batch 6 |
| `black ark` | Ring modulator (its second: it is full) | `x_ring` 0.15, fixed | batch 7 |
| `space echo` | Ring modulator (its second: it is full) | `x_ring` 0.2, fixed | batch 7 |
| `tunnel dread` | Ring modulator | `x_ring` 0.15, tuned | batch 7 |
| `zion orbit` | Beatless (its second: it is full) | `x_beatless` 0.2 | batch 7 |
| `jungle dub`, `ragga jungle`, `techstep` | Half-time drops | `x_half_drop` 0.4 | batch 8 |
| `liquid` | Half-time drops (its second: it is full) | `x_half_drop` 0.4 | batch 8 |
| `piano house` | Tempo lift (its second: it is full) | `x_lift` 0.5 | batch 8 |
| `dub plate` | Slowing into the wash (its second: it is full) | `x_rit` 0.5 | batch 8 |

#### Batch 0: presets from what was there

Built 2026-12-29. No engine code: three presets out of dials that
existed, to find how far the machine already reached. 42 presets in all.
None has been heard. None raises `bass_shelf_db`, `bus_makeup`,
`bass.fader`, `glue_makeup` or `band_trim` above its parent's
(`tests/ground0.rs` holds that).

| Preset | From | What it has |
| --- | --- | --- |
| `trip hop` | `ghost room` | Pin 88; Break 65% on the funk break at sixteenths (Double time off: a cycle is two bars, the backbeat on two and four of the riddim's own bar); Break swing 35%, grit 60%, squash 40%, Chop 10%, two semitones down; the Sub roller bass; Pad 50% with the organ's strip sent to the chamber at -12 dB; Crunchier 60%, Deeper 80%. The room, the echo, the voices and the conductor are its parent's. |
| `deep 140` | `pressure` | Pin 140; Break 45% on the halftime break at sixteenths (the snare on three; at 45% the hats are on the beats only and the ghost snares are out); the Sub roller bass with Bass presence 20%, no layer, the fold off and the character's fader at -9 dB; Sparser 75%, Restless 50%; the drone 50%; Drop impact 20%; the echo's feedback 0.62, the chamber 6 s with the cloud at 25%; the conductor less dense and wetter; the kick's rumble, the punch and half the rolls and sirens out. Made from `pressure` and not from `dubstep`, which is Eli's file. |
| `minimal` | `tech house` | Clicks and taps 80% with the hand drums' fader at 0 dB; the shaker, the congas and the vocal chops out; House chords 20% on the metal chord (85%); Sparser 45%; the hat's phaser 60 to 70%; Clap 60%; the room 0.9 s; Breakdowns 25%, a smaller roll and riser; Shorter songs 30% (longer tracks; its parent has 100%); the pluck layer at 50%. |

`steppers`, the plan's fourth, is **not made**: it cannot be from what is
there. Four on the floor (`x_four_floor`) is the only dial that gives
every riddim a steppers kick, and it also moves the snare to two and
four (a house backbeat: the sound system's steppers keeps the rim on
three), takes the swing and the lag to none and switches on Crisp bass
returns. Without it one riddim in four is a steppers at Sparser 0 and
fewer above. What is missing is a dial that weights the skeleton's draw
and nothing else. It is built in batch 4, and the preset with it.

What was measured (`tests/ground0.rs`, `tests/safety.rs`, the dev
SuperCollider engine), on the riddim at 14:00 on 2026-12-26:

- **`trip hop`**, bars 24 to 40, at 86 BPM: 56 kicks, 64 snares with the
  loud ones on steps 4, 12 and (every second bar) 14, 128 rides, 32 bass
  notes and 8 held chords of the pad. Every kick, snare and hat is the
  break's. The break's odd sixteenths are late by 0.28 of a sixteenth
  (its own swing and the riddim's): about 64% swing.
- **`deep 140`**, the same bars at 140 BPM: 32 kicks, the snare's loud
  hits on step 8 alone, 65 hats, 48 bass notes, none of the layer; its
  parent there has 25 kicks, 124 hats and 39 bass notes. Bar for bar it
  plays fewer notes than `pressure`; second for second more, since
  `pressure`'s riddim there is at 109 BPM. (At Break 50% it had 127 hats
  and was no sparser than its parent, which is why it is at 45%.)
- **`minimal`**, bars 8 to 24 at 123 BPM: 126 hats where `tech house` has
  456, 217 notes on the hand drums' strip (all clicks and taps) where
  `tech house` has 123 (congas and clicks), 24 stabs for 32, the same 64
  kicks, 66 claps and 95 bass notes.
- **The two engines play the same notes**: sixteen bars of each
  (`sc_perf_41` to `43`) and each one's day and script (`sc_dump_32` to
  `34`), posted from the dev SuperCollider engine.
- **The limits hold**: forty bars of each from bar 20 and from bar 60
  with the low shelf and the makeup at 6 dB, five faders up, and what the
  preset leans on at its most (the break whole, gritty, squashed, chopped,
  an octave down and Deeper, with octave drops, tails and Drop impact at
  full; for `minimal` the clicks, the punch, the layer and the chords at
  full). The peak -1.00 dBFS; under 160 Hz -11.0 to -13.9 dB (the ceiling
  is -9), the loudest second -8.9 to -10.7; under 25 Hz 44 dB or more
  under full scale.
- **Both pages list every preset file** in a genre, and the same ones
  (`every_preset_is_on_both_pages_lists`): a preset left out would show
  under "Yours" as if Eli had saved it. `trip hop` is under a new
  heading, Downtempo and ambient.

#### Batch 1: key change at a drop, and major keys

Built 2026-12-29. Two things that are both harmony. Three dials, each at
rest at 0, where every riddim, script, note and sample is what it was
(no fixture from before the batch moved; the dev SuperCollider engine
posted ten of them again as they are). Nothing has been heard.

| Control | Name | What it does |
| --- | --- | --- |
| Key change | `x_key` | 0 to 1, in Story. The band comes back from a drop in another key. The dial is the share of drops that draw a change, the main drop first, as Switch-up's are counted: the main drop's odds are twice the dial and a lesser drop's twice the dial less one. So up to 50% it is the odds for the main drop alone, at 50% the main drop of every track, and at 100% every drop. Each drop's choice is made from its own number, so it is the same on every hearing. The key holds until the next drop that draws a change. |
| Key change is | `x_key_move` | 0 to 1, in Story. Up a tone at 0, up a minor third at 50%, up a fourth at 100%; between two of them each drop's own number picks. |
| Major keys | `x_major` | 0 to 1, in Chords & melody. The odds that a riddim is in a major key, whatever minor it had drawn: ionian one time in three, mixolydian (the flat seventh: the major key of reggae and of disco) two. An input to the generator, like Phrygian: the day is dealt again. |

How the key change is put together:

- **The conductor decides** (`keyOf` in `conductor.scd`, `key_of` in
  `conductor.rs`), from the same list of targets `storyOf` reads: the
  script's breakdowns, and its dub drops of four bars or more where a
  build dial is up (the sub's own return too from half the dub hand).
  **A preset with no breakdowns and no build dial has no targets, and
  the dial does nothing on it.** It is a function of the script and the
  bar and nothing remembered, so joining half way lands in the right
  key. Exported as `keyAt` (`key_at`): the semitones to add at a bar.
- **Going home.** From another key, a drop that draws a change goes home
  half the time and moves again the other half, and goes home too where
  the move it drew is the key it is in. So the band is never further
  than a fourth from home, and with the move's dial on one move (0, 50%
  or 100%) the drops go away and home by turns. The wash and the airlock
  are in whatever key the last drop left; the next riddim starts in its
  own.
- **The sub.** The riddim's root is between D1 and A1. The move is up
  where the new root is at or under B1; otherwise the same move an
  octave down, where that is at or over the lowest note; otherwise the
  next smaller move. (The plan had "otherwise no change": a dial that
  does nothing on some riddims is what made Eli doubt the dials.) From
  roots D1 to F#1 every move is up. From G1 and Ab1 a fourth does not
  fit and a minor third is played. From A1 a minor third does not fit
  and a tone is played, and a fourth is seven semitones down, to D1.
  `band.safeHz` is still on every bass note: a note the phrase has under
  the root, moved down with it, is raised an octave.
- **How it reaches the notes.** For the length of a step the sequencer
  plays from a copy of the riddim with its root moved (`playStep` in
  `seq.scd`, `play_step` in `seq.rs`), so that every voice that finds
  its pitch from the root follows: the bass, its character and its
  layer, the second bass, the chords, the pad, the melodica and the
  horn, the hand drums and the congas, the pings, the acid sequence, the
  creatures, the vocal chops, the pitched riser, the drone, the spoken
  lines' chord. The chords stay in their octave (each voice folds its
  notes into its own register), so a chord a tone up is the same shape
  with one note turned under. The riddim's own record is not touched,
  so the generator, the plan and the clock know nothing of it. With the
  dial at rest the copy is never made.
- **What rings across the change.** A held chord of the pad and a
  drone's note end at the change and begin again in the new key. The
  tunnel is tuned again there. The echo's tail is left as it falls: a
  breath before the drop empties it, and with the dub hand on the builds
  it hangs through the breath in the old key (a question for Eli's ear).
- **A build asked for by hand** ("Build & drop now") is played as a main
  drop, so it is the quick way to hear the dial: its change lasts its
  eight bars of peak, and then the key is the script's again.
- **The pages**: "Now playing" says "in F#, up a tone from home", and
  the key beside the tempo is the key now.
- **Not in the script's key** (`ensure`), where the plan had it: the
  script has nothing in it that depends on the key. The two dials are
  read at every step and nothing is dealt again when they move.
- **The station and Totally random**: both dials are mixed and dealt as
  any other. The move's dial is not a switch: half way between two moves
  is some drops one and some the other.

How major keys are put together:

- **The generator** (`riddim.scd`, `riddim.rs`) draws one number from a
  generator of its own and makes the choice of the two scales out of it,
  so at 0 no other draw moves, and a riddim made major is the riddim it
  was in everything but its scale: over 400 riddims the root, tempo,
  skeleton, swing, length, drums and the bass's rhythm are the same.
  The chords are built in thirds on the scale as before, so the tonic is
  a major chord (a major seventh in ionian, a dominant seventh in
  mixolydian) and the second chord is on the fourth, fifth, sixth or
  seventh degree. In ionian the seventh's chord is diminished: the
  second's, a minor chord, is played in its place. The dial rides at the
  end of the riddim's record of its dials (`feel`, now seventeen).
- **The sequencer** (`pentaOf` and `scaleOf` in `seq.scd`, `Mode::penta`
  and `Mode::scale` in `riddim.rs`): the melodica's hook, the horn's
  answer, the vocal chops, the pings and the creatures are on the major
  pentatonic (0, 2, 4, 7, 9); the hand drum that talks has a major
  third; the acid sequence's cell has the major third and the scale's
  seventh; Ninths and elevenths and the diatonic piano riff read the
  major scale. The flat second (`x_b2_bass`) is Phrygian's alone and
  stays off. The drone's ninth is a whole tone, as it was in minor.
- **The pages** say "A major"; a riddim is named "rockers in D major
  (mixolydian)".
- **Major is not retrofitted to anything**: it would rewrite every note
  of a preset.

Two presets (44 in all), neither raising `bass_shelf_db`, `bus_makeup`,
`bass.fader`, `glue_makeup` or `band_trim` above its parent's:

| Preset | From | What it has |
| --- | --- | --- |
| `lovers rock` | `melodic` | Major keys 85%. The chords on the electric piano (Synth 15%, Piano 20%), the organ's fader up 2 dB for the bubble, the melodica and the horn as its parent has them, Vocal chops 15%, the room 2.2 s. Soft: Crunchier 12%, Drop impact off, Density up to 0.25 (fewer drops), Tape brake 5%, no siren. No key change: it is a roots preset. Its day is `melodic`'s day, tempo for tempo and root for root. It gets its chorus in batch 2. |
| `dub disco` | `deep house` | Pin 112, Major keys 60%, Key change 40% with the move between a tone and a minor third. The Organ house bass (the octave jump) under a plucked layer at 50%, Congas 70%, Shaker 75%, Driving hats 60%, the clap as its parent has it, the dub hand on the builds at 80%, the echo's feedback 0.62 and its return up 2 dB, the stab sent to it at -10 dB, Wetness 0.3, Melodic 60%. It gets its chorus in batch 2. |

The retrofit (its own commit; each file's header says so, and `x_key` at
0 in a file gives the preset as it was). Key change at 20%, half of `dub
disco`'s 40%: the main drop alone, on two tracks in five.

| Preset | Why this one | What the dial did |
| --- | --- | --- |
| `piano house` | Its chords are a diatonic riff on the piano (Piano 90%), the voice a key is heard on most plainly, and 16 of a day's 24 hourly tracks have two chords. | 8 of 24 tracks change, a tone up. At 16:00, back from the drop at bar 80: 724 of the next sixteen bars' 1,488 notes are at another pitch, and none is added or lost. |
| `club 128` | Melodic at 85%: 23 of 24 tracks have two chords, with ninths. | 7 of 24 tracks, a tone up. At 16:00 from bar 80: 300 of 949 notes. |
| `liquid` | Melodic at 100%: every track has two chords, on the piano over a pad, and the pad beginning again in the new key is the lift. | 13 of 24 tracks, a tone or a minor third up. At 14:00 from bar 94: 328 of 1,249 notes. |

Weighed and left: `deep house` (18 of its 24 tracks are on one chord, by
Eli's own setting of Melodic, and a one-chord riddim that changes key is
another kind of music; it is the first candidate for the chorus),
`forest psy` (kept for the arpeggio; two techniques a preset is the
budget) and `melodic` (the plan named it, but it is one of the eleven
roots presets, which get no key change). One older fixture moved,
`sc_dump_23` (`liquid` at 14:00), by one line: "DUMP key bar 94 semis 2".
It was posted again from the dev SuperCollider engine, with eight bars
across that drop (`sc_perf_51`). The other fixtures of the three presets
are from tracks that draw no change and did not move.

What was measured (`tests/ground1.rs`, `tests/parity.rs`,
`tests/safety.rs`, the dev SuperCollider engine):

- **The two engines agree with the dials up**: the bars the key changes
  at are posted in a dump after the gestures ("DUMP key bar 48 semis
  2"), and three dumps match (`sc_dump_35` to `37`); three passages
  across a change match note for note (`sc_perf_44` to `46`: a house
  floor a tone up, a pad and a drone that end and begin again, a minor
  third up from D1); two dumps and two passages in major (`sc_dump_38`,
  `39`, `sc_perf_47`, `48`).
- **Across the drop at bar 48 of `tech house`** (14:00, eight bars from
  bar 44, the dial at 100% and the move a tone): the 317 notes before
  the drop are what they were, the 104 pitched notes after it are a tone
  up, and the 164 drum hits after it are what they were. No note is
  added or lost.
- **The share of drops**, over eight tracks of `tech house`, `deep
  house`, `piano house`, `liquid`, `melodic`, `club 128` and `forest
  psy`: none at rest whatever the move's dial says; at 50% one change a
  track, at the main drop, in all eight; at 100% 22 changes, away and
  home by turns. No bass note of any of those tracks is under D1.
- **Major**, 400 riddims: at 50%, 184 are major; at 100%, 138 are ionian
  and 262 mixolydian, and no chord is diminished. Thirty-two bars of
  `melodic` in A mixolydian: every note of the hook, the answer, the
  vocal chops and the pings is on 0, 2, 4, 7 or 9 semitones from the
  root; the same bars in minor have 8 minor thirds among them.
- **`lovers rock`**: 268 of its day's 308 riddims are major, and
  `melodic`'s none. **`dub disco`**, eight tracks from 14:00: 109 to 115
  BPM, five of the eight major, six come back from the main drop in
  another key (five a minor third up, one a tone) and no other drop
  does, and all eight have the octave in the bass. A dump and sixteen
  bars of each from the dev SuperCollider engine, at 15:00, where the
  riddim is F# mixolydian and `dub disco`'s main drop at bar 96 comes
  back in A (`sc_dump_40`, `41`, `sc_perf_49`, `50`).
- **The limits hold, and the sub sees no more**
  (`key_changes_and_major_keys_stay_inside_the_limits`): forty bars with
  every drop changing key by a fourth and every riddim major, the octave
  drops, the tails, Deeper, Drop impact, the layer, the pad and the
  drone at full, the low shelf and the makeup at 6 dB, against the same
  passage with the three dials at rest. Under 160 Hz the passage moves
  by 0.5 dB at the most either way and its loudest second by 0.4 at the
  most up (`deep house`, -8.7 to -8.3) and 0.7 down. The peak is -1.00
  dBFS throughout. `dub disco` driven that hard has -8.1 dB under 160 Hz
  in its loudest second with the three dials at rest and -8.2 with them
  up (the ceiling is -9, and the tests allow a second 1.5 dB over it, as
  they did before): that is its bass layer, octave drops and Drop impact
  at full, not the key or the scale.

#### Batch 2: chorus, ensemble and flanger

Built 2026-12-29. One effect in three kinds, on the chord voices' strips.
Two dials, at rest at 0, where every sample is what it was (the effect
moves no note, so no fixture could move; six posted again from the dev
SuperCollider engine are byte for byte the repo's, and the Rust engine
with the kind dial anywhere and the amount at 0 is sample for sample
itself). Nothing has been heard.

| Control | Name | What it does |
| --- | --- | --- |
| Chorus | `x_chorus` | 0 to 1, in Chords & melody. How much of a delayed, wavering copy is mixed with the stab, the skank, the organ (which carries the pad) and the melodica, all four at once. The dial goes by its root: the copy is 15 dB under the dry sound at 5%, 9 under at 20%, 5 under at 45% and level with it at 100%. |
| Chorus is | `x_chorus_kind` | 0 to 1, by thirds. **Chorus**: one delay line a side, 7 to 12 ms, swept at 0.3 Hz on the left and 0.5 on the right. **Ensemble** (from 33%): three lines a side a third of a turn apart, 6 ms moved at two rates at once (0.9 ms at 0.6 Hz, 0.08 ms at 6 Hz), the right side's a sixth of a turn from the left's: the string machine. **Flanger** (from 67%): one line a side, 1 to 5 ms and back over eight bars of the riddim, the right side a quarter turn behind, with feedback of 0.6 of the amount. |

How it is put together:

- **Where** (`sdChorus` in `desk.scd`, `Chorus` in `dsp/desk.rs`): one
  synth a strip, in place on the strip's input bus ahead of the strip,
  as the kick's rumble is, so the strip's fader, mute, high-pass, phaser
  and sends have it too. It pauses itself at 0 (a second and a half
  after its input is closed, so its lines are empty) and is started by
  the dial. In the browser engine it does not run at 0, and with the
  dial up it rests while its strip is silent.
- **Only what is above 160 Hz goes through it.** The strip is split in
  two at 160 Hz and put together again, as the tunnel does; the bottom
  half is left alone and the top half is mixed with the delayed top by
  the cosine and the sine of an angle, so that noise comes out as loud
  as it went in. What goes into the lines is high-passed once more: a
  tone at 100 Hz lost 1.5 dB to the ensemble without that, and 0.34
  with it.
- **The levels**: the ensemble's three lines are each brought down by
  the root of three and the flanger's line by what its feedback adds.
  The most a steady tone can gain, at 100%: 3 dB with the chorus, 5.7
  with the ensemble, 6.5 with the flanger.
- **The flanger's loop** is inside `CombC`, a sample at a time, with the
  decay time that makes its gain what is wanted whatever the delay; in
  the browser engine it is written out. So its shortest delay is not a
  control block long, and neither of the plan's two ways round that was
  needed. Its sweep's length comes from the sequencer when a riddim
  starts (`ctx[\chorusBar]`, `ctl::CH_BAR`); it is not tied to the bar
  line.
- **The station and Totally random**: Chorus is mixed and dealt as any
  `x_` dial that rests at 0. Chorus is jumps at the half-way point of a
  station mix and is dealt as one of its three kinds, as the bass
  layer's kind is.
- **Read in the desk**: neither the generator's cache key nor the
  script's knows of it.

On in batch 1's two presets: `lovers rock` has the chorus at 45% and
`dub disco` the ensemble at 35%.

Two presets Eli asked for while the batch was built ("does trip hop or
one of the new ones cover the chill beats to relax to vibe? let's add
hip hop and chill hip hop too"), 46 in all, both from `trip hop`, under
Downtempo and ambient, neither raising `bass_shelf_db`, `bus_makeup`,
`bass.fader`, `glue_makeup` or `band_trim` above its parent's. They are
out of dials that were there, and the chorus; the drums are still the
funk break, and batch 4's boom bap break is for them.

| Preset | From | What it has |
| --- | --- | --- |
| `hip hop` | `trip hop` | Pin 92; Break 80% on the funk break at its own pitch, swing 45%, grit 70%, squash 60%, Chop 15%; House chords 40% on the simplest riffs with Piano 50% and Ninths 50%, Vocal chops 55%, the skank and the organ out, no pad; the bass's style Changing; the MC 60%; the room 2.4 s with no cloud or tunnel and the conductor drier; the console 40%; Deeper 55%, Crunchier 70%; the sigh, the siren, the reverse and the receding down. |
| `chill hip hop` | `trip hop` | Pin 76; Break 50%, swing 50%, grit 30%, squash 25%, three semitones down; House chords 60% as a two-bar riff on the electric piano (Synth 15%, Piano 25%) with Ninths 70% under the chorus at 55%, Major keys 35%, Melodic 80%, Pad 35%, the skank out; the Sub roller's long notes; the console (the cassette preamp) 60% and the echo's wow and flutter up; the room 3 s; no MC, no siren, no Drop impact, Tape brake 10%, Density up to 0.25 (fewer drops), Tension down. |

The retrofit (its own commit; each file's header says so, and `x_chorus`
at 0 in a file gives the preset as it was). The chorus at 20%, under
half of `lovers rock`'s 45%: a copy 9 dB under the dry sound.

| Preset | Why this one | What the dial did |
| --- | --- | --- |
| `berlin chord` | Its sound is one short metallic chord (the FM chord at 78%) into a long echo: the dub techno chord, which on the records is a chorused chord. | The chord strips alone over a minute from bar 8: the sides 2.0 dB up between 200 Hz and 8 kHz, the middle 0.4 dB down. No note moves. |
| `deep house` | Its chords are a two-bar riff on the electric piano (Synth 15%) with the skank and the organ out: one voice, held long enough for a chorus to be heard on. It was left out of batch 1's retrofit as the first candidate for this one. | The same measure: the sides 0.8 dB up, the middle 0.3 down. |

Weighed and left: `atmo dnb` (the ensemble at 15% under its phaser at
85% moved the sides by 0.2 dB: a slot spent on nothing), `liquid` (it
has one technique of its two, and batches 3 and 7 both name it), `zion
orbit` (its chords are its phaser; batch 7 has it down for beatless) and
`deep night` (the station's night preset, and the nearest thing to `e1`
that is not `e1`).

A fault found by a mark and fixed beside the batch, in both engines:
**the whole mix's sweep let go on the one and took its front off**
(section 8, the table of gestures). Eli's mark of 2026-12-29, "thin":
"the bass went away, but came back off-beat so it sounded weak". It was
`dark dancehall` on the station, bars 98 to 100, a two-bar sweep; in his
clip the first sixteenth after it is 3 dB under the same sixteenth of
the bars around it.

What was measured (`tests/ground2.rs`, `tests/safety.rs`,
`tests/drops.rs`, the dev SuperCollider engine):

- **Noise comes out as loud as it went in**: white noise through each
  kind at 25, 50 and 100% is within 0.6 dB of what went in (the half a
  decibel lost at 100% is the top octave, which a delay line read
  between its samples dulls), within 0.15 dB under 110 Hz and 0.04
  under 80 Hz. The same noise on both sides comes out with its sides 6
  dB under either side at 100%: it is no longer mono.
- **A steady tone** at 400, 1000 and 2500 Hz, at 100%: with the chorus
  it swells by 3.0 dB at the most and thins to nothing as the copy
  comes into step and out; the ensemble 3.3 up and 9.7 down; the
  flanger 6.5 up and 9.8 down. At 45% the chorus is 2.7 up and 8 down.
  A tone at 100 Hz is never louder, and loses 0.7 dB at the most.
- **The flanger's sweep** comes round every eight bars to within a
  hundredth of a decibel, and half way round it is 6 dB away.
- **It is on four strips and no others**: the bass, the kick, the snare,
  the hat and the horn with the dial at full are sample for sample what
  they were. The stab, the skank and the organ of `melodic` alone, at
  100%: the level within 1.8 dB, the sides 5 to 9 dB up, under 110 Hz
  within 0.5 dB. A tone on the melodica's strip swells and thins as on
  the others.
- **The two engines agree**: a tone at -30 dB on the stab's strip
  through each kind at 50 and 100%, captured from the dev SuperCollider
  engine and rendered by the Rust one. The loudest and the quietest
  twentieth of a second over nineteen seconds:

  | Kind, amount, tone | SuperCollider | Rust |
  | --- | --- | --- |
  | Chorus 50%, 1 kHz | +2.76, -8.80 dB | +2.76, -8.78 |
  | Chorus 100%, 1 kHz | +2.99, -15.05 | +2.99, -15.04 |
  | Chorus 100%, 400 Hz | +2.87, -21.98 | +2.87, -21.87 |
  | Ensemble 50%, 1 kHz | +2.98, -5.00 | +2.98, -4.97 |
  | Ensemble 100%, 1 kHz | +3.30, -8.31 | +3.30, -8.29 |
  | Ensemble 100%, 400 Hz | +1.18, -9.71 | +1.18, -9.70 |
  | Flanger 50%, 1 kHz | +3.87, -6.74 | +3.87, -6.74 |
  | Flanger 100%, 1 kHz | +6.46, -9.20 | +6.46, -9.20 |
  | Flanger 100%, 400 Hz | +6.10, -9.84 | +6.11, -9.84 |
  | Ensemble 100%, 100 Hz | -0.34, -0.34 | -0.34, -0.34 |
  | Flanger 100%, 100 Hz | -0.09, -0.22 | -0.09, -0.22 |

- **The limits hold, and the sub sees no more**
  (`the_chorus_stays_inside_the_limits`): forty bars of `lovers rock`
  and of `dub disco` with each kind at 100%, the pad, House chords, the
  octave drops and Drop impact at full, the skank and the organ up 6 dB
  beside the stab and the melodica, the low shelf and the makeup at 6
  dB. Under 160 Hz the passage is within 0.1 dB of the same with the
  chorus at rest (-11.5 against -11.6; -11.1 against -11.2), and so is
  its loudest second. The peak is -1.00 dBFS. `scripts/check-safety.py`
  passes its 29 checks on the dev SuperCollider engine with the synths
  in the desk.
- **What it does to the presets** (the chord strips alone, a minute from
  bar 8, between 200 Hz and 8 kHz): `lovers rock`'s sides are 6.0 dB up
  and its middle 0.6 down; `chill hip hop`'s 3.6 up and 0.8 down; `dub
  disco`'s sides do not move (0.05 dB) and its middle is 0.5 down: the
  ensemble's three copies even out across the stereo, and what it does
  is in time and not in width. In the whole mix none of it shows in the
  levels (a tenth of a decibel), as with every effect here.
- **`hip hop`**, bars 8 to 24 of the riddim at 14:00, at 93 BPM: 56
  kicks, 79 snares, 127 hats and rides (40 of the snares and hats swung
  late), 51 bass notes, 32 stabs of the riff, no pad. **`chill hip
  hop`**, the same bars at 76 BPM: 56 kicks, 52 snares, 128 hats and
  rides (19 swung late), 48 bass notes, 56 stabs of the riff, 32 held
  chords of the pad. Every kick and snare is the break's. On that track
  the planner takes the stab, and the riff with it, out from the fourth
  block on: a question for Eli. A dump and sixteen bars of each from the
  dev SuperCollider engine (`sc_dump_42`, `43`, `sc_perf_52`, `53`).
  Forty bars of each from bar 20 and from bar 60 with the break whole,
  gritty, squashed, chopped and an octave down, Deeper, the octave
  drops, the tails, Drop impact, the pad, the console and the flanger
  at full, the low shelf and the makeup at 6 dB: the peak -1.00 dBFS,
  under 160 Hz -10.6 to -13.2 dB (the ceiling is -9), the loudest second
  -8.9 to -9.6, under 25 Hz 43 dB or more under full scale.
- **The sweep lets go before the one**
  (`the_sweep_lets_go_before_the_one`): `dark dancehall`, a sweep into
  the return at bar 84. Under 110 Hz the return's first sixteenth was 8
  dB under the same sixteenth a bar later (-23.1 against -15.1 dB), and
  its first 60 ms 32 dB under; it is now 0.7 dB under (-15.8). The
  sixteenth before the return is still out. The same passage captured
  from the dev SuperCollider engine with the fix: -13.9 against -13.6.

#### Batch 3: supersaw and arpeggiator

Built 2026-12-29. A voice and a part. Five dials, at rest at 0, where
every note and sample is what it was: no fixture moved in either engine,
seven posted again from the dev SuperCollider engine are byte for byte
the repo's, and the three dials that pick a kind leave the Rust engine
sample for sample itself with the arpeggio at 0. Nothing has been heard.

| Control | Name | What it does |
| --- | --- | --- |
| Supersaw | `x_super` | 0 to 1, in Chords & melody. How much of every stab the piano leaves, of every held chord of the pad and of every note of the arpeggio is played by a stack of detuned saws. The dial goes by its root, and what it takes over from by the root of the rest, so the two together are as loud as either alone: at 25% the supersaw is 6 dB down beside the other 1.2 dB down, at 50% both are 3 dB down, at 100% the other is gone. |
| Arpeggio | `x_arp` | 0 to 1. The chord's notes one at a time, on the stab's strip. The dial is its share of the blocks of eight bars (one in five at 20%, all at 100%) and its level (40% of full just above 0). |
| Arpeggio is in | `x_arp_rate` | By thirds: eighths; sixteenths; sixteenths in threes, where three notes go round against the four of the beat and the three move one note along the chord each bar. |
| Arpeggio goes | `x_arp_shape` | By quarters: up; down; up and down; an order drawn for the riddim from its seed, which stays for the riddim. |
| Arpeggio covers | `x_arp_span` | By thirds: one octave, two, three, from 196 Hz up. (With Voicing up one note of the chord may be an octave under its place; both voices are high-passed at 180 to 190 Hz.) |

How it is put together:

- **The voice** (`sdSuper` in `band.scd`, `Super` in `dsp/band.rs`) has
  no strip of its own: it plays on the stab's strip for stabs and the
  arpeggio's plucks and on the organ's for the pad, as the piano plays
  on the stab's. Seven saws a note, four notes. The seven are spread up
  to 30 cents either side of the note and across the two sides, the flat
  ones and the sharp ones on both; each of the four notes is spread a
  little less than the one before, so that four notes at one pitch (the
  arpeggio's pluck is the note twice and its octave twice) are still 28
  saws. Then a low-pass, two high-passes at 180 Hz and the character's
  crunch.
- **The saws start out of step.** SuperCollider's oscillators all start
  at the top of their wave, and 28 that start together are one saw 28
  times as loud for the first moment. Each is held back by a part of its
  own period (a delay line there; in the Rust engine the saw starts that
  many samples late).
- **A stab**: the stab's chord, moment and length; the filter at 1.4
  times the stab's cutoff, snapped open at the front to 2.8 times that
  and let fall; 2.2 times the stab's level, by measurement. With House
  chords and Rave stabs it plays those riffs.
- **The pad**: one voice where the organ has two, the chord and its
  lowest note an octave up, with the pad's own front and length. Its
  filter rests near 1600 Hz and drifts over some thirty bars (`x_drift`).
  **Through a breakdown it opens with the Filter build**: each chord's
  filter goes from where the build has the chords' filters when it
  begins to where it will have them when it ends.
- **The arpeggio** is a part of its own on the stab's strip, as the acid
  sequence is: the plan's thinning of the stab does not take it away.
  Its notes are the bar's chord as the stab would play it (the voicing,
  the ninth or eleventh, the key the last drop left) laid out over the
  octaves it covers. On the acid voice, or by `x_super` a supersaw
  pluck. The first note of a round is accented, and each beat a little.
  Its filter drifts on periods of its own, seventeen bars and eleven,
  and the Filter build opens it through a breakdown.
- **Where it sits out**: the airlock, the breath before a drop, bars of
  triplets, wherever the conductor has the chords out (an intro), and
  the blocks it does not have.
- **It and the acid sequence are never heard at once.** Where the
  arpeggio has a block the sequence sits out, but for the bars of
  triplets, which stay the sequence's.
- **Saved for the drop** (`x_saved`) can keep the arpeggio out until the
  main drop, as it can the sequence. It is the ninth voice on that list,
  so with the arpeggio up a track may save another voice than it did.
- **The station and Totally random**: Supersaw and Arpeggio are mixed
  and dealt as any `x_` dial that rests at 0. The three that pick a kind
  jump at the half-way point of a station mix and are dealt as one of
  their kinds, as the bass layer's kind is.
- **Read in the sequencer** at every step: neither the generator's cache
  key nor the script's knows of them.

Where it left the plan:

- **The dial of the arpeggio is its share of the blocks**, and its
  level. It was first three blocks in ten with the dial just up, and a
  retrofit could not have a little of it.
- **The sequence does not have "the blocks it already takes"**: it takes
  all of them. So the arpeggio has its share and the sequence the rest.
- **The supersaw goes by its root.** In a straight line a quarter of it
  under `atmo dnb`'s pad made the pad 0.7 dB quieter and no brighter:
  two different sounds at a half each are 3 dB less than either.
- **One dial for the three things the supersaw plays.** A preset cannot
  have the supersaw's pad without its stabs and plucks.
- **`hash` goes up by 0.67 from one block to the next** (the generator
  is linear), so a plain threshold on it repeats every three blocks: one
  block in three, or two, whatever the dial says. The arpeggio's blocks
  are drawn from it times 29.3 (a step of 0.62: no pattern, and the
  share is the dial's), and its own order from one generator's numbers
  in a row. The older dials that draw by block are as they were.

The presets, 48 in all, neither raising `bass_shelf_db`, `bus_makeup`,
`bass.fader`, `glue_makeup` or `band_trim` above its parent's:

| Preset | From | What it has |
| --- | --- | --- |
| `psydub` | `zion orbit` | Pin 92. The arpeggio at 60% in threes, up, over two octaves, with the stab's strip sent to the echo at -9 dB and the chamber at -8; Supersaw 70% (most of the arpeggio is the pluck) with the pad at 60%; Squelch 20%, the drone 70%, the cloud 70%; Breakdowns 50%; Key change 30%, a minor third. Its drums, bass, room and conductor are its parent's: the plan's halftime break was weighed and left, since the parent's slow one-drop is the other thing the plan allowed. Under Downtempo and ambient. |
| `melodic techno` | `techno` | Its parent's tempo and four on the floor. The arpeggio at 70% in sixteenths, up and down, over two octaves, half acid line and half pluck (Supersaw 50%), the stab's strip sent to the echo at -14 dB and the chamber at -12; the pad at 60%, with the organ's strip up to -4 dB for it (its parent has it shut; the organ's bubble comes with it); the Offbeat pump bass; Pump 4 dB; Pitched riser 50%, Filter build 85%, Riser 30%; Melodic 50%, Phrygian 25%, the metal chord 35%; Key change 40%, a tone or a minor third; the squelch out, and the clicks, the stutter, the fold and the tunnel down. Under Techno. |

The retrofit (its own commit; each file's header says so, and the dial
at 0 in the file is the preset as it was):

| Preset | Why this one | What the dial did |
| --- | --- | --- |
| `atmo dnb`: Supersaw 25% | Its sound is the pad (70%, under a phaser at 85%): the one preset whose chords are mostly held, which is where a stack of saws is heard as a pad and not as a lead. Batch 2 left it with both its slots. | Ninety-six bars: the 192 organs of the pad and the 28 stabs 1.2 dB down, with 96 supersaw pads and 28 supersaw stabs 6 dB under them. The organ's strip alone over a minute from bar 8: 1.4 dB up between 1 and 8 kHz, 0.2 down under 1 kHz, nothing under 160 Hz, the whole level where it was. |
| `forest psy`: Arpeggio 20%, sixteenths, its own order, two octaves | Batch 1 kept its budget for this. The acid voice is already its lead, and its chords are the metal chord, which gives the arpeggio something to spell. No supersaw: the notes are the acid voice's. | Ninety-six bars: 2 of 12 blocks have the arpeggio, 192 notes; the acid sequence has 688 of its 785 notes; every other voice has the 5086 notes it had. |

Weighed and left: `liquid` (it has one technique of its two and batch 8
names it for half-time drops, a move of its genre), `acid warehouse` (its
sequence at 80% is the preset, and an arpeggio would take blocks from
it), `berlin chord` (the plan wanted the arpeggio far back in the echo;
it shares the stab's strip, so the send that put it there would put the
chord there too, and that is more than one dial to take back).

What was measured (`tests/ground3.rs`, `tests/safety.rs`,
`tests/parity.rs`, the dev SuperCollider engine):

- **As loud as what it takes over from**, a note of each on its own:

  | | As it was | On the supersaw |
  | --- | --- | --- |
  | A stab | -37.1 dB, peak -15.7 | -37.2, peak -16.6 |
  | A chord of the pad (two organs) | -33.6, peak -18.1 | -33.5, peak -18.1 |
  | A note of the arpeggio (the acid voice) | -38.6, peak -16.0 | -38.7, peak -17.3 |

  Under 160 Hz the supersaw has 70 dB less than it has above. Its two
  sides differ: the side is 3 to 7 dB under either side.
- **The two engines agree**: the strip alone over the same eighteen
  seconds, captured from the dev SuperCollider engine and rendered by
  the Rust one, with Supersaw at 100%. Rust less SuperCollider, in dB:

  | Band | Stabs (`piano house`) | Plucks (`techno`) | Pad (`melodic`) |
  | --- | --- | --- | --- |
  | 160 to 400 Hz | -0.1 | -0.1 | +0.1 |
  | 400 Hz to 1 kHz | -0.1 | -0.2 | +0.1 |
  | 1 to 2.5 kHz | -0.1 | -0.2 | -0.3 |
  | 2.5 to 6 kHz | -0.4 | -0.3 | -0.2 |
  | 6 to 16 kHz | -0.2 | -0.4 | -0.1 |
  | The side | -0.2 | -0.2 | 0.0 |
  | Peak | -0.1 | -0.1 | +0.2 |

  (`scripts/dev-compare.py`. The pad again on another riddim: within 0.6
  dB in every band, the peak 1.8 dB apart. The two engines' saws are
  band-limited in different ways, so their harmonics do not line up
  sample for sample and a peak can differ where the levels do not.)

- **The share** (`piano house`, the piano off and the pad up, sixteen
  bars): 96 stabs and 8 organs of the pad; at 50% the same 96 and 8 with
  96 supersaws and 4 supersaw pads, each stab at the root of a half of
  its level; at 100% no stab and no organ of the pad.
- **The pad through a breakdown** (`piano house` from bar 82, Filter
  build as the preset has it): the filter of five chords in a row goes
  1321 to 2191 Hz, 2201 to 3072, 3065 to 3464, then 2113 and 2081 after
  the drop.
- **The arpeggio** (`techno`): eight bars are 63 notes in eighths and
  126 in sixteenths and in threes (two short for a breath before a
  drop). One octave covers 196 to 330 Hz, two to 659, three to 1319. Of
  63 steps from one note to the next over two octaves: up, 56 rise and 7
  fall; down, 7 and 56; up and down, 33 and 30; its own order, 39 and
  24, the same on every hearing. In threes every note of a bar is the
  note three before it, the accent is every third sixteenth, and the
  three notes are others in the next bar. Every note is a note of the
  bar's chord.
- **The blocks** (`techno`, ninety-six bars, Saved for the drop off): at
  100% every block of eight bars but the intro's; at 30% four of twelve,
  the second, fourth, ninth and eleventh. With the sequence at 70% as
  well, no block has both, and the sequence in the blocks it keeps has
  the notes it had alone. None in the airlock.
- **The presets**, ninety-six bars of the track at 14:00: `psydub` at 93
  BPM has the arpeggio in 8 of 12 blocks (954 notes on the acid voice
  and as many plucks), 32 supersaw pads beside 64 organs, 72 stabs and
  as many supersaw stabs, 122 kicks, 311 bass notes. `melodic techno`
  at 134 BPM, its parent's tempo: the arpeggio in 8 of 12 blocks (1020
  and 1020), 24 supersaw pads beside 48 organs, 384 kicks as its parent
  has, 381 bass notes. A dump and sixteen bars of each from the dev
  SuperCollider engine (`sc_dump_44`, `45`, `sc_perf_58`, `59`), and
  four passages of the dials on older presets (`sc_perf_54` to `57`: the
  arpeggio on both voices, the supersaw's riff and its pad through a
  breakdown under an arpeggio in threes in its own order, the arpeggio
  and the sequence sharing blocks round bars of triplets, the arpeggio
  through a key change on re-voiced ninth chords), note for note.
- **The limits hold, and the sub sees no more**
  (`the_supersaw_and_the_arpeggio_stay_inside_the_limits`): forty bars
  of each preset from bar 20 and from bar 60 with Supersaw and Arpeggio
  at 100% (sixteenths over three octaves in every block), the pad, House
  chords, the octave drops, Drop impact and Key change at full, the
  organ up 6 dB beside the stab, the low shelf and the makeup at 6 dB.
  The peak is -1.00 dBFS. Under 160 Hz the passage is 0.1 to 0.3 dB
  under the same with the two at rest (-14.0 against -13.9 and -12.8
  against -12.5 on `psydub`; -10.5 against -10.3 and -12.2 against -11.9
  on `melodic techno`), and its loudest second within 0.2 dB. From 5 to
  25 Hz it is 2 to 4 dB up on the same passage at rest (-43 to -49 dB
  against -47 to -51), still 30 dB and more under the bass: the limiter
  works harder with that much more above it. The desk and the master
  were not touched, so `scripts/check-safety.py` was not run again.

#### Batch 4: machine drums, the gated room, a second set of breaks

Built 2026-12-29. Two colours for the drums, a part, an effect on the
snare's strip, six more breaks and one dial for the generator. Six dials,
at rest at 0 (a switch at off), where every note and sample is what it
was: no fixture moved in either engine, eight posted again from the dev
SuperCollider engine are byte for byte the repo's, and the second set's
switch with no break and the gated room's dial leave every note where it
was. Nothing has been heard.

| Control | Name | What it does |
| --- | --- | --- |
| Machine drums | `x_kit` | 0 to 1, in Drums. The snare and the hats toward a drum machine's, the written ones and the break's (not the kick: batch 5 has the kick; not the shaker, which stays a shaker). The dial goes by its root, so each drum is as loud all the way along it. |
| Machine percussion | `x_machine_perc` | 0 to 1. A cowbell, a clave and three toms on the hand drums' strip, a figure of two bars, one of four, another every sixteen bars. Under 50% only the figure's main hits. |
| Gated room | `x_gate` | 0 to 1. A short dense room on the snare's strip (the clap is on it too) that is heard only while a gate is open: the sequencer opens it on a backbeat, for 120 ms with the dial just up and 133 ms at full, and it is shut in 20 ms. Its level goes by the root of the dial: 10 dB under the snare at 100%, 14 under at 40%, 17 under at 20%. (Since 2026-12-30 the whole dial is what its first tenth was, `gateReach` in `desk.scd` and `GATE_REACH` in `dsp/desk.rs`: Eli found it "way too strong" and liked it at 1%. Presets kept their numbers and have a tenth of the room's power, but `dancehall` and `dark dancehall`, which he had just set by ear at 8% and 2%, were multiplied by ten to sound as he saved them.) |
| Second set of breaks | `x_break_set` | A switch, in the break's group. With it on, Which break picks from six more: boom bap, electro, dembow, grime, footwork, footwork in threes. |
| Steppers | `x_steppers` | 0 to 1, in Form. The odds that a riddim has four kicks to the bar, whatever it had drawn and whatever Sparser made of it. Only the kick: the snare, the swing and the lag are the riddim's own. |

How it is put together:

- **The machine's snare** (`machine` on `sdSnare`, `Snare` in
  `dsp/band.rs`): two short tones an octave apart, 238 and 476 Hz, that
  start at the top of their wave (the hard front), and a burst of noise
  that is high-passed at 2.2 kHz and not band-passed. The snare's `tone`
  still says how much of it is noise, and the build's roll, the break's
  pitch and Deeper tune it as they tune the drum.
- **The machine's hat** (`machine` on `sdHat`): up to a third shorter,
  and the six squares alone, with no noise over them and none of the
  shaker noise that Synth turned down mixes in. The squares alone are 13
  dB quieter than that noise, so the hat is brought back up by what it
  lost, worked out from where Synth stands.
- **Machine percussion** (`sdMPerc`, `MPerc`) is a voice with no strip of
  its own, on the hand drums'. The cowbell is two squares at 540 and 800
  Hz through a band-pass at 2.64 kHz, with a sharp front and a tail of a
  quarter of a second. The clave is one tone at 2.5 kHz gone in 30 ms.
  The toms are a sine that falls to 200, 265 or 350 Hz in 60 ms with a
  tick of noise. They are a machine's and are not tuned to the key.
  Nothing under 180 Hz. It sits out where the congas do: the airlock,
  bars of triplets, a breakdown with Drop impact up, the pocket's breath,
  and wherever the conductor has the snare cut.
- **The gated room** (`sdGate` in `desk.scd`, `Gate` in `dsp/desk.rs`) is
  a synth in place on the snare strip's input bus ahead of the strip, as
  the chorus is on the chord strips: paused at 0, so it costs nothing
  there. The two sides summed, two all-pass diffusers, four combs a side
  that die away in 0.4 s (29.7 to 46.1 ms, the two sides' apart, so the
  room is wide where the snare is in the middle). What goes in and what
  comes out is high-passed twice at 200 Hz. The sequencer opens the gate
  as it sends the kick's duck: on the written snare's hits at 0.75 or
  louder, on the break's backbeat and on the second set's claps, not on
  ghost notes, fills or the build's roll, and not where the conductor
  has the snare cut. A hit while the gate is open keeps it open.
- **The second set** is six more tables on the same dial, so no preset
  that names Which break moves. A table may have two more voices: a clap
  (on the snare's strip, out with the snare) and three toms (the machine
  percussion's, on the hand drums' strip). A slot may be a part of one:
  the footwork in threes is
  written in twenty-four slots and stretched over the thirty-two, twelve
  to a bar of the break, and Break swing does nothing to it. Chop, Pitch,
  Grit, Squash, the builds, the conductor's throws and Switch-up reach
  all six; Switch-up's next break is the next of the same set. The crash
  on the one of every eighth cycle is still the funk break's and the
  tearout's alone.

  | Break | Kicks | Backbeat | Tops |
  | --- | --- | --- | --- |
  | Boom bap | The one, and the bass's notes (below); else the sixteenth before three and the eighth after it | The snare on two and four, ghost notes round it | Eighth hats, an open one into the turn |
  | Electro | The one, before three and after it; a pickup into every second bar | The snare on two and four | Sixteenth hats with an open one on the last eighth |
  | Dembow | Every beat | The snare on 3, 6, 11 and 14 of sixteen, as Dancehall dembow has it | Eighth hats |
  | Grime | The one, the fourth sixteenth and after three | The snare on three; claps answering late in the bar | Few |
  | Footwork | Five to a bar: 0, 3, 6, 10, 13 | Claps on two and four | Few, and three toms into the turn |
  | Footwork in threes | Five to a bar of twelve | Claps on two and four | Few, and three toms |

- **The boom bap's kick goes with the bass.** In a bar where the bass
  phrase has a note off the one and off the backbeat, the table's own
  kicks off the one stand down and the kick plays where those notes
  begin (the first only of two a sixteenth apart). Where the bass has
  only the one and the backbeat, each of its notes is on a drum already
  and the table keeps its kicks. Every hit is on the riddim's grid and
  leans with its swing, as the bass does. Eli heard the table's first
  form on `chill hip hop` while the batch was being built (the live
  engine loads the working tree) and marked it thin and repetitive:
  "bass hits and drums aren't lining up. it needs more cohesion and more
  syncopation". That form had its off kicks and hats written four tenths
  of a sixteenth late for swing, 80 ms at 76 BPM, against a bass on the
  grid.
- **Steppers** is one number from a generator of its own in
  `riddim.scd`, read after Sparser, so at 0 no riddim moves. It is in the
  day's cache key and in the riddim's record of its dials. With it at
  full, Kick by thirds leaves out the version that halves a steppers, as
  it does under Four on the floor.
- **Saved for the drop** can keep the machine percussion out until the
  main drop. It is the tenth voice on that list.
- **The station and Totally random**: Machine drums, Machine percussion,
  the gated room and Steppers are mixed and dealt as any `x_` dial that
  rests at 0 (Steppers is a note-writing dial, so the station reads it
  for each riddim as it lays out the day). The second set's switch jumps
  at the half-way point of a station mix and is dealt as a switch.
- **Where each is read**: the kit, the percussion and the room in the
  sequencer at every step; the second set's switch there and in the
  conductor, which aims its throws at the break's hits, so it is in the
  script's key; Steppers in the generator.

Where it left the plan:

- **The kit goes by its root.** In a straight line the drum was 3 dB down
  half way along the dial: the machine's and the drum's are two sounds,
  and batch 3 found the same with the supersaw.
- **The hat needed its level made up.** The plan had the hat "shorter
  and purely metallic". The squares are 13 dB under the noise they are
  mixed with at the presets' Synth, so that alone was a hat nobody would
  hear.
- **The toms are not as low as a machine's.** Nothing new may play under
  180 Hz, so they are at 200, 265 and 350 Hz, where a machine's high tom
  and congas are.
- **The footwork in threes was built.** The plan allowed leaving it out
  if a table of twenty-four slots could not be had without touching how
  the first six play. A slot was already allowed to be a part of one (a
  stutter's and a rush's are), so the table is written in twenty-fours
  and stretched: nothing about the first six changed.
- **`steppers` has the bass on the beat**, of the two the plan allowed,
  and the kick keeps its four through the track's thirds.
- **`electro` keeps Four on the floor on**, for its straight time: under
  the break its written kick is not played, and without the switch the
  riddim's swing and lag come back under a machine's break.
- **`dancehall` plays the dembow as a break** and not as the written
  drums its parent has, so that Chop, Squash and the builds reach it.
- **`hip hop` and `chill hip hop` moved to the boom bap break; `trip
  hop` did not.** A kick with the bass and a snare on two and four is
  what the first two are. `trip hop` is a sampled drummer slowed down, which is the funk
  break two semitones under its pitch.
- **In the browser engine the machine's hat has its squares' top put
  back.** That engine's squares lose 0.8 dB at 8 kHz and 3.3 at 16 to
  the way they are band-limited and SuperCollider's do not. Under the
  hat's noise it was not heard; with the kit at 100% the browser's hat
  was 1.2 dB down above 6 kHz. By as much as the hat is the machine's,
  the squares get it back.

The presets, 51 in all, none raising `bass_shelf_db`, `bus_makeup`,
`bass.fader`, `glue_makeup` or `band_trim` above its parent's:

| Preset | From | What it has |
| --- | --- | --- |
| `electro` | `techno` | Pin 126. Break 80% on the electro break at sixteenths, Chop 10%; Machine drums 90%; Machine percussion 60%; a pluck layer on the bass at 45%; the arpeggio at 20%, up and down in sixteenths over one octave; Clap 30%; the clicks down to 15%; MC mode 50%. Four on the floor stays on for the straight time. Under Techno. |
| `dancehall` | `dark dancehall` | Major keys 70%. Break 85% on the dembow at sixteenths, Chop 15%, Squash 30%; Machine drums 70%; the gated room 40%; Clap 40%; vocal chops 50%; the hook and its answer 50% (with the melodica's own dial, which lets the hook in, at 45% since the afternoon of 2026-12-29: at 0 the hook never played). Out of the dark: Deeper 30%, Phrygian 10%, Melodic 50%, the metal chord 20%, the fold 15%, the rumble 10%, the echo's shift at 0, no acid sequence, squelch, flat-second bass or drone. Its tempo, bass, desk and toasting crew are its parent's. Under Dancehall, a new heading with `dark dancehall`; `dubstep` and `deep 140` are under Dubstep and grime. |
| `steppers` | `dub plate` | Steppers 100%; the On the beat bass; the siren 70%, the melodica 80%; Kick by thirds 60%. Everything else is its parent's. Under Roots dub. Batch 0 could not make it: Four on the floor would have moved the snare to two and four and taken the swing out. |

And two of batch 2's presets moved: `hip hop` and `chill hip hop` have
the second set on and Which break at 0, the boom bap. The switch off and
Which break at 80% is the funk break they had: with those two set so, the
dev engine posted their four fixtures byte for byte as they were before
it posted the new ones (`sc_perf_52`, `53`; their dumps did not change,
since the script's throws are aimed at the kick on the one and the snare
on two and four either way).

The retrofit (its own commit; each file's header says so, and the dial
at 0 in the file is the preset as it was):

| Preset | Why this one | What the dial did |
| --- | --- | --- |
| `on-u live`: Gated room 20% | It is that desk's sound: a room that is cut off, not left to ring. A roots preset may have it, since a dub desk could. | No note moves. Its snare strip alone over a minute from bar 8: 0.9 dB up from 160 Hz to 1 kHz, 1.0 up from 1 to 8 kHz, nothing more under 160 Hz, and sides at -43.6 dB where the strip had none. 375 snares and claps in ninety-six bars. |
| `mc session`: Gated room 20% | The vocoder has the middle of that mix nearly all the time. A gated room gives the backbeat size without a tail under the voice, which is what it was first used for. | No note moves. Its snare strip alone: 0.7 dB up from 160 Hz to 1 kHz, 0.9 up from 1 to 8 kHz, nothing more under 160 Hz, sides at -44.9 dB. 212 snares in ninety-six bars. |
| `dark dancehall`: Machine drums 33% | Dancehall's drums have been a machine's since the riddims went digital, and it is the parent of `dancehall`, which has 70%. | Ninety-six bars: the same 5598 notes, 1985 snares and hats a third the machine's. Its snare strip alone: 1.3 dB up from 1 to 8 kHz, 0.1 down under 1 kHz, the whole 0.1 up. Its hat strip did not change in level (Synth is at 90% there: its hats were nearly all squares); they are a ninth shorter. |
| `club 128`: Machine percussion 30% | A club track at 128 with no hand percussion of its own but the shaker; the cowbell and the toms are that floor's percussion. It takes the second of its two slots (Key change has the first), so batch 8's lift is `piano house`'s alone. | Ninety-six bars: 166 hits (80 cowbell, 20 clave, 66 toms), the figure's main hits only; every other voice has the 4256 notes it had. Its hand drums' strip alone: 6.5 dB up from 160 Hz to 1 kHz, 1.1 up from 1 to 8 kHz, 3.8 up in all; under 160 Hz -88 dB where the strip has -43. |

Their fixtures: `dark dancehall`'s passage (`sc_perf_2`) was posted from
the dev engine with `x_kit` at 0, byte for byte as it was, and then
again; `on-u live`'s (`sc_perf_17`) did not move, the room being no
note. Weighed and left: the kit on any roots preset (the plan forbids
it), machine percussion on `tech house` (it has the congas in the same
places) and on `techno` (the plan named `club 128`; `electro` is
`techno` with it).

What was measured (`tests/ground4.rs`, `tests/safety.rs`,
`tests/parity.rs`, the dev SuperCollider engine):

- **The machine's snare peaks where the drum did**, a hit on its own at
  the level the sequencer gives a backbeat:

  | Snare's tone | As it was | The machine's | Half way |
  | --- | --- | --- | --- |
  | 0.2 (a rim) | -35.6 dB, peak -8.2 | -31.2, peak -8.9 | -33.4, peak -8.9 |
  | 0.4 | -33.1, peak -9.3 | -31.5, peak -8.6 | -32.9, peak -8.8 |
  | 0.7 | -29.5, peak -8.2 | -31.1, peak -8.2 | -30.7, peak -7.4 |
  | 0.85 (the break's) | -28.1, peak -7.8 | -30.6, peak -8.0 | -29.5, peak -6.5 |

  So a rim becomes a drum 4 dB fuller and a full snare one 2.5 dB
  leaner, at the same peak. Under 160 Hz the machine's has 5 to 11 dB
  less than the drum.
- **The machine's hat is as loud as the hat**, eight hits: with Synth at
  100% -53.3 dB as it was and -53.2 the machine's; at 70% -51.2 and
  -50.1; at 30% -44.1 and -43.9; at 0 -40.4 and -40.8. Half way along
  the dial it is within 2 dB of both. An open hat is down to a thirtieth
  of its peak after 82 ms, the machine's after 59.
- **The machine percussion peaks where the high conga does** at the same
  level (-17.3 dB): the cowbell -17.2, the clave -17.2, the toms -17.3,
  -17.3 and -17.2, each with its level set for that. Under 160 Hz each
  is at -85 dB or less.
- **The gated room**, a snare through it (measured before 2026-12-30,
  when the dial's reach was cut to a tenth: every level here is 10 dB
  lower now, and the gate is open for about 150 ms at any setting): at 100% the room is -30.4 dB
  over the snare's first quarter of a second, where the snare is -31.1.
  Over the gate's first 120 ms it is 6.7 dB under the snare at 20%, 3.7
  under at 40% and 0.2 over at 100%, and it is open for 166, 191 and 260
  ms. From 300 ms after the hit there is none of it, and none with the
  gate never opened. Under 160 Hz it has 31 dB less than it has above.
  In the whole machine, sixteen seconds of `dub plate` with the room at
  100% less the same without: -35.2 dB above 160 Hz and -61.4 under it,
  where the mix has -19.0.
- **The two engines agree**: the strip alone over the same eighteen
  seconds, captured from the dev SuperCollider engine and rendered by
  the Rust one (`scripts/dev-compare.py`). Rust less SuperCollider, in
  dB:

  | Band | Snare, kit 100% (`dub plate`) | Hat, kit 100% (`techno`) | Machine percussion (`tech house`) | Room 100% on the machine's snare (`tech house`) | The footwork's toms (`jungle dub`) |
  | --- | --- | --- | --- | --- | --- |
  | 160 to 400 Hz | -0.2 | -1.6 | +0.1 | 0.0 | +0.1 |
  | 400 Hz to 1 kHz | +0.1 | -1.6 | 0.0 | +0.2 | 0.0 |
  | 1 to 2.5 kHz | +0.3 | +0.6 | 0.0 | -0.5 | 0.0 |
  | 2.5 to 6 kHz | +0.5 | +0.2 | -0.2 | -0.1 | +0.6 |
  | 6 to 16 kHz | +0.3 | -0.3 | -0.7 | +0.1 | 0.0 |
  | The side | none | -0.1 | 0.0 | -0.2 | 0.0 |
  | Peak | +0.8 | -0.2 | +0.3 | -1.5 | +0.1 |

  The hat under 1 kHz is the crunch's residue, 14 dB under the hat
  itself: there the browser has 1.6 dB less. With the kit at 50% the hat
  is within 0.1 dB from 1 kHz up. The room was compared on the machine's
  snare because the drum's rim is a 4 ms burst of noise into resonators:
  between any two takes of `dub plate`'s snare strip the band from
  400 Hz to 1 kHz came out 1 to 4.5 dB apart, either way round (six
  takes), with or without the room.
- **The kit reaches every snare and hat and moves no note**: sixteen
  bars of `dub plate` have 191 snares and hats, `jungle dub` 416, `tech
  house` 285, `forest psy` 269, all told so at 70%, with the same notes
  at the same moments; the shaker's 256 notes are left alone.
- **The machine percussion** (`tech house`, thirty-two bars from bar 8):
  at 40% 68 hits (24 cowbell, 20 clave, 24 toms), at 100% 92 (32, 20,
  40); the figure changes at the sixteenth bar; no other voice moves;
  none in the airlock.
- **The boom bap with the bass**, ninety-six bars: of `chill hip hop`'s
  287 bass notes 144 begin on a kick and 143 on the backbeat's snare,
  none on neither; of its 240 kicks 72 are on an odd sixteenth. Of `hip
  hop`'s 326 bass notes 258 are on a kick, 48 on the snare and 20 on
  neither (the second of two a sixteenth apart); 43 of its 291 kicks are
  on an odd sixteenth. On the riddim of his 10:22 mark the bass has the
  one and the backbeat only, and the kick is the table's: the one, before
  three and after it.
- **The second set played** (`jungle dub`, eight bars at double time,
  the break whole): electro 56 kicks and 32 snares with 376 hats; dembow 64 and 72; grime 48
  kicks, 16 snares, 24 claps; footwork 80 kicks, no snare, 32 claps, 24
  toms; footwork in threes the same with 80 hits between the sixteenths.
- **Steppers**: of 200 riddims 16 are steppers with the dials at rest,
  110 with Steppers at 50%, all 200 at 100%, and at 100% each one's
  snare, hats, skank, bass, swing, lag, tempo, key and length are what
  they were.
- **The presets**, ninety-six bars of the track at 14:00: `electro` at
  126 BPM has 333 kicks (its parent 384 at 134 BPM, four to every bar),
  191 snares and as many claps, 1483 hats, every snare and hat the
  machine's, 112 cowbells, 20 claves and 98 toms. `dancehall` at 107
  BPM, its parent's tempo: 384 kicks, 432 snares, 384 claps, 816 hats,
  all the machine's. `steppers` at 107 BPM: 387 kicks, four in 95 of the
  96 bars, where `dub plate` has 121 and never four; the 210 rims and
  2460 hats its parent has.
- **Note for note with SuperCollider**: five dumps and nine passages
  from the dev engine (`sc_dump_46` to `50`, `sc_perf_60` to `68`): a day
  with Steppers at 50%; the second set under Switch-up with the throws
  aimed at its hits; the footwork chopped and swung with the kit on its
  drums; the footwork in threes chopped at full and tuned; the kit and
  the percussion on written drums with the drummer's hands; the boom bap
  at sixteenths; a steppers with the kick by thirds; and a dump and
  sixteen bars of each new preset. All matched on the first posting,
  and again after the boom bap was rewritten.
- **The limits hold, and the sub sees no more**
  (`the_machine_drums_and_the_gated_room_stay_inside_the_limits`): forty
  bars of each new preset from bar 20 and from bar 60 with Machine
  drums, Machine percussion and the gated room at 100%, the break
  chopped and squashed at full, the clap, Drop impact, the octave drops,
  the congas and Steppers at full, the hand drums' strip up 6 dB with
  the snare's, the low shelf and the makeup at 6 dB. The peak is -1.00
  dBFS. Under 160 Hz the passage has 0.2 to 1.0 dB less than the same
  with the three at rest (`electro` -11.9 against -11.4 and -13.9
  against -13.3; `dancehall` -14.2 against -13.3 and -13.8 against
  -12.8; `steppers` -10.7 against -10.5 and -11.6 against -11.4), and
  its loudest second no more. Four of the second set's breaks at double
  time and full on `jungle dub`: the peak -1.00, under 160 Hz -10.3 to
  -11.5 dB, its loudest second -8.5 at the most.
- **`scripts/check-safety.py`** passes its 29 checks on the dev engine
  with the gated room's synth in the desk (the batch touches the desk's
  signal path; the master was not touched).
- 174 Rust tests pass, and `web/test/browser.mjs`.

#### Batch 5: the 808, the square and the log drum, three bass styles

Built 2026-12-29. This is the batch that puts new energy under 160 Hz.
A new voice on the bass's strip, two more kinds of bass layer and three
more Bass buttons. Two dials, at rest at 0, where every note and sample
is what it was: no fixture moved in either engine, and seven posted
again from the dev SuperCollider engine are byte for byte the repo's.
`scripts/check-safety.py` passed its 29 checks on the dev engine before
anything was turned up and again at the end. Nothing has been heard.

| Control | Name | What it does |
| --- | --- | --- |
| 808 | `x_808` | 0 to 1, in Bass. A share of the bass's notes equal to the dial are played by a kick whose tail is the note, in place of the bass's body, the downbeats first. The kick, the written one or a break's, stands down on a step where one plays. At 100% the bass and the kick are one instrument. |
| Bass layer, the second kind | `x_bass_alt` | 0 to 1, in Bass. At 0 it is off and Bass layer is (`x_bass_kind`) decides, so no preset that names that dial moves. Up to 50% the layer is a square; above, a log drum. Bass layer (`x_bass_layer`) is still how loud. |
| Deep space | `feel_bass` 20 | A Bass button after Slides, locked like the house styles (MORE_BASS.md). One held anchor on the one, an answer after the halftime snare or on a pickup, and the end of the second bar left empty (its last note is over by the 13th sixteenth); 1.8 notes a bar. The notes off the one have 0.3 more of Presence than the anchor. |
| Wobble phrasing | `x_wobble` | 0 to 1, in Bass. Where the bass layer is a reese that moves (`x_reese_move` over 0), in this share of the two-bar phrases its filter plays a written figure in place of a shape for the note: nine gestures over two bars, each opening in three tenths of its length and closing in seven, shut around the halftime snare, with a turnaround (triplets or eighths) in the last two bars of eight. One figure of three for the riddim. The rhythm is the bar's, not the note's: a note that starts under a gesture goes on with it. At 0 every note is as it was. |
| Wobble answer | `x_wobble_fm` | 0 to 1, in Bass. In this share of the eight-bar blocks, the figure's answers (its last gestures) are spoken by a second voice in place of the reese: two sines bent by two more, driven, high-passed at 220 Hz after the drive, the same on both sides. |
| Square articulation | `x_square_art` | 0 to 1, in Bass. Where the bass layer is the square, in this share of the two-bar phrases a note under three sixteenths is a stab (3 ms on, cut to 62% of its length, 25 ms off, its filter closing in 30 ms, a sixth of the crunch) and a longer one is held and cut as hard; and a stab off the downbeat has no bass body or 808 under it. At 0 every note is as it was. |
| Grime in A and B | `x_grime_ab` | A switch, in Bass, for the Grime bass. On, a chapter of the plan has one figure in every other block of eight bars (A) and between them the same figure with one thing changed (B): its first stab two sixteenths late, an early cut to silence, or a slide up into its last note. Switch-up's phrase for the chapter is a B too, so a drop and the plan make the same contrast. It deals the day again, as the other plan dials do. Off, grime has a new figure every block, as it did. |
| Grime, Log drum, Slides | `feel_bass` 17 to 19 | Three more Bass buttons, locked like the house styles (every onset kept). **Grime**: two or three short stabs of one note, then a bar of rest or one held note, and a new figure every block of eight bars. **Log drum**: four to six short notes a bar, three in four of them off the beat, that answer each other across two bars with the octave and the fifth. **Slides**: one or two long notes a bar, each sliding into the next, up or down a fourth, a fifth or an octave. |

How it is put together:

- **The 808** (`sdEight` in `band.scd`; the `Bass` voice with `eight` set
  in `dsp/band.rs`) is a voice with no strip of its own, on the bass's:
  the bass's fader, shelf, cuts, duck and returns are its. It is the
  body's tone, note for note: the same sines, the same drive, the same
  low-pass at 260 Hz and the same level, with the body's arguments
  (Bass presence, Deeper, the tails, the slides, the octave drops and
  Drop impact all reach it). Over that it has a kick's front: the pitch
  falls to the note from two octaves over it in 20 ms, the note starts
  in 2 ms whatever its attack was, and there is a click. From there it
  is held for the note's length and falls to three quarters of the
  body's level by its end. The fall in pitch is from above: nothing is
  played under the lowest note the sub is allowed.
- **The front has two weights** (`front`, which the sequencer sets).
  Where a kick stood down for the note, it has the kick's: over the
  body's level one and a half times as much again, dying away on the
  kick's own curve in 0.26 s (longer with Deeper, as the kick is). Where
  no kick was written, it has half as much again for 80 ms: a bass note
  with a tick. So the riddim's kicks are still where its weight lands,
  and no note is given a kick's weight that had none.
- **Which notes are its** (`eightAt` in `seq.scd`): the dial is a share
  of the notes of the phrase's four bars, the downbeats first. With a
  quarter of those notes on a downbeat, half the downbeats are the 808's
  at 12%, all of them at 25%, and from there the rest by the dial. Which
  ones is one number for each sixteenth of the four bars, from the
  riddim's seed, so the same notes are the 808's each time round. The
  bass's character (the growl) and the layer play on those notes as on
  any other: only the body gives way.
- **The kick stands down** on a step where an 808 plays: the written
  kick, the ghost kick, a break's kick (both its slots at double time)
  and the boom bap's kick that goes with the bass. Where the conductor
  or a hand has the bass cut, the 808 is not heard and the kick plays as
  written. No duck is sent for a kick that stood down, so the 808 does
  not duck itself; the chords' pump and the space's duck miss that hit
  with it. Whether a kick is written on a step (`kickHere`) is read from
  the riddim's kick as that third plays it, or from the break's table;
  under the boom bap, whose kick goes with the bass, every 808 is one.
- **The square** (`kind` 3 on `sdHouseBass`): a square wave under a
  low-pass at fourteen times the note, that falls in 50 ms to under half
  its level and is held there. **The log drum** (`kind` 4): a tone with
  its octave, driven a little, that falls a fourth to its note in 40 ms
  and dies away in 0.12 to 0.45 s, with a knock (band-passed noise at
  1.1 kHz, 12 ms) and a tick on its front. Both on the house bass's
  voice and strip, an octave over the body as the other three kinds
  are, high-passed twice at 85 Hz and turned over as they are.
- **The three styles** are three more cases of the house styles' table
  in `riddim.scd`, so the planner treats them as it treats the reese
  steps and the wobble: no onset moves, and nothing changes their
  lengths. Grime's new figure every eight bars is the planner's: under
  that style every block of the plan takes a fresh phrase, from eight
  numbers of a generator of its own that is drawn only then, and never
  the figure of the block before. Every note of Slides has a glide of
  four steps into it.
- **The station and Totally random**: the 808 is mixed and dealt as any
  `x_` dial that rests at 0. The second kind is a dial that picks a
  kind: it jumps at the half-way point of a station mix. Totally random
  deals the Bass button from all twenty-one.
- **Where each is read**: both dials in the sequencer at every step, so
  neither is in the generator's key or the script's. The Bass button was
  in the generator's key already.

Where it left the plan:

- **The 808's level is the body's by construction and not by
  measurement.** It is the body's own synth with a front, so there is no
  second level to keep in step. Measured, it is 1.8 to 2.4 dB under the
  body once the front is over (the fall to three quarters).
- **The front was built three times.** First half as much again for 60
  ms on every note. By its level that was right, and the sub had 0.5 to
  2.3 dB less with it than without. But `the_sweep_lets_go_before_the_one`
  failed on `dark dancehall`, the preset Eli had marked thin: the first
  sixteenth of a bar had 3.3 dB less under 110 Hz than the kick and the
  note it replaced, and the one after a sweep 5 dB less. A kick's weight
  lasts a quarter of a second, and the 808 had a bass note's. Second,
  the kick's own envelope on every note: the one landed, and on `digital
  dub` at 100%, a one-drop with many bass notes between its kicks, the
  sub had 2 dB more under 25 Hz than at rest and one second 0.7 dB
  hotter. Third, as it is: the kick's weight where a kick stood down and
  the light front elsewhere.
- **The dial is the share of the notes, the downbeats first.** Its first
  form gave every downbeat to the 808 with the dial just up and a share
  of the rest; measured for the retrofit, `halftime` at 30% had 67 of
  its 108 bass notes on the 808, since most of its notes are downbeats.
  Now it has 19.
- **The growl stays over an 808.** The plan has the 808 play "and not
  the body"; the character is another strip and another fader.
- **The layer's octave is the layer's**: "an octave over the body" is
  where every kind of the layer already plays in the keys the generator
  draws.
- **`grime`'s rave stabs** are Rave stabs on with House chords at 35%
  and the stab's fader 4 dB down. **`amapiano` keeps Four on the floor**:
  the kick is 4 dB down with a tenth of its punch and Kick by thirds at
  80%, which is the plan's "soft and often absent" as far as the dials
  reach. **`footwork` is pinned at 80**, its parent at 86.
- **Found on the way, and not looked into**: `digital dub` with the 808
  and the second kind at rest, its layer at full as an organ, the
  layer's fader up 6 dB, Bass presence, Deeper, the octave drops and
  Drop impact at full, the low shelf and the makeup at 6 dB had one
  second with -7.4 dB under 160 Hz, 0.1 over what the tests allow (the
  ceiling and a decibel and a half). No dial of this batch was up. With
  the layer's fader where the preset has it the same passage is at -8.6
  and -7.6.

The presets, 55 in all, none raising `bass_shelf_db`, `bus_makeup`,
`bass.fader`, `glue_makeup` or `band_trim` above its parent's:

| Preset | From | What it has |
| --- | --- | --- |
| `grime` | `pressure` | Pin 140. Break 80% on the grime break at sixteenths (the second set), Chop 10%, Squash 30%; Machine drums 70%; the Grime bass under the square at 85%; Switch-up 80%; Rave stabs with House chords at 35% and the stab 4 dB down; the fold at 30%; the conductor's wetness down from 0.05 to -0.1. Under Dubstep and grime. |
| `amapiano` | `deep house` | Pin 112. The Log drum bass under the log drum at 90%; the kick 4 dB down, Kick punch 10%, Kick by thirds 80%; Shaker 100%, Congas 50%, the pad 50%, Clap 50%, Intro 100%. Its electric piano, ninths, room and pump are its parent's. Under House and garage. |
| `footwork` | `jungle dub` | Pin 80, double time. Break 80% on the footwork break, in threes on about a third of the tracks (Which break 87%), Chop 70%; Machine drums 60%; the Slides bass with the 808 at 70%; vocal chops 70%; the melodica down to 20% and the hand drums to 30%. Under Jungle and drum & bass. |
| `digital dub` | `dub plate` | Machine drums 80%; a bass layer at 70%, the square; the gated room 20%; the organ 2 dB up; no breakdowns. Its tempo, skeleton, bass and desk are its parent's. Under Roots dub. |

And `electro` (batch 4) has the square for its layer (`x_bass_alt`
0.25; at 0 it is the pluck it had): with that dial at 0 the dev engine
posted its passage byte for byte as it was, and then again
(`sc_perf_66`; its dump did not move).

The retrofit (its own commit; each file's header says so, and the dial
at 0 in the file is the preset as it was):

| Preset | Why this one | What the dial did |
| --- | --- | --- |
| `halftime`: 808 at 30% | The plan named it: a slow heavy riddim whose bass is mostly one long note on the one, under a break with a kick on the one. That note and that kick as one drum is the halftime sound. Its first technique. | Ninety-six bars: 19 of its 108 bass notes are the 808's, all downbeats, and 12 of its 320 kicks stand down; every other voice as it was. A minute from bar 8, under 160 Hz: the bass's strip alone -22.5 dB where it had -22.7, the kick's -24.4 where it had -24.0, the two together -20.3 where they had -20.2. The bass strip's peak is 6.1 dB up: it carries those kicks now. |
| `dark dancehall`: 808 at 25% | The plan named it, and a dembow whose one is a long 808 is what dancehall's kick became. Its second technique (Machine drums has the first): it is full. Its low shelf is not above the others' (2.1 dB), and its figure under 160 Hz was checked against what it was, as the plan asks. | Ninety-six bars: 168 of its 528 bass notes are the 808's (every downbeat and 72 more), and 96 of its 388 kicks stand down. Under 160 Hz: the bass's strip -20.5 where it had -20.9, the kick's -18.7 where it had -17.3, the two together -16.8 where they had -16.1. The bass strip's peak is 4.8 dB up. |

Their fixtures: `halftime`'s passage and dump (`sc_perf_23`,
`sc_dump_18`) and `dark dancehall`'s passage (`sc_perf_2`) were posted
from the dev engine with `x_808` at 0, byte for byte as they were, and
then the two passages again (the dump did not move). Nothing else was
weighed: the plan allows these two and no more.

What was measured (`tests/ground5.rs`, `tests/safety.rs`,
`tests/parity.rs`, the dev SuperCollider engine):

- **The 808 beside the body**, one note alone, at D1, G1, C2 and D2,
  0.15 to 1.2 s long, across Bass presence and Deeper. With the kick's
  front: once the front is over it is 1.8 to 2.4 dB under the body; its
  first sixteenth under 110 Hz is 2.6 to 4.3 dB over the body's and 2.2
  to 5.6 under what the body and the kick it stands in for have when
  they land together; it peaks 2.2 to 3.0 dB under the two together;
  the whole note has 1.3 to 6.4 dB less under 160 Hz than the two
  together (against the body alone, from 1.5 less on a long note to 0.7
  more on the shortest), and no more under 25 Hz. With the light front:
  1.6 to 2.1 dB less under 160 Hz than the body alone, its first
  sixteenth 0.1 to 1.5 under the body's, and no more under 25 Hz.
- **The one, in the mix** (`the_sweep_lets_go_before_the_one`, `dark
  dancehall`, under 110 Hz): a bar's first sixteenth is at -16.9 dB with
  the 808 on it where the kick and the note had -16.2, and the one after
  a sweep at -18.4 where it had -17.1. With the front's first form they
  were -19.5 and -22.3.
- **The square and the log drum beside the other kinds**, a note alone
  at 73 to 147 Hz, 0.12 to 0.9 s: each peaks inside the range the
  organ, the pluck and the reese span, give or take a decibel and a
  half (the square with the organ and the reese at the bottom of it),
  and under 160 Hz the square has 1.5 to 4 dB less than the organ and the
  log drum 7 to 13 less.
- **The two engines agree**: the strip alone over the same eighteen
  seconds (`scripts/dev-compare.py`). Rust less SuperCollider, in dB:

  | Band | The 808, 100% (`pressure`, the bass's strip) | The square (`deep house`, the layer's strip) | The log drum (`amapiano`) |
  | --- | --- | --- | --- |
  | 20 to 160 Hz | 0.0 | +0.1 | 0.0 |
  | 160 to 400 Hz | 0.0 | 0.0 | 0.0 |
  | 400 Hz to 1 kHz | -0.1 | 0.0 | 0.0 |
  | 1 to 2.5 kHz | +0.1 | -0.1 | +0.1 |
  | 2.5 to 6 kHz | -0.1 | -0.2 | -0.3 |
  | 6 to 16 kHz | -0.1 | -0.1 | -0.1 |
  | The whole | 0.0 | 0.0 | 0.0 |
  | Peak | 0.0 | -0.4 | 0.0 |

  (The 808 above 1 kHz is its click, 60 dB under the note. `dark
  dancehall`'s bass strip with the 808 at 100% and Deeper at 80%, where
  both fronts play, is within 0.1 dB under 1 kHz and 0.5 over it.)
- **The 808's share and the kick**, ninety-six bars with the conductor
  off, at 10%, 33%, 70% and 100%: `pressure` (264 bass notes, 96 on a
  downbeat) 2, 88, 222 and 264 on the 808, and of its 164 kicks 164,
  136, 132 and 132 left; `dub plate` under Steppers (249 notes, 39
  downbeats) 22, 96, 178 and 249, its 409 kicks down to 387, 330, 283
  and 255; `chill hip hop` on the boom bap (288, 96) 48, 96, 216 and
  288, its 240 kicks down to 192, 144, 120 and 96; `tech house`, whose
  bass plays between the kicks (576, none on a downbeat), 48, 168, 396
  and 576, and all 388 kicks stay. No kick lands within a thirty-second
  of an 808, the body and the 808 together are the notes the body had,
  and no other voice moves.
- **The three styles**, forty riddims of each: under Grime all 2084
  blocks of the plan have another figure than the block before, and the
  second bar is a rest in 1105 and a held note in 1019; the log drum
  has 4.9 notes a bar, 75% of them off the beat and 46% a fifth or more
  over the bar's lowest; Slides has 1.7 notes a bar, every one sliding
  in.
- **The presets**, ninety-six bars of the track at 14:00: `grime` at 140
  BPM has 136 bass notes (its parent 279 at 109 BPM), each under a
  square, 328 kicks, 232 snares and 128 claps, 240 hats, every snare
  and hat 70% the machine's. `amapiano` at 112 BPM: 453 bass notes,
  each under a log drum, 387 kicks, 300 claps, 2787 hats and shakers.
  `footwork` at 80 BPM: 170 bass notes, 112 of them the 808's, 881
  kicks at double time, 379 claps; of 200 riddims it plays 73 in
  threes. `digital dub` at 107 BPM, its parent's tempo: the 237 bass
  notes and 121 kicks its parent has, 250 notes of the square, 1158
  snares and hats the machine's.
- **Note for note with SuperCollider**: seven dumps and nine passages
  from the dev engine (`sc_dump_51` to `57`, `sc_perf_69` to `77`): a
  day of each of the three styles (grime with its new figure in every
  block, the log drum under the subject, slides with the second phrase
  of Switch-up); the 808 at 70% on the slides with the octave drops and
  the tails; the 808 on every note under the footwork break at double
  time and on a drop; the log drum bass and its layer; the grime bass
  under the square with a third of the 808 on a steppers' kick by
  thirds; the 808 under the boom bap; and a dump and sixteen bars of
  each new preset. All matched on the first posting, again after the
  dial became the share of the notes, and again with the front's two
  weights (`front` is an argument of the note).
- **The limits hold, and the sub sees less**
  (`the_808_and_the_bass_layers_stay_inside_the_limits`): forty bars
  from bar 20 and from bar 60 of `grime`, `amapiano`, `footwork`,
  `digital dub`, `electro`, `halftime` and `dark dancehall`, with the
  808 on every note, the layer at full as a square and as a log drum,
  the octave drops, the tails, Deeper, Bass presence and Drop impact at
  full, the low shelf and the makeup at 6 dB. The peak is -1.00 dBFS.
  Against the same passage with the 808 and the second kind at rest:

  | Preset | Under 160 Hz, with | At rest | Loudest second, with | At rest | Under 25 Hz, with | At rest |
  | --- | --- | --- | --- | --- | --- | --- |
  | `grime` | -14.0 to -14.7 | -13.3, -13.6 | -10.6, -10.7 | -10.2 | -54.3 to -56.8 | -53.6, -55.2 |
  | `amapiano` | -12.0 to -13.5 | -11.3, -12.7 | -9.2 to -9.6 | -8.4, -8.7 | -50.6 to -52.4 | -47.9, -50.5 |
  | `footwork` | -9.9 to -11.1 | -9.5, -10.8 | -8.4 to -8.9 | -8.3, -8.5 | -43.0 to -46.0 | -42.7, -44.8 |
  | `digital dub` | -13.4 to -13.9 | -11.7, -11.8 | -8.4 to -10.0 | -7.6, -8.6 | -49.4 to -51.5 | -48.3, -50.7 |
  | `electro` | -11.9 to -14.3 | -11.3, -13.5 | -9.1 to -9.7 | -9.0, -9.6 | -55.4 to -57.4 | -52.3, -55.2 |
  | `halftime` | -13.7 to -16.1 | -13.1, -15.4 | -9.1 to -10.2 | -8.8, -9.1 | -50.9 to -53.4 | -50.1, -51.7 |
  | `dark dancehall` | -11.5 to -12.0 | -10.1, -10.2 | -8.8 to -9.4 | -8.5, -8.7 | -47.6 to -49.3 | -46.1, -46.2 |

  In every one of the twenty-eight passages the sub has less with the
  808 and the new layers than without: 0.2 to 2.1 dB less under 160 Hz
  and 0.3 to 3.3 dB less under 25 Hz. Its loudest second has less in
  twenty-seven of them and 0.2 dB more in one (`electro` from bar 60
  with the log drum). And `pressure` on each of the three styles with
  the 808 on every note: -14.4 to -15.5 dB under 160 Hz where it has
  -13.5 as it is, its loudest second -10.4 to -11.0 against -9.2.
  (The test runs its passages a preset to a thread, and takes a minute
  alone.)
- **`scripts/check-safety.py`** passes its 29 checks on the dev engine,
  run before the dials were turned up and after the batch was built,
  with the 808 as it is.
  (The batch touches neither the desk's signal path nor the master.)
- 183 Rust tests pass, and `web/test/browser.mjs` (which timed out
  once waiting for a drop after "Build & drop now", and passed when run
  again: a wait of eight seconds on whatever riddim the hour deals).

#### Batch 6: the desk decides

Built 2026-12-29, from a conversation with Eli that same day (the plan's
section 4.6 has his words). Some of what the band does at a drop becomes
the consequence of a desk move that is heard first. His three rules hold:
everything here is read from the conductor's script and the bar and
never from the sound, so the key and the bass at a bar are the same
asked for cold; the clock is not touched; and no build, breath or drop
moves (`the_desk_decides_and_the_drops_stay_where_they_were` counts every
step of five dance presets with the three dials at their most). Three
dials, each at rest at 0, where every note is what it was. Nothing has
been heard.

| Control | Name | What it does |
| --- | --- | --- |
| The brake decides the key | `x_brake_key` | 0 to 1, in Story. The share of the script's tape brakes (`x_brake`) after which the band comes back in the key the brake sank to: down a tone, a minor third or a fourth, by that brake's own bend (1 to 2, by thirds). From a key that is up (a Key change's) a brake takes the band home; from one that is down, home half the time. Does nothing without Tape brake. |
| Held chord leads the key | `x_hold_key` | 0 to 1, in Story. The share of Key change's changes at a dub drop that the cloud leads: it stops listening for the bar before the drop, what it holds is slid to the new key over the second half of that bar, the band comes back under it, and a bar later it is let go and emptied. It changes how a key change comes, not how many there are. Does nothing without Key change, and is not heard without the Cloud. Never at a breakdown's drop. |
| Bass on the echo's rhythm | `x_echo_bass` | 0 to 1, in Story. The share of the dub drops of four bars or more (not a breakdown's, not the intro's) the bass comes back from with the notes of its phrase's first bar, in order, every three sixteenths from the one, for eight bars. Only where the script threw something into the echo in the two bars before. Such a drop has no second phrase from Switch-up. |

How it is put together:

- **One walk through the drops** (`keyWalk` in `conductor.scd`,
  `key_walk` in `conductor.rs`) answers the key at a bar and the last
  change before it: the step, the key before and after, and who led it.
  `keyOf` is its key. With `x_brake_key` at 0 it is batch 1's rule, line
  for line.
- **The brake's key works from the script's brakes**, not from the
  builds' targets: a dub preset with no build dial up has no targets, and
  it is those presets the dial is for. The sub: the move is down where
  the new root is at or over D1; otherwise the same an octave up, at or
  under B1; otherwise the next smaller move and then the next larger.
  From D1 and Eb1 no tone down fits either way, and the brake takes a
  minor third or a fourth an octave up
  (`the_brakes_key_fits_the_sub_for_every_root`).
- **The held chord is the cloud's.** The plan's first thought, Cloud
  pitch, moves grains by octaves and a fifth and cannot hold a chord a
  tone away. The cloud has a new input, `cloud.shift`, in semitones (the
  conductor's, not saved, 0 at rest and then every grain's speed is what
  it was). When it goes back to 0 the cloud's two seconds are emptied:
  what they held is in the old key at its own pitch.
- **The echo's bass is the sequencer's**: `storyAt` says which bars and
  the bar the drop fell on. Up to six notes fit a bar; with more it is a
  figure of two bars and up to eleven. No note is longer than the three
  sixteenths. The boom bap's kick, which goes with the bass, reads the
  re-timed phrase.
- None of the three is in the script's key: the script does not depend
  on them. The station mixes and Totally random deals them as any `x_`
  dial.

What was measured (`tests/ground6.rs`):

- The brake's key at 100% on `black ark`: five of six tracks change key,
  every key a tone, a minor third or a fourth down, no bass note under
  the lowest.
- The held chord at 100% on `zion orbit` with Key change at 100%: all 18
  changes in six tracks are led by the cloud, and the keys are the same
  bar for bar with the dial at 0.
- The echo's bass at 100% on `dub plate`: 56 bars in five of six tracks,
  every bass note in them on a multiple of three sixteenths.
- **The echo sinks further than the band moves.** By the brake's own law
  the echo's time is stretched by the square of the way through its bar,
  so at the end of it the tape is running at 63% of its speed for the
  smallest bend and 25% for the largest: eight semitones to two octaves
  down, before the echo's own smoothing. The band's move is a tone to a
  fourth. This is worked out from the law and not measured on the dev
  engine, and whether the ear joins the two is the first question for
  his ear.
- Two engines: a dump of `space echo` with the brake's key at 100% (six
  changes of key) and passages of the brake's key, the held chord and the
  echo's bass match note for note.

The retrofit, on dub presets only: `black ark` and `space echo` have the
brake's key at 40% (`tunnel dread` has no tape brake, so the dial would
do nothing there); `zion orbit` has Key change at 25% with every change
led by the held chord; `psydub`, a preset of this plan, has half its
changes led; `dub plate` and `on-u live` have the echo's bass at 40%.
The plan's roots rule (no key change on the roots presets) was written
for a change drawn from nowhere: a key the brake took down is allowed
there at a low dial, for his ear to judge.

#### Batch 7: ring modulator and beatless

Built 2026-12-29. Three dials, each at rest at 0. The ring modulator is a
change to the desk's signal path: `scripts/check-safety.py` passed its 29
checks on the dev engine with it in. Nothing has been heard.

| Control | Name | What it does |
| --- | --- | --- |
| Ring modulator | `x_ring` | 0 to 1, in Space. The echo's return above 200 Hz multiplied by a sine and mixed with itself, after the echo and its tunnel and before the return's strip: the repeats turn to metal and the dry band is as it was. The mix goes by the root of the dial to a quarter turn: all ring at 100%. The synth pauses itself at 0. |
| Ring modulator is | `x_ring_tune` | 0 to 1, in Space, a kind dial. Under a half a fixed pitch, 180 Hz to 900. From a half, tuned: three octaves over the root of the key now playing (the tunnel's root, which follows a key change). |
| Beatless | `x_beatless` | 0 to 1, in Drums. The share of the lines of sixteen bars with no drums: the kick, the snare, the hats, the break, the hand drums, the machine percussion and the clicks and taps sit out. The bass, the chords, the visitors, the effects and the conductor go on, a build is on the chords, and a throw of a drum that is out is not thrown. No drums at all at 100%. |

- **The ring modulator's output is high-passed at 160 Hz by four
  filters in a row.** A ring modulator makes difference tones: two tones
  30 Hz apart come out at 30 Hz. With tones 30 Hz apart, and a tone 10 Hz
  from the sine, at 100%, what comes out under 120 Hz is 80 dB or more
  under what comes out above 160
  (`the_ring_modulator_adds_nothing_to_the_sub`). At rest its bus is as
  it was, bit for bit.
- **The two engines**: a tone of 1 kHz on the echo's return, the dry
  tone and its two side tones at 100% fixed, 20% fixed and 100% tuned,
  are within 0.2 dB of each other in SuperCollider and the browser
  engine. At 20% each side tone is 7.5 dB under the dry tone.
- `x_ring_tune` jumps at the half-way point of a station mix and is
  dealt as a switch, as Chorus is.
- **Beatless** is one number a line from a generator of its own
  (`beatlessAt` in `seq.scd`). In 64 bars at 50% three of four lines were
  out on the three presets counted, and at 100% no drum plays on any.
  The clicks and taps (`x_micro`) are on the hand drums' strip and go
  out with them: the plan did not name them.

One preset, 59 in all: **`ambient dub`**, from `ghost room`, under
Downtempo and ambient. Beatless 85%, the drone and the pad at 60% (a
fifth of the pad supersaw, through the ensemble at 35%, the organ's
strip sent to the chamber at -12 dB), the cloud at 70%, the ring
modulator at 20% and tuned, Sparser 75%, Slower 70%, the Drone bass,
Shorter songs 20%. Its room tone's hiss is at rest (its parent's is one
of the eleven Eli asked for). It raises none of the five dials of the
sub over its parent's. In 64 bars it plays 112 drum notes, 87 bass notes
and 206 held chords.

The retrofit: the ring modulator on `black ark` (15%, fixed), `space
echo` (20%, fixed) and `tunnel dread` (15%, tuned); Beatless at 20% on
`zion orbit`. `on-u live` already has its two techniques.

#### Batch 8: time

Built 2026-12-29. Three dials, each at rest at 0. With the last two at
rest the map from a step to its time is the old arithmetic exactly
(`timeOf` and `stepAt` in `seq.scd`; `time_of` and `step_at` in
`seq.rs`): `tests/timing.rs` and every older passage still pass, and
four fixtures posted again from the dev engine before any dial was
raised were byte for byte the repo's. Nothing has been heard.

| Control | Name | What it does |
| --- | --- | --- |
| Half-time drops | `x_half_drop` | 0 to 1, in Story. After a share of the drops, drawn as Switch-up's are (the main drop first), the drums change pace for the peak (sixteen bars after a floor is cut, eight after a dub drop) and the grid stays. A break at double time plays at sixteenths; a break that is not, at double time; of the written drums the kick keeps every other hit and the backbeat every other one. |
| Slowing into the wash | `x_rit` | 0 to 1, in Form. The last two bars before the wash has every voice out slow down, to 70% of the tempo at 100%, by the square of the way. The time that adds is taken out of the airlock, whose steps are that much shorter: the riddim ends when it did and the timetable does not move. Never more than half the airlock, and none with no airlock. |
| Tempo lift | `x_lift` | 0 to 1, in Form. The track is a little slower before the main drop and a little faster after it: 3% at 100% on the shorter side and by so much less on the longer that the band ends when it did. Needs the conductor on, which names the main drop. |

- **The map** (`warpFor`) is a short list of points, (step, seconds),
  with straight lines between: the main drop, the 32 steps of the
  slowing, the end of the band and the end of the riddim. `stepDur`
  inside `playStep` is the length of the step being played, so every
  note's length and every swing follows.
- **The echo follows the lift and not the slowing.** Its three
  sixteenths are the part of the track's under the lift (the conductor
  sets them). Through the wash the echo's time is the conductor's, and
  it stays.
- **A fault found by the preset-swap test and fixed in both engines**:
  a preset loaded with the lift up changed the map between one step of a
  tick and the next. The first was sent by the old map and the rest by
  the new, all at once and late, and a move of the conductor's landed
  after the one that should have followed it (the kick's high-pass was
  left at 260 Hz). The map is now refreshed at the top of every tick.
- **What moves the map moves the music.** The main drop is the
  script's, so a dial that deals the script again while the lift is up
  can move the main drop and with it the bar the clock is in, by a beat
  or two. The dial's line on the page says so.
- **Not followed by the lift**: the conductor's hour of the day and
  `/sd/dev/goto` count bars at the riddim's own tempo (at most 3% out).
  The conductor's throws are aimed at the drums as written, and do not
  know a half-time peak.
- None of the three is in the script's key. The station mixes and
  Totally random deals them as any `x_` dial.

What was measured (`tests/ground6.rs`):

- `piano house` at 124 BPM with the lift at 100%: 120.98 BPM for the 96
  bars before the main drop and 127.84 after, and the band and the
  riddim end to the microsecond where they did.
- `dub plate` with the slowing at 100%: 0.58 s longer into the wash (its
  airlock is 6.7 s), the slowest sixteenth at 70% of the tempo.
- Half-time at 100%: on `jungle dub` 89 bars in six tracks, the kicks
  and snares there half of what they were; on `tech house` 176 bars, 57%
  (the ghost notes stay). Outside those bars no drum moves.
- Two engines: passages across `piano house`'s main drop with the lift
  and the slowing at 100%, and of `dub plate`'s last bars slowing, match
  in what every note is and in when it is.

The retrofit: half-time drops at 40% on `jungle dub`, `ragga jungle`,
`techstep` and `liquid` (the main drop's odds are 80% and a lesser
drop's none); the lift at 50% on `piano house` (`club 128` is full);
slowing at 50% on `dub plate` (`black ark` and `space echo` are full).

#### The wrap-up: the skank goes with the kick

Built 2026-12-29, from Eli's mark of 12:43 ("a weird little click right
in front of the main kick, on some beats"; the plan's section 4.9 has
the diagnosis). On a step where a kick plays, the skank's chop is sent
at the kick's moment: the drums' time, without the pocket. Everywhere
else it is where it was. No dial: it is a fault. The kick is the one the
bar really has: the version's, a break's on that slot, the boom bap's
with the bass; not where an 808 stood it down or the kick is cut.

- `dub plate` as a steppers, 16 bars: 30 chops share a step with a
  kick, each within a millisecond of it. They were 13.5 to 14.3 ms ahead.
- **It moved more than the plan counted.** The plan named the steppers
  passages. Four on the floor is a kick on every beat too, and there the
  club pocket had the skank 2 ms ahead of it: those chops are with the
  kick now as well. Thirty-three older passages were posted again from
  the dev engine (these and the retrofits'), and the browser engine
  matches every one.

#### Hiss and crackle, back in small amounts

2026-12-29, Eli's ask while batch 5 was built: "i know we turned off
hiss and crackle completely, but i think we could bring them back in
from the desk, in small amounts, especially for certain of the
presets". No engine code: the room tone's two dials on the Desk tab
(`room_hiss`, `room_crackle`) are set in eleven presets. Every other
preset has what it had (hiss -70, crackle off). The room tone is on
while the show plays. Not heard.

Both were heard as faults at their first levels, a hiss of -46 dB and
a crackle of -14. Each preset has them 10 dB or more under that:

| Presets | Hiss | Crackle | Why these |
| --- | --- | --- | --- |
| `black ark`, `space echo` | -56 | off | A four-track and a tape echo: tape is what hisses. |
| `ghost room`, `on-u live` | -58 | off | A room with the band gone, and a live desk. |
| `dub plate`, `steppers` | -60 | -28 | A dub plate is an acetate, and it wears. |
| `trip hop` | -58 | -26 | A break lifted from a record. |
| `chill hip hop` | -58 | -24 | The most of any: the genre is the crackle. `LISTENING.md` had asked him whether it was missing. |
| `hip hop` | -70 | -28 | A sampled record under the beat. |
| `lovers rock`, `jungle dub` | -70 | -30 | A seven-inch, and a dub plate at 160. |

What was measured (`the_hiss_and_the_crackle_are_back_in_small_amounts`,
the room tone alone through the whole machine): the hiss at -56 is at
about -62 dB above 10 kHz, at -58 at -64 to -65 and at -60 at -66,
where it was -76 at rest and -51.7 when it was a fault; the presets'
own music has -53 to -56 dB up there, so the hiss is 7 to 11 dB under
the hats and is heard in the gaps. The crackle's ticks peak at -32.8 dB at -24, -34.3
at -26, -36 at -28 and -37.1 at -30, where they peaked at -23.5 as a
fault and the hum alone peaks at -38.5. Nothing changes under 160 Hz
(-46.7 dB, the hum), and the whole tone is more than 20 dB under the
music. The dials at -70 and -80 in a file are the preset as it was.

### The drum bus, and the melodica mellowed

Built 2026-12-29 in both engines, each behind dials that rest at 0. Eli,
listening to hip hop: "isn't it a thing that the drums sound a lot more
compressed than what we currently have?" It is. Until now each drum had
its own soft clip and the whole mix one gentle compressor (the glue), and
Break squash only lifts the quiet hits' levels in the score: there was no
compressor on the drums, so every hit died away to nothing before the
next. Not heard.

The kick's, the snare's (which has the clap), the hat's and the hand
drums' (which has the machine percussion) strips go to a bus of their own
on the way to the desk (`sdDrumBus` in `engine/desk.scd`, `DrumBus` in
`dsp/desk.rs`). The strips are as they were, and their sends are taken
before the bus as before: the echo and the chamber get the drums dry.

| Control | Name | What it does |
| --- | --- | --- |
| Drum squash | `x_drum_squash` | 0 to 1, in Drums & groove. A compressor over the four strips together, both sides moved by the louder. The threshold is 30 dB under the drums' loudest hits (0.5 on the desk, which the snare's peaks are near on every preset), the ratio goes from 1 to 4 with the dial, it lets go in 100 ms, and everything after it is turned up by 14 dB times the dial. Then a soft clip 3.5 dB over the loudest hits (all of it from 20% of the dial), so that the fronts the compressor lets through are clipped and nothing leaves the bus louder than that. The hits stay about where they were and what is between them comes up. |
| Drum drive | `x_drum_drive` | 0 to 1. Ahead of the compressor, the drums pushed up to 15.6 dB into a soft clip whose knee is at the loudest hits, and brought back down by six tenths of that: a sampler turned up too far. At full a hit at the reference is flat on top and 9 dB down, and the quiet is 6 dB up. All of it from 20% of the dial; under that it is mixed in. Works with Squash at 0. |
| Drum snap | `x_drum_snap` | 0 to 1, resting at 30%. How long the compressor takes to close: 2 ms at 0, when the front of each hit is flattened with the rest, to 30 ms at full, when the whole crack gets through (and meets the clip). Does nothing with Squash at 0. |

With Squash and Drive both at 0 the bus adds nothing: in the browser
engine none of it runs and a render is the same sample for sample
(`tests/drumbus.rs`); in SuperCollider the drums cross the bus as they
are.

What was measured (`tests/drumbus.rs`, renders of each engine's drums
alone, and the dev SuperCollider engine):

- **A hit at the reference with one 26 dB under it between**: at 25% the
  loud hit's body is 0.9 dB down and the quiet one 3.5 up; at 50%, 1.7
  down and 7.0 up; at 100%, 3.2 down and 14.0 up.
- **`hip hop`'s drums alone, forty seconds**: the loud tenth of the 10 ms
  windows that have sound in them is at -16.1 dB at rest, -16.6 at 50%
  and -16.8 at 100%; the quiet quarter at -40.5, -37.6 and -35.5. So the
  two are 24.4 dB apart at rest, 21.1 at 50% and 18.7 at 100%. On
  `jungle dub` 27.1 dB at rest and 14.4 at 100%; on `tech house` 26.7 and
  14.3; on `grime` with Drive at 100% too, 31.6 and 18.2.
- **Snap**: at 100% of Squash the front of a hit is 5 dB louder with Snap
  at 100% than at 0. The loudest sample of `hip hop`'s drums is 3.6 dB up
  at 100% with Snap at 30% and 4.7 with Snap at 100%; the bus's clip is
  what holds it there.
- **The sub gets less, not more.** The compressor is hardest on the
  kick, which is the loudest thing on the bus. With Squash and Drive at
  100%, Snap at 100% and the four drums' faders at the top, sixty seconds
  from bar 20: under 160 Hz 1.4 dB less on `hip hop` than with the bus
  at rest, 3.3 less on `jungle dub`, 2.6 on `tech house`, 3.1 on `grime`.
  The master's ceilings and limiter are after it as they were.
- **The two engines**: `hip hop`'s drums alone at the same moment, each
  engine, at rest, Squash 100%, Drive 100%, and 50% with 40%: the level,
  the peak, the quarter and the tenth above, and the bands under 160 Hz,
  to 1 kHz and to 8 kHz agree within 1.1 dB in all four (above 8 kHz
  within 2, where the hats' noise differs from run to run).

Who has it. The amounts are a guess at the style, for his ear:

| Presets | Squash | Drive | Snap |
| --- | --- | --- | --- |
| `hip hop` | 60% | 40% | 40% |
| `trip hop` | 50% | 35% | 35% |
| `chill hip hop` | 45% | 20% | 40% |
| `ragga jungle` | 50% | 35% | 30% |
| `techstep` | 50% | 40% | 25% |
| `jungle dub` | 45% | 25% | 30% |
| `footwork` | 45% | 30% | 30% |
| `grime`, `grime hook` | 45% | 35% | 30% |
| `halftime` | 40% | 20% | 30% |
| `dubstep`, `dubstep wobble` | 40% | 25% | 35% |
| `atmo dnb`, `liquid` | 35% | 10% | 35%, 40% |
| `dancehall`, `dark dancehall` | 35% | 20%, 25% | 35%, 30% |
| `electro` | 35% | 25% | 30% |
| `ukg bounce` | 35% | 15% | 45% |
| `deep 140`, `deep 140 space` | 30% | 10% | 35% |
| `on-u live` | 30% | 20% | 35% |
| `tech house`, `club 128` | 30% | 0 | 50% |
| `techno`, `acid warehouse` | 30% | 15%, 20% | 45% |
| `darkpsy` | 30% | 15% | 40% |
| `mc session`, `dark rumble`, `forest psy` | 25% | 10% | 35%, 45%, 40% |
| `melodic techno`, `piano house` | 25% | 0 | 50% |
| `deep house`, `dub disco`, `amapiano`, `minimal` | 20% | 0 | 50% |

The roots dub presets do not have it (their drums are a drummer in a
room, and the desk's drive is theirs already), nor `e1`. `dubstep` has
it as `dubstep wobble` does (40%, 25%, 35%) since the evening of
2026-12-29, when Eli took it, `biokinetics`, `plain` and `bare` off the
list of files that are never touched. Those three do not have the bus:
`biokinetics` is a dub techno preset like `berlin chord`, which has none,
`bare` is a roots preset, and `plain` is the baseline with every
experiment at rest that the tests measure against.

**The melodica mellowed** (`x_melodica_mellow`, 0 to 1, in Visitors).
Eli, the same afternoon: "i'm not loving the melodica sound ... make it
sound less cheesy. maybe quieter overall". What made it a synthesizer's
lead was the scoop up into every note, the vibrato, the narrow pulse's
buzz with a saw beside it, and a hard band at 2.5 kHz. With the dial up
the scoop goes (none at 100%), the vibrato comes down to a third, the
first pulse goes from a third wide toward a square and is quieter, the
saw goes from 0.3 to 0.05, the 2.5 kHz band from 0.4 to 0.12, the
low-pass from 4.2 kHz to 2.1, the front takes 35 to 80 ms and the way out
140 to 340, and the voice's level comes down by up to 4.4 dB. Measured on
one A4 (`tests/drumbus.rs`): 2.5 dB quieter at 35%, 5.3 at 70%, 8.1 at
100% (the darker tone is the rest of it); what is above 2 kHz is 10.5 dB
under what is below it at rest, 13.8 at 70% and 16.4 at 100%; the note is
at half its loudest after 23 ms at rest and 46 at 70%. The vocal chops,
which play on the melodica's strip, are not touched: the dial is on the
voice and not the strip. It is the desk's and not the sequencer's, so no
note changes. Every preset but `e1` has it at 70% (`plain`, `bare`,
`biokinetics` and `dubstep` since he took them off the list of files
that are never touched). At 0 it is the melodica it was.

### More bass: the first pair and a control

[`MORE_BASS.md`](MORE_BASS.md) is the proposal; this is what of it is
built (2026-12-29), in both engines, every
part behind a dial that rests at 0. Not heard.

- **Wobble phrasing** (`x_wobble`) and **Wobble answer** (`x_wobble_fm`):
  the score and the voice are in the bass layer's synth (`sdHouseBass`,
  `shape` 4; `HouseBass` and `wobble_at` in `dsp/band.rs`), the table of
  figures is in both, and the sequencer sends the figure, the sixteenth
  of the eight bars the note starts on and sixteenths a second. Measured
  on a bar-long note at 73, 98 and 147 Hz and Reese movement 60, 85 and
  100%: the scored reese peaks 0.7 to 1.3 dB under the steady wobble it
  replaces, has 2 to 5 dB less under 110 Hz, and from 500 Hz to 2 kHz its
  open gestures are 32 to 35 dB over the shut filter around the snare
  (the steady wobble has no gap). The FM answers peak within 1.5 dB of
  the reese's own. In 32 bars of `dubstep` all 48 reese notes are on the
  score at 100% and 24 at 50%, and no other note moves.
- **Square articulation** (`x_square_art`): a stab peaks 0.8 to 3.8 dB
  under the square it replaces (it is 1.4 times the square's level to
  make up for its 3 ms front), at 73 and 98 Hz has 9 to 12 dB less
  under 110 Hz, and
  40 ms after its end there is nothing, where the plain square is still
  at -12 to -17 dBFS. In 32 bars of `grime` at 100%: 40 stabs and 4 held
  notes of 44, and 24 of the 44 bass bodies stand down.
- **Grime in A and B** (`x_grime_ab`): over forty riddims every A comes
  back the same after its B, and the Bs are a late first stab (145), a
  cut to silence (444) and a slide up (419).
- **Deep space** (`feel_bass` 20): four figures. In 16 bars of
  `deep 140 space`, 16 anchors at Presence 20% and 8 answers at 50%.
- **Three candidate presets**, each its parent with the new dials on,
  for him to compare (under Dubstep and grime): `dubstep wobble`
  (Wobble phrasing 100%, Wobble answer 50%, the Growl fader down 9 dB),
  `grime hook` (Square articulation 100%, A and B on, Growl down 6 dB)
  and `deep 140 space` (the Deep space bass). `dubstep`, `grime` and
  `deep 140` are untouched. A minute of each from bar 24, the candidate
  against its parent: 35 to 70 Hz -19.8 dB against -19.9, -26.0 against
  -23.5 and -21.5 against -20.2; 70 to 160 Hz -23.0 against -22.2, -22.2
  against -21.5 and -24.3 against -21.4. None has more for the sub.
- **The limits** (`more_bass_stays_inside_the_limits` in
  `tests/safety.rs`): each new dial at full with the layer, the octave
  drops, the tails, Deeper, Crunchier, Presence, Reese movement and Drop
  impact at full, on `dubstep`, `techstep`, `grime` and `deep 140`, and
  the three candidates as saved. Under 160 Hz against the same passage
  with the new dials at rest: `dubstep` -14.3 dB against -14.4 and its
  loudest second -11.2 against -11.7 (the open gestures have more of
  the reese's own fundamental than the steady wobble had: half a
  decibel in the mix, and the most any case adds); `techstep` -11.2
  against -11.1; `grime` -13.9 against -13.6; `deep 140` -13.6 against
  -11.9. Under 25 Hz every case is at -54 to -60 dB (`techstep` -47,
  as it is at rest). The peak is at the limiter or under in all.
- **At 0, nothing**: every older fixture passes untouched (183 tests
  before this batch's own).
- **From both engines, note for note** (2026-12-29, after the merge
  into `main`): `sc_dump_58` to `61` and `sc_perf_78` to `82`, posted by
  the dev engine: the three candidates as saved (a day and sixteen bars
  each), the wobble with the FM voice in every block, and the grime hook
  under Switch-up with half its phrases articulated. The browser engine
  matched all nine as written. Five older fixtures posted again from the
  same engine were the repo's byte for byte. The synth's sound was
  compared before that, offline (`scsynth -N` against the browser
  engine's: the scored reese, the FM answers and the stab each within
  1 dB).
- **Not built** of the proposal: the kick's shorter duck on the square's
  strip, the echo throw from a deep answer, the percussive bass that
  owns the low note (its step 2), and the preset families (step 3).

### The bass is the protagonist

Built on 2026-12-26 from a note Eli passed on: "hypnotic without being
predictable", "bass maximalism, arrangement minimalism". Nothing here has
been heard yet.

**Two layers.** Every bass note is two synths on two strips. `bass` is the
body: the fundamental, nothing above 260 Hz, hardly changing. As a bare
sine at 37 to 70 Hz it filled the mix's peak level and Eli could hardly
hear it: his "this is it" mark had 12 to 15 dB less at 70 to 160 Hz than
the reference record. **Bass presence** gives the body a second and third
harmonic there, most on the lowest notes. `growl`
is the character: everything above, high-passed at 95 Hz so it adds no
weight. They share the pitch and nothing else. A third strip, `mid`, is a
second bass an octave up, made from the character synth with a fundamental
of its own and no sub.

**A note has a life.** The character can swell from nothing through the
note, grow distortion as it is held, beat (two pairs of upper harmonics a
little apart), fall away like a pluck, and leave a faint high tone that
fades over two seconds after it (about one note in three). The ghost is
an oscillator of its own: as a resonator fed by the note it rang far too
loud, and Eli heard it as feedback. Attacks are soft for
some notes and immediate for others. Glides vary in speed.

**Five personalities**, each a setting of the character synth: abyssal
(nearly pure sub), liquid (resonant, gliding, swelling), mechanical
(saturated, low sample rate, pulsing with the sixteenths), organic (a
plucked string), extraterrestrial (inharmonic overtones, ghosts). The bass
is always between them: each has a weight that rises and falls on a period
of its own, 41 to 67 bars, so it rarely arrives at any one. **Wander**
(`feel_wander`, 0.7) is how far from the middle of all five it may go.
The other voices drift a little too, around where their dials are set.

**The phrase evolves.** A style (drone, answer, pulse, slide, walk) gives a
phrase of two bars. The Bass buttons (`feel_bass`) hold one style;
otherwise a new style comes every 6 to 12 blocks of eight bars. Inside
that chapter the phrase is never written afresh: one note moves a
sixteenth, a long note splits, two merge, a pickup anticipates the bar, a
note is dropped, or a quiet passing note arrives and grows into the phrase
over the next blocks. Every phrase is remembered, and now and then one
from at least eight blocks ago comes back. (Recuts are the same memory at
the scale of days.)

**Two basses.** For two blocks at a time the plan can add the second
bass: either the first holds a long fundamental while the second takes the
phrase, or the second holds and the first keeps moving.

**Silence that counts.** A conductor gesture, Sub out, mutes the body and
leaves the character. It lasts a bar or two past the phrase boundary, and
the body then returns alone for two bars before its character does.

**A model of boredom.** The generator plans a riddim in blocks of eight
bars and keeps, for six dimensions (pitch, placement, duration, spectrum,
dynamics, density), how many blocks each has gone without changing. The
longer one has stood still the more it wants to move, but each change
costs one from a novelty budget, so the dimensions compete and at most two
move in a block. **Restless** (`feel_restless`, 0.5) sets how fast the
budget fills. Spectrum changes lean the bass toward a personality;
dynamics change how hard it plays; density drops or adds a bass note,
starts a duet, or has the hat, skank, organ or stab sit a while out. It is
a plan made from the seed, not a listener: it does not hear the output.
`/sd/dev/plan` posts it.

Alongside them, the same day: bus drive 6 dB, echo drive 9 dB, echo loop
low-pass 2.2 kHz, chamber 5 s and darker, and record crackle in the room
tone (`room_crackle`).

### Next-generation sounds

**Since later on 2026-12-30 the newer visitors, keys and drums are the
only ones** (Eli: "the new living instruments sound better than the old
ones. wherever it makes sense, just remove the old ones"). The three
dials `x_organic_vox`, `x_organic_keys` and `x_organic_drums` are gone
from both engines, both pages and every preset, and so are the voices
they faded from: the old horn, sigh, vocal chop, siren, drone, piano,
stab, skank, organ, supersaw and clap (`sdHorn` and the rest in
`engine/band.scd`; `Horn` and the rest in `dsp/band.rs`). What is said
below of a dial "between the old and the new", and every figure
measured against an old voice, is how they were built and is kept as
the record of it. What stays, and why:

- **The snare and the hat** keep their old voice as the machine's drum
  (`x_kit`): a note is the newer drum by 1 less `machine`, at the root
  of that, with the machine's under it. **The hand drums'** clicks and
  taps (`mode`) are the old voice's.
- **The melodica**: one of the lead's five instruments (`x_lead_voice`
  at 0), and 22 presets have it.
- **The crunch** on the melodica, under Warm grit.
- **The crash** is the sweep with the bronze under it, always.
- The kick and the bass had no newer voice.

Twelve tests that measured a voice against the one before it had their
bounds moved to what the newer voices measure (each says so where it
does); three of those are for his ear and are in `docs/LISTENING.md`:
a break's snare 5.6 dB over the written one, the pad 4.3 dB over the
supersaw's, the newer drums at full on the presets that had them at
35%. The newer drums' noise is up to 3 dB another level at 96 kHz.


Built on 2026-12-30 from [`NEXT_GEN_SOUNDS.md`](NEXT_GEN_SOUNDS.md), his
ask ("build the plan"): newer instruments for the voices that are not the
bass, with no samples, each behind a dial that rests at 0. Its section 7
(a review of the plan against the code) is followed where it differs from
the sections before it. None of it has been heard.

How it is made, the same for every part:

- **The band's own voices are not touched.** A newer instrument is a
  SynthDef of its own (`engine/band.scd`, "the next-generation voices")
  and a voice of its own (`web/.../dsp/organic.rs`), and `plan` in
  `band.scd` and `Band::note` choose between the old and the new as a
  note starts, from the desk's dials. They are the desk's dials, as
  `x_melodica_mellow` is: the note is the same note, and no fixture
  moves. With the dials at 0 the browser engine renders the file it
  rendered before, byte for byte (40 s each of `dub plate`, `piano
  house`, `lovers rock` and `chill hip hop` with the melodica and the
  horn let in, against a build of the commit before).
- **How hard a note is played** is its level over the band's trim
  (`velOf`; `Dials::vel`): the newer voices are brighter for a harder
  note, and Band trim does not change their tone. The trim reaches the
  browser's engine as a control (`ctl::BAND_TRIM`) for this.
- **Their noise and their differences from note to note** come, in the
  browser engine, from a generator of their own (`Organic::rng`): a
  newer voice leaves every other voice's noise as it was.
- **One note at a time from both engines**: `scripts/dev-voices.py`
  renders a list of notes (`scripts/voices/`) from SuperCollider with no
  audio device (`scripts/dev-voices.scd`, offline) and from the browser
  engine (`spacedub-cli voices`), and compares peak, level, the side,
  and seven bands. A voice that is another every time is measured over
  twelve notes. This is where the two are compared, not
  `dev-compare.py`, whose strips are shared.

**Batch 1: the warm grit, the lead, its phrasing.**

- **Warm grit** (`x_warm_crunch`, Tone, under Crunchier). Crunch on a
  held note is a low sample rate and few bits (`crunchFn`). The dial
  crossfades that, on the melodica and the lead, the horn, the stab, the
  skank, the organ, the piano, the supersaw and the vocal chop, to
  `warmFn`: the note times 1 + 2.8 crunch, plus 0.22 crunch of its
  square, through `tanh`, the DC taken off, a low-pass from 16 kHz down
  to 3.8 kHz as Crunch rises, at the crunch's own gain for a quiet note,
  and mixed in as the crunch is (all of it from Crunch 25%, or 50% on
  the voices that take half). With Crunch at 0 it is not in the sound at
  all, sample for sample. The drums, the bass and the acid voices keep
  the sampler: his preset's drums were the part the crunch suited.
  In SuperCollider each of the eight is built twice (`tonal`): under
  its own name with the crunch, the graph it always was, and with a W
  on its name with `warmFn`, asked for only with the dial up.
  Measured, one note with Crunch at 50%: above 6 kHz the melodica has
  25 dB less, the piano 68, the stab 35 and the organ 60; the level
  moves by under 0.1 dB; the two engines agree within 0.3 dB in level
  and 1.3 dB in any band above the floor. The plan's diagnosis was
  corrected by its review: at Crunch 25% the steps are 1/1288, not
  1/40, so this is a dial for a kind of grit and not a repair.
- **Lead instrument** (`x_lead_voice`, Visitors; snaps on the station):
  what plays the melodica's hooks. 0 the melodica; to 25% the **reed**
  (`sdLeadReed`: one sine whose phase its own pitch bends, more with
  more breath, through a one-sided soft clip; a valve's click; air; a
  box of three resonances a little apart on the two sides; a pitch that
  sags 10 cents as the breath ends); to 50% the **flute**
  (`sdLeadFlute`: a tone, an octave that comes in above a threshold of
  breath, a puff of air, breath at the note's pitch rung by a comb the
  pipe's length; it starts 18 cents flat); to 75% the **mallet**
  (`sdLeadMallet`: five modes as damped cosines, a kalimba's ratios
  with Mellow at 0 and a wooden bar's at 1, weighted by a strike
  position drawn for every note, shorter the higher the bar, the upper
  modes to either side, a mode near half the sample rate faded out);
  above that the **kora** (`sdLeadKora`: two `Pluck` strings 0.18%
  apart, one to a side, and two resonances of a gourd). Each takes
  Mellow melodica (darker, softer, up to 3 dB quieter) and the warm
  grit, and has two high-passes at 220 Hz.
  The kora's strings are plucked by a triangle with its corner at the
  plucking point and a little noise, not by noise alone as the plan
  had it: a string plucked by noise is as loud as its one period of
  noise happens to be, and two notes were 5 dB apart.
  Levels (`leadLevel`, `leadUp`), against the melodica with Mellow at
  70%: the reed and the flute within 1 dB of its average level from
  311 to 880 Hz, peaking 3.5 dB under it; the mallet and the kora,
  which die away, peaking 3 to 3.5 dB over it and between 1 dB over
  and 6 dB under it on average. Under 160 Hz each has less than -93 dB. The two engines
  agree within 1.4 dB in every band above the floor.
- **Lead phrasing** (`x_lead_feel`, Visitors; a dial of the riddim):
  the hook and the horn's answer as a phrase (`leadPhrase` in
  `seq.scd`, `lead_phrase` in `seq.rs`). The level swells and falls
  over the phrase (0.82, 1.05, 0.92, 0.72); a note within a fourth and
  a quarter note of the one before is joined to it at odds of 65% of
  the dial (a glide of 45 to 85 ms, no attack of its own, the note
  before held a third of a sixteenth longer); every note but the first
  is up to 24 ms late; and the middle note, at odds of a quarter of the
  dial, has a grace note of the scale's next step up 45 to 65 ms ahead.
  A generator of its own, four numbers a note: nothing else moves, and
  at 0 it is not asked. The grace note is sent a step ahead of its
  note, so it is never late for the server. In forty hooks of `dub
  plate` at full, 29 of 168 notes are joined and 5 have a grace note.
  **The glide is heard on the four newer leads and (batch 2) the newer
  horn.** The melodica and the horn as they were have no glide and get
  the rest; the mallet and the kora strike a joined note more softly
  and do not glide. The melodica and the horn have six voices each in
  the browser engine where they had four (a held-over note and a grace
  note are more at once).
- **Checked**: `tests/next_gen_sounds.rs` (the warm grit; the four
  leads at 44.1, 48 and 96 kHz and three pitches; a harder note is
  brighter; the phrasing; a minute of `dub plate` on each lead with
  everything at full: no note cut short, no more under 160 Hz, under
  the limiter). `sc_perf_94` and `95` are new from the dev engine
  (`dub plate` with the phrasing at 80%; `melodic`, 48 bars at full,
  with grace notes) and the browser engine matches both; `sc_perf_86`
  and `9`, posted again with the phrasing at 0, were byte for byte the
  repo's. The dev engine played every lead for a minute with no error.

**Batch 2: the newer visitors** (`x_organic_vox`, "Living visitors",
Visitors).

- **The dial is how much of a note is the newer instrument's.** `plan`
  and `Band::note` play both: the old voice at the root of what is left
  and the new one at the root of the dial (as the machine's snare is
  mixed, and for its reason), and at 1 the new one alone. So it is a
  fader between two instruments, and half way a note costs two voices.
  The plan's review asked that the old graph not run a crossfade at
  rest: it does not, the choice is made before a synth is.
- **The horn** (`sdHornO`): two players, each a sine whose phase its
  own pitch bends, by an index that comes up over 75 ms and falls as
  the note is held; a bell of two bands, the low part and a fifth of
  the whole; air; the second player 9 to 16 ms behind (drawn for each
  note), duller, its pitch wandering. It keeps the old horn's scoop,
  vibrato and fall, and takes the phrasing's glide. Measured: in its
  first 40 ms it has 33 dB less above 1 kHz than under it and a tenth
  of a second on 17 dB less; the old horn has 12 and 7. So it is a
  darker horn as well as one that speaks before its brass. (As the
  plan had it, with an index to 2.7 and no plain part, it was 21 dB
  down above 1 kHz. It was opened to 17.)
- **The sigh** (`sdSighO`): each of its two notes is three voices
  across the two sides with a drift each, a saw through a low-pass at
  4.5 times the note for a throat, five formants from "ah" to "oo", and
  breath that grows. **The chop** (`sdVoxO`): the same throat, a puff
  of air on the front, four formants, softer ends.
  **Which formants are turned over was measured, not taken from the
  plan.** Two band-passes side by side cancel between them when they
  have the same sign. By the sums of their responses, turning the
  second over fills the band between the first two by 10 to 13 dB (the
  sigh) and 6 to 14 dB (the chop) and costs 4 to 9 dB between the
  second and third; turning every other one over, as the plan had it,
  deepens the gaps above by up to 12 dB more. The second alone is
  turned over.
- **The siren** (`sdSirenO`): the rate drifts by 3.5%, the sweep's
  corners are rounded over 4 ms, a resonant low-pass follows the pitch
  at 2.4 times it, a one-sided soft clip, two high-passes at 150 Hz,
  and it is 18% quieter at the top of each sweep.
- **The drone** (`sdDroneO`): the old one with its two upper partials
  and a third (4.18 times the pitch) each swelling and fading on a
  clock of its own, and its rosin too.
- **Levels** (`voxLevel`), against the old voices in the browser
  engine: the horn within 1.5 dB, the sigh 0.4, the chop -1.4 to +2.4
  by vowel, the drone -1.3; the siren 2.5 dB under on average and 2.5
  over at its peaks (its filter rings). Half way along the dial each is
  within 1.7 dB of the old one's level, but the chop on "eh" (+3.7).
  None has more under 160 Hz than the old one by over 4 dB, and the
  siren has 13 dB less. The two engines agree within 1.5 dB in most
  bands and 3.2 dB at the widest (the horn's two players, over six
  notes).
- **Found on the way, not changed**: SuperCollider's old siren has
  more under 160 Hz than the browser's (`docs/BUGS.md`, under "Left").
- **Checked**: `tests/next_gen_sounds.rs` (levels at three rates, the
  horn's front); the dev engine played all five with the dial at 1 and
  at a half with no error; `sc_perf_86` posted with the desk's dials up
  was byte for byte the repo's.

**Batch 3: the newer keys** (`x_organic_keys`, "Living keys", Chords &
melody). The dial works as the visitors' does.

- **The piano** (`sdPianoO`): two strings a note 0.11 to 0.16% apart,
  each a sine its own pitch bends for 70 ms; two partials at 2.004 and
  3.012 times; a level that falls in two stages (0.35 and 1.15 of the
  decay) and sooner the higher the note; the four notes up to 6 ms
  apart; a felt hammer (bands at 380 and 1750 Hz); two resonances of a
  soundboard. It dies sooner than the old piano for the same decay, so
  it is 2.3 to 3.6 dB under it on average at the same peak.
- **The stab** (`sdStabO`): as saws, each held back by another part of
  its period every note (SuperCollider's `Saw` has no phase to set, so
  it is a delay in both engines, as the supersaw's is), each note up to
  4 cents off, the notes up to 4.5 ms apart, the sum through `tanh`
  ahead of the filter. As tines (`organic`): a one-sided clip that
  bites harder the harder it is played, a felt thump, a ping at 13.8
  times the note, the pitch wobble at 0.4 of what it was and a tremolo
  from side to side at 2.8 Hz. The metal chord (`x_chord_fm`) is the
  old one's.
- **The skank** (`sdSkankO`): as strings, strummed up or down at 3.5 to
  8.5 ms a string and damped more or less, each drawn for every chop;
  plucked by a triangle and a little noise, as the kora is; through
  bands at 260, 580 and 1800 Hz; the strings 0.12 apart from side to
  side. As pulses: out of step, under a low-pass that falls from 3.8 to
  1.6 kHz in 35 ms.
- **The organ** (`sdOrganO`) for the bubble: wheels that start where
  they are, the third harmonic struck for 35 ms, a click of two bands,
  and the three upper drawbars through a tremolo at 5.8 Hz from side
  to side with a little vibrato.
- **The pad** (`sdPadO`): where the old organ's front is 0.15 s or
  more (`x_pad`), the newer voice is this and not the organ: five
  harmonics a note, each swelling and fading on a clock of 4 to 9
  seconds, a pair a quarter of a percent apart on the two sides, air
  at twice the note, and a low-pass that opens from 900 Hz to 2.6 kHz
  over the front and closes on the way out. Where the pad is the
  supersaw's (`x_super`), it is the newer supersaw.
- **The supersaw** (`sdSuperO`): its 28 saws held back by another part
  of their period every note, each note drifting by up to 2.5 cents
  while a pad is held, `tanh` ahead of the filter.
- **How hard a chord is played** is its level over the band's trim, and
  a voice turned down on its own dial (Piano at 30%) plays softer by
  that: the plan's review asked for a source of velocity ahead of the
  trim, and this is the one there is without changing a note's
  arguments.
- **Levels** (`keysLevel`), against the old voices: within 1 dB on
  average but the piano (above), the stab's saws (-1.6) and the
  supersaw's pad (-2.1). The two engines agree within 1.8 dB in every
  band above the floor, but under the lowest note of a high piano
  chord (4.3 dB, the hammer's thump, another every time).

**Batch 4: the newer drums** (`x_organic_drums`, "Living drums", Drums &
groove). Not the kick. Less of the dial reaches a drum the more it is
a machine's (`x_kit`), and the clicks and taps stay the old voice's.

- **The snare** (`sdSnareO`): rim modes up to 1.5% off and weighted by
  a strike position drawn for every hit; a body that starts up to 35 Hz
  higher the harder it is hit; and wires in place of the band of noise:
  silent for 2.5 ms, then a band at 1.9 kHz and a sizzle over 5.2 kHz
  that buzzes at 180 Hz for 25 ms, 12% of it out of phase on the two
  sides. The wires fall to a fifth of their level in a quarter of
  the decay and are gone in 0.85 of it (shortened on 2026-12-30, when
  Eli heard them as "a burst of bright noise": measured on a riddim,
  their noise is as long and as loud as the old snare's).
- **The hat** (`sdHatO`): its squares out of step, each hit up to 7%
  longer or shorter and 1% sharp or flat, three pairs of sines for
  bronze under the squares (a quarter as much as them, ahead of the
  hat's own band-pass), a low-pass that is higher the harder the hit,
  and on a ride its bell and the stick's tip.
- **The clap** (`sdClapO`): four pairs of hands 5 to 11 ms apart, each
  in a band and a place of its own, a thump at 680 Hz, and the old
  clap's room.
- **The hand drum and the shaker** (`sdPercO`): a skin bent further the
  harder it is hit, modes weighted by where it is struck, a shell; and
  for the visitor's shaker four grains 7 to 9 ms apart. (The band's own
  shaker, `x_shaker`, is the hat with `organic` up: the newer hat keeps
  the old one's shaker there, and no beads were added to it.)
- **The crash** (`sdCrashO`): a layer played under the old crash and
  not in its place, four tones at 1.42, 2.18, 3.49 and 5.32 kHz, each
  bent by a sine at 1.414 times it, at `impact` times the dial. The
  crash is 3 dB louder with it and has 10 dB more from 1.3 to 3.7 kHz.
  A sweep that is not a crash is not touched.
- **Levels** (`drumLevel`): every drum within 1.1 dB of the old one on
  average. The two engines agree within 2.7 dB in every band (the
  rim's modes, a different strike every time) and most within 1.

**All four batches together.** `tests/next_gen_sounds.rs`: every dial
at full on `piano house`, `hip hop`, `jungle dub`, `dub plate`, `ukg
bounce` and `atmo dnb` (the first and third at 44.1 and 96 kHz as
well): under 160 Hz within 0.1 dB of the dials at rest, the peak at the
limiter's -1.0, no note cut short, and Stop no later than it was. On
the dev SuperCollider engine, forty seconds of `piano house`, `jungle
dub` and `hip hop` at rest and at full: the peak -1.0 dBFS both ways,
35 to 160 Hz the same to a tenth of a dB, no error;
`scripts/check-safety.py` passes. In Node (`web/test/smoke.mjs`, thirty
seconds) the engine takes 10.5% of real time with all six dials at
full, 1.07 ms of a 2.67 ms quantum at worst. `scripts/test.sh` (then `cargo test --release`)
--no-fail-fast`: 234 pass. With every dial at 0, forty seconds of four
presets are byte for byte the render of the commit before the work.
**The preset retrofit of the plan's section 5 is not done**: it waits
for his ear, and `PRESET_EVOLUTION.md` (his, the same day) places the
dials for then.

### The presets, more of themselves (2026-12-30)

His ask to a reading agent ("make each preset 10-30% more of what it is")
became [`PRESET_EVOLUTION.md`](PRESET_EVOLUTION.md): 720 rows over 55
presets, each with its reason, and his answers to its seven questions.
The builder applied it the same day, and with it, at his word after he
had heard them ("bring in the new stuff too. i really liked it"), the six
next-generation dials. **Where another section of this file quotes a
preset's dial, the file is what is true now**: each preset's header has a
line naming every dial that moved and what it was.

- **Applied as written**, to 55 presets and, value for value, to the
  three candidates from their parents. One row was not: `footwork`'s
  Triplets stays at 0 (with it at 20% the body has 156 of the bass's
  notes in 96 bars and the 808 has 115, where 32 and 135: the 808 on
  most notes is what the preset is). `e1`, `plain` and `random` are not
  touched.
- **The next-generation dials** by family, from the plan's own table and
  the reading's (`docs/LISTENING.md` has every preset's): roots dub the
  reed, phrasing 70%, warm grit 75%, the three Living dials 75 to 80%;
  deep and ambient dub the mallet (the kora on `zion orbit` and
  `psydub`), 85%; downtempo the flute or the mallet, the warm grit 70%
  to all of it; house the newer keys and drums at 80 to 85% (and no warm
  grit on `piano house`); jungle the flute or the reed, 65 to 80%; and
  the machine presets (techno, psytrance, dubstep, grime, `techstep`,
  `halftime`, `footwork`, `digital dub`) a little of each, 35 to 60%,
  with no new lead. `bare` has none. `deep night` has no phrasing,
  because the station mixes it.
- **Both engines play the new presets the same**: every dump and
  passage but those of `e1` and `plain` was posted again from the dev
  engine (150, and the three station dumps by hand, of which one moved:
  the night preset's effect dials change which effect swells), and the
  browser engine matches all of them. Posting while the test suite was
  running gave stale fixtures (the engine's seven-second wait for the
  day is not enough on a busy machine): post on a quiet one.
- **Tests that pinned a preset's old number** were given the new one,
  each with a dated note. Five say something more:
  - the 30 dB that 5 to 25 Hz must be under the bass, with the story at
    its most, is 29.5 (`jungle dub` is at 29.7; it is the bass's own,
    under the subsonic filter, and no dial that moved changes it by
    more than 0.2 dB);
  - under 25 Hz with the 808 and a bass layer may be a decibel over
    the preset at rest or 55 dB down (`grime` with its MC: -59.0
    against -60.4, and less under 160 Hz than at rest);
  - `hip hop`'s bass notes with no drum under them may be a seventh of
    them, where a tenth: its conductor is drier (`cond_wetness` -0.05)
    and cuts the drums from under more of them, 43 of 320 where 20 of
    326; the riddim's notes are the same;
  - hiss is 8 dB or more under the level he heard as a fault, where it
    was 10 (`black ark` and `space echo` at -54);
  - a preset made from another no longer plays its parent's notes with
    its own dial at 0 (`jungle dub` and `dub plate`, `digital dub`'s
    bass), and the retrofits' rule of half a new preset's amount and
    one technique each is not kept: the document says both on purpose.
- **Nothing that reaches the sub was raised**, as the document held
  itself to, and the limits' tests pass on the new files.

### More variety in the bass's notes (2026-12-31)

`BASSLINE_VARIETY.md` has the plan and what was built. Seven dials, all
of the riddim's writing (`engine/riddim.scd`, `music/riddim.rs`), each at
0 the riddim as it was, each with a generator of its own so that none
moves what another chose or the riddim's length, tempo, key or drums.

| Dial | What it does |
|---|---|
| `x_bass_unlock` (Unlock) | A locked style (`feel_bass` 6 to 20, not grime) keeps every onset and the end of its second bar goes to another note of the chord (the fifth, the seventh or the octave, by Melodic) for a block or two of eight bars, then comes back. Once in four blocks at a touch, every block with it and Restless full. Three kinds: the last beat; the last beat and the one before; over half the dial, the first half of the bar from the root to the fifth or seventh. A rolling bass moves its four sixteenths together. The plan's phrase is not touched: what is played is a copy. Such a style's notes may reach an octave over the root with the dial up (they were folded down). |
| `x_bass_notes` (More notes) | A pass over each phrase as it is played. An approach: a short note a semitone under or over a note on the sixteenth before it, into the next bar's first note (half the bars at full, more where the chord changes) or into a note of this bar (a quarter); into a bar line the dub and dubstep styles may take the flat seventh. A passing note: a note of the scale between two notes a third or more apart. An octave: a note of the second half of a bar up an octave (a bar in four). Added notes are 0.75 or 1 sixteenth long and 0.65 to 0.7 of the level of the note they lead to. The note sounding there is cut to make room, by four tenths of its length at the most. A locked style gets nothing new on a step its kick has; the two rolling styles get no new onset at all, a sixteenth takes the pitch. Nothing under a note held over the bar line, into a note that is slid into, or where two notes already sound. Nothing under the riddim's lowest allowed note but one. Switch-up's phrases get them too. |
| `x_bass_notes_kind` | Which of the three: under 25% all, then approaches only, passing notes only, octaves only. |
| `x_bass_turn` (Turnaround bar) | A block's two-bar phrase is written out to eight bars (under half the dial) or four, and the last is another bar: its second half a fifth up; its last beat empty but for a pickup into the one; or its last beat a fill of three sixteenths with the middle one an octave or a fifth up. One kind a chapter; a kind that would leave the bar as it was gives way to the next. The dial is the share of blocks that have it (twice the dial under a half). A phrase in threes has its own last bar turned; four-bar and five-beat forms are left. |
| `x_chords_more` (More chords) | The share of riddims with three or four chords over four bars where Melodic had given one or two (with Melodic low, as on techno, nine riddims in ten are one chord). Four progressions a mode, none with a diminished chord: the minors to the sixth and seventh or the fourth and fifth, the dorian to its major fourth and flat seventh, the phrygian to its flat second, the majors to the fourth and fifth. The bass, the chords and the leads follow. |
| `feel_bass_b`, `feel_bass_c` | Two more bass styles on `feel_bass`'s scale, 0 not in the draw. A riddim draws among the preset's style, which counts twice, and those that are up, before anything is written from the style. The plan's labels name the style ("Now playing"); the Bass buttons stay the preset's. |
| `feel_bass_d` | A third such style, as the two above (2027-01-01, q313: "all! wander!" of three). |
| `x_bass_within` (Styles inside a track) | 2027-01-01, q314, of tech house's three styles: "wander between and also within". The share of the tracks with styles to draw from (`feel_bass_b`, `c`, `d`) on which the style changes as the track goes. On such a track the first chapter is the style the track drew, every chapter after it draws another of the preset's styles than the one before (the preset's own counts twice), and a chapter is four to six blocks of eight bars where it was six to twelve, so a track has three or four. The riddim's length, tempo, key and drums do not move; the plan's own changes (who sits out, how hard) fall where the new chapters put them. What the sequencer does by the track's style (the wobble's shape under `feel_bass` 16, deep space's harmonics under 20) goes by the style the track drew, not the chapter's. At 0 on every preset. |
| `x_bass_join` (Joined across the bar line) | 2027-01-01, q310: "maybe passing notes when the end of one is the same as the start of the next?". Read as: where a bar's last note is the note the next bar starts on (on its one, not slid into), the share of such places that get an approach note on the last sixteenth, a semitone from the note (a tone under it on the dub and dubstep styles, three times in ten), with all of More notes' rules for making room and for what a locked style allows. It is part of the same pass and needs nothing of More notes up. Such a place is six bar lines in a hundred, and one in 45 of those where the chord changes. The reading is the agent's: q359 asks. At 0 on every preset. |
| `x_bass_free` (Free bass) | From track to track. A riddim takes a place between the preset's bass and a free one (Restless 100%, Melodic 100%, Subject 0), as far along as the dial times the riddim's own number: at 100% the day's tracks are spread evenly from the preset's bass to the free one. (2027-01-01, q293: "c is cool but this should all also wander between tracks".) |
| Wander (`x_wander`) on these | With Wander up, Unlock and More notes are ceilings: a riddim has each anywhere from nothing to where the dial is ("wander to 40 max"), and one riddim in three has no turnaround bar. At 0 every riddim has the dials as they stand. |

The last two are `bass_wander` in `music/lean.rs` / `bassWander` in
`desk.scd`: they change the feel a riddim is written with, as Between
tracks does, from the day and the riddim's place in it. A hand that
moves Restless, Melodic, Subject, Unlock, More notes or the turnaround
has the riddim playing as the dials say, until the next. "This track:"
says "a freer bass", "the bass unlocks" or "stays locked", "extra bass
notes" or "no extra bass notes". Test:
`house::the_bass_wanders_between_tracks`.

The plan's label says ", its end on another note" and ", a turnaround
bar" on the blocks that have them. Tests: `tests/suite/bassline.rs`;
`parity.rs` cases 84 to 93 and 102 to 104, passages 117 to 119, 122
and 123.

### The five the creative batch had left (2027-01-01)

`MORE_CREATIVE_SOUNDS.md`, section 14, listed five parts as left. Each
is built, with a dial that rests at 0, where everything is as it was.

| Dial | What it does |
|---|---|
| `x_listen_ripple` | With `x_fx_listen` up, the bass's level (the one that lifts the chamber's top) also goes to the two tunnels and to the phaser on the stab's, the skank's and the organ's strips. The tunnel's loop low-pass opens as 15% more of `x_tunnel_tune` would (up to 255 Hz), and its tuning does not move. The phaser's sweep is up to 35% higher. Heard only where `x_tunnel` or `x_phase_chords` is up. The level is read a control block late in both engines. |
| `x_glitch_spare` | What the kick's strip and the three bass strips (`bass`, `growl`, `mid`) put on the desk is kept beside it and taken out of what the glitch catch records and of what it replaces, so they play on through a catch. Their echoes and the drum bus's part of the kick are caught with the rest. |
| `x_relay_wide` | A relay where no recording has the first voice: the acid sequence has it where `x_seq` is up, else the vocoder as an instrument where `x_vocode_inst` is up, and the lead answers (else the lead and the horn, as before). Those two play all the time, so the script has a gesture of a new type, `hold` ("the acid line waits", "the vocoder waits"), over the bars where the other has its turn: bars 8 to 16, 18 to 20 and 22 to 24 of the relay's 28. The sequencer leaves the sequence out there (`holdAt`, `hold_at`); the vocoder's synth has a `hold` that closes it in 30 ms. "Now playing" names the hold. |
| `x_just` | The sigh's notes and the swarm lead's (`x_lead_weird` over five sixths) are moved off equal temperament toward five-limit just intervals over the riddim's root, by the dial's share of these cents: 0, +11.7, +3.9, +15.6, -13.7, -2.0, -9.8, +2.0, +13.7, -15.6, +17.6, -11.7. Done where a note is sent (`note` in the sequencers), so nothing written changes. The drone's three notes were pure already (3/2, 9/8 or 16/15). |
| `x_stereo_blooms` | With `x_stereo_story` up, the width over 220 Hz is also 1.25 for the four sixteenths after a choir's shadows are sent (`x_mic_choir`), and through the wash that ends a riddim (`washAt`, `wash_at`). |

Tests: `tests/suite/leftovers.rs`; `parity.rs` cases 99 to 101 and
passage 120 (the relay's script and the sequence waiting).

### Dirt: the reese's place taken by a voice that speaks (2027-01-01)

Eli, of `dubstep` (q311): "cheesy regardless. the bass needs an
overhaul. more driven and dirty without being overdriven to static.
more complex." Built in both engines behind one dial, `x_bass_dirt`
(Dials, Bass, "Dirt"), at 0 on every preset: there the reese is as it
was, sample for sample. Heard only in A/B clips (q349 to q351).

With the bass layer a reese and the dial up, every note of the layer is
another voice (`sdHouseBass` in `band.scd`, `HouseBass` in
`dsp/band.rs`):

- **Driven twice, and its top taken off.** Two sines, the note and its
  octave, a hair apart on the two sides (0.4% each way), bent by a
  third sine at the note. Driven to one side, through two formants and
  a low-pass for the chest, driven again, then a low-pass at 5.2 kHz
  (lower with Deeper) so that the drive is grit and not hiss. It takes a
  fifth of Crunchier where the reese takes a half: held samples over
  the drive are the static he did not want. The dial is how hard both
  drives push and how far the sines are bent.
- **It speaks.** The two formants move between two vowels as a mouth
  opens, one pair of four for the note.
- **More complex: a gesture a note.** How the mouth moves is one of
  six: out and part of the way back (a "yoi"), a wobble in time (a
  quarter, an eighth, or their triplets), held and slowly opening with
  the octave below roughening it (a growl), opening, closing, and a
  stutter at twice the wobble's rate. A note draws its gesture, vowels
  and rate from where it is in four bars, so the four bars are a riff
  that comes round, and the last bar of every eight draws its own. A
  note under two sixteenths has one of the three gestures that need no
  time. The reese's own movement and the wobble's score are not used
  on such a note.

Measured, one note of each gesture against the moving reese at the same
arguments (`scripts/voices/batch8.txt`, both engines offline): the two
engines within 0.2 dB in every band; the peak within 1 dB of the
reese's; under 160 Hz never more than the reese (-29 to -38 dB against
-29.2), so nothing more for the sub, and it goes through the layer's
two high-passes at 85 Hz and its clip as the reese does; 1 to 2.5 kHz
20 dB over the reese, and 6 kHz up under it. In 16 bars of `dubstep`
the mix under 70 Hz is the same to 0.1 dB with the dial at full.

Tests: `bass::dirt_is_on_every_reese_note_as_a_riff_and_moves_nothing_else`;
`parity.rs` passage 121 (the notes from both engines); and Dirt at
full with everything heavy on `dubstep` and `dubstep wobble` in
`more_bass_stays_inside_the_limits` (extended; it passes).

## 7. The riddim

A riddim is the unit of composition. It is generated whole from a single seed
and is fully described by a small data record:

- root and mode (minor: aeolian or dorian), with the root chosen from the
  calibration file's good frequencies
- tempo, fixed for the riddim's life. First range: **116 to 144 BPM grid
  felt in half time** (effective 58 to 72 BPM pulse; dotted-eighth echo = 3
  sixteenths of the grid), scaled down by the Slower dial (section 6,
  "Character"): 82 to 102 as it stands
- drum skeleton: **one-drop**, **rockers**, or **steppers**
- swing and how far behind the beat the drummer sits
- one or two chords
- a pattern for each voice, one to four bars long
- a hook for the lead and an answer for the counter-line
- length in bars, giving a life of 10 to 20 minutes, or of 3 to 6 with
  the Shorter songs dial where it rests (section 6, "Character")

The same seed always produces the same riddim.

As built (`engine/riddim.scd`): the record is documented at the top of the
file. The generator picks the root from the notes between the lowest usable
frequency and A1, builds one or two chords in thirds on the scale, and
writes one bass rhythm and contour that is sung over whichever chord the
bar has. Drums come from the skeleton. Hooks and answers wait for voices 9
and 12. The hand-written riddim of milestone 2 is kept, at its first
tempo, behind a button; the broadcast is what plays.

## 8. The conductor

The conductor plays the desk. It does not write notes.

**Three slow variables:** density, wetness, tension. They set how likely each
gesture is. The local hour sets their baseline: sparser and heavier at night.

**Gestures.** Each is quantized to the bar, starts on a phrase boundary of 4,
8 or 16 bars, and has a cooldown.

| Gesture | What happens |
| --- | --- |
| Bass drop | Bass muted for 2 to 8 bars, then returned on a downbeat |
| Sub out | The bass's fundamental muted, its character left; see section 6 |
| Drums only | Everything but drums and room tone muted |
| Bass and room | Drums out, bass alone in the space |
| Throw | Echo send opened for one hit |
| Runaway | Echo feedback pushed past unity, then caught |
| Time smear | Echo time moved while the loop is full |
| Sweep | High-pass filter rides up a channel or the whole mix, then drops. The whole mix's lets go 80 ms before the step it ends on (three quarters of a sixteenth at the most): the desk's filter takes that long to come down, and let go on the step it took the front off the one it was leading to (Eli's mark of 2026-12-29, "thin"). The same for the Filter build's. |
| Strike | The spring is hit |
| Reveal | A hidden voice (hook, voice, counter-line) let through for a phrase. The counter-line comes in with the hook, by its own odds |
| Recording | A piece of something Eli recorded, into the echo (section 16) |
| Headline | One of the day's titles, spoken through the chord (section 16) |
| Wash out | Everything dissolved into the returns, then an airlock of 5 to 9 s with the band out and the echo held at 0.94 feedback into the chamber. The next riddim comes in under it and lets the feedback down over four bars (Arrive). It never goes silent: Eli asked for an eternal flame (2026-12-26) |

**Tension accounting.** The conductor tracks how long the bass has been
withheld and how long since the last payoff. It will not stack drops without
a return, and it will not leave the mix full for too long.

**Versions.** Within a riddim's life the conductor makes several passes with
different rules, like the A and B sides of a single: a fuller version first,
then sparser, stranger ones.

As built (`engine/conductor.scd`): every gesture. Reveal, the tape brake
and the stronger versions are experiments, off until their dials are
raised (section 6, "New ideas"). The script is
written when a riddim starts, and the desk at any step is the resting
values changed by whichever gestures are active, so nothing depends on
having been there earlier. Wetness also sets quiet standing sends. A
control moved from the panel stays with the hand until "Give the desk
back". Moving a bias dial rewrites the rest of the script.

A throw is aimed at a note that sounds (2026-12-27). The script once read
the riddim's first sketch: it threw voices the plan had sitting the block
out (435 of 7,605 throws in a day of `e1`), and threw the bass's character
"from the downbeat" under a bass that does not play there. Now a voice
sitting out gives its throw to the next of snare, stab, skank and hat that
is playing; the character is thrown on the bass's first note of that bar
in the block's own phrase; in a triplet bar the bass and the hat are
thrown on the first of their triplets; and a runaway moved onto a drop is
fed by a voice with a hit in the feed's eleven steps. The kick's ducking
goes by whether the kick is cut where the hit lands, not where the desk
stands a lookahead earlier.

## 9. The clock

The whole composition layer is a pure function of the time.

- A fixed epoch is chosen once and never changed.
- Each **local day anchored at 4:00 AM** has a seed derived from the date
  (avoiding a 00:00 UTC seam during evening listening). From it comes the
  day's ordered list of riddims and their lengths. The last riddim of a day
  washes out at the next 4:00 AM whatever its planned length, so days that
  are 23 or 25 hours long at a clock change need no special case.
- At a riddim's start the conductor generates the **entire gesture script**
  for that riddim from its seed using an **explicit, self-contained
  deterministic PRNG** (never SuperCollider's global thread RNG).
- To join at any moment: find the current day's riddim containing now,
  regenerate its script, and seek to the current bar.
- Wash-out transitions include a 5 to 9 s airlock carried by the echo
  (section 8), which gives an inaudible window to
  re-sync `scsynth`'s audio clock to wall-clock time on multi-day runs.
- Some riddims are **recuts**: their seed points back to a riddim from an
  earlier day, played with a new script.
- Local time drives the time-of-day baseline.

As built (`engine/clock.scd`, `engine/seq.scd`): as above, with about 300
riddims a day (about 90 with Shorter songs at 0) and one in seven a recut. The sequencer's clock is set from
the wall clock when the band starts and at every change of riddim. Skip
moves this engine's clock forward; "Back to the broadcast" undoes it. The
time zone is read once when the engine starts, so across a clock change a
running engine's day turns over an hour from 4:00 until it is restarted,
and one started after the change deals its day from the new 4:00: the 23-
and 25-hour days above are not built.

A tick that comes late (the language was dealing a day, a phone held the
page up, the clock was moved on) leaves out the steps whose moment has
passed and comes in on the next sixteenth that can still sound on time;
the conductor sets the desk for the step it lands on, and a strike or a
recording whose step was left out is not played. Before 2026-12-27 every
missed step was sent at once, up to a second of them (52 notes over two
preset changes in one log). A clock put back within a riddim plays on
from there (it was silent until the old place came round). The browser
engine also leaves out a band note that reaches it more than 60 ms after
its moment; controls are always set.

### The station

Built on 2026-12-26 (the review's "Station mode"). It is a switch, two
preset names, one for the day and one for the night, and the length of a
turn, on the Lab tab under "Newest ideas". It is off unless Eli turns it on, and off is the engine as
it was.

- **The mix.** How much of the night preset there is at a moment is the
  conductor's own night curve: all of it at 3:00, none at 15:00, half at
  9:00 and 21:00. Every saved dial sits that far between the day preset's
  value and the night preset's. A dial a preset does not name is at its
  built-in value there, as when that preset is loaded. Switches change
  over at the half. Four are left alone: the hand riddim, the conductor's
  own switch, the tape's tempo and the echo time.
- **The length of a turn** (2026-12-28). "Day to night and back in": 20
  minutes, 1, 2, 4 or 8 hours, or a day, which is the curve above and
  what it was. A shorter turn is counted from local midnight, starts all
  day and is all night half way through: with an hour, day on the hour
  and night at half past. Nothing else changes, so the dials still move
  only when a riddim starts: a 20-minute turn is three or four steps
  with riddims of five minutes, and with riddims as long as the turn it
  is no turn at all. The length is kept with the station off, in the
  fourth line of `state/station.txt`; changing it deals the day again.
- **When the dials move.** Only when a riddim starts, to the mix at that
  moment. So a riddim is written and scripted once, nothing changes under
  a note, and joining half way gives the same desk as having been there.
  One riddim to the next is at most about 4% of the way.
- **The timetable.** The dials that write the notes and set the tempo are
  read by the clock for each riddim as it lays out the day, at that
  riddim's own start. The day is still a function of the time, the two
  presets and nothing else, and it never jumps while the station is on.
  With `e1` by day and `deep night` by night, 2026-12-26 has 91 riddims
  as it has without: the one at 4:00 is at 83 BPM, those from 11:00 to
  18:00 at 97 to 109, the one at 1:35 at 81 (the seed has a say in each).
  Dealt twice, the day is the same.
- **The hand.** While it is on, the note-writing dials (Slower, Sparser,
  Melodic, Restless, the Bass buttons, Phrygian, Off the one,
  Four-bar phrases, Odd cycles) are the station's and spring back. Any
  other dial a hand moves is the hand's until the next riddim starts.
  What the conductor is playing is left to it; a control it has borrowed
  is told where it now rests.
- **Off.** Every dial goes back to where the hand last left it, which is
  where a restart would put it. Loading a preset or "Back to the preset
  as saved" turns the station off. Turning it on or off deals the day
  again where the two presets differ in Slower: the music jumps.
- It is remembered across restarts (`state/station.txt`). A preset saved
  over is played as saved from the next riddim.

### Mix between tracks

Eli, 2027-01-01: "song transitions are perfect for dub tracks but not
for dance genres ... ideally the beat doesn't stop". One dial, **Mix**
(`x_mix`, 0 to 1, in Form), off at 0, where every track washes out and
leaves the echo alone in its airlock as before.

In both engines (`mix_between` and `layout` in `music/clock.rs`,
`warp_for` in `music/seq.rs`, `MixOut` / `MixIn` and `mix_mute` in
`music/conductor.rs`; `mixBetween` and `layout` in `engine/clock.scd`,
`warpFor` in `engine/seq.scd`, `mixout` / `mixin` and `mixMute` in
`engine/conductor.scd`), and on at 100% in the 34 presets with four on
the floor or a break, less the hip hop ones, dancehall and `gnawa sub`.
He heard one question of it (q360, tech house, clips): the drum bridge
"is great", the echo over the beat "is great", build and drop "can
work occasionally", the wash "works sometimes"; "my answer is same for
all of them". Not heard in the room.

One band hands over; there are not two decks. The day is in **sets** of
4 to 7 tracks (`x_mix_set` fixes the number). Inside a set a track has
no airlock and no wash: its last bars are a way out and the next one's
first bars a way in (`x_mix_bars`, 4 to 16, 8 at rest; they are added
to each track, so a track's own bars are not spent on them). A set's
last track washes out. The planner picks the kind (`x_mix_kind` 0)
by his answer: nine boundaries in twenty are a drum bridge, nine the
echo over the beat, two a build and drop; or one kind is forced:

| | Kind | Way out | Way in |
|---|---|---|---|
| 1 | Drum bridge | The bass is cut at once, the chords after two bars in which they are thrown into the echo; the rest is drums and hand drums, in no key, with the mix's high-pass climbing to 300 Hz over the second half | Drums from the one, the chords from half way, the bass at the end |
| 2 | Build and drop | A build of the kind the breakdowns have (roll, riser, filter, breath, by the preset's build dials, or the button's where they are all at 0) over the last four bars, the bass out for all of it and the kick playing | The next track's first step is the drop, with its impact and peak; nothing is cut |
| 3 | Echo over the beat | What plays a tune goes further into the returns and the echo is held at 0.9, the bass leaves half way and the chords at three quarters; the drums stay dry and play on | Nothing pitched for half the bars while the echo is let down |
| 4 | Stop and jump (any tempo change over the glide's limit) | High-pass to 500 Hz over two bars, the last beat thrown into the echo, then half a bar of silence with the echo ringing | The drop, as for 2 |

**Tempo.** A change of `x_mix_glide` percent or less (6 at rest) glides:
the sixteenths of the way out go in a straight line from this track's
length to the next one's, the echo's time following bar by bar, and the
track is that much longer or shorter (`Riddim::seconds`; the timetable
is laid out by it, so it is still a function of the time alone). A
bigger change jumps on the line, and the planner makes it a stop and
jump. The key changes on the line; in kinds 1 and 3 nothing pitched of
either track is playing there.

The sequencer sets its clock by the wall clock at a change of riddim
only where the track before washed out: inside a set there is no
airlock to hide the grid moving in, and the set's wash sets it.

**More echo** (`x_mix_echo`, 0 to 1, off at 0; Eli, 2027-01-01, with
the mixes playing: "some of the new transition styles could still use a
bit of an increase in echo just to help cover up the transition ... or
maybe, most of them"). On every kind's way out the echo's feedback
climbs over the first half to 0.55 at the least and 0.9 at full (never
under what the kind itself asks), and the snare and hat of the last
beat are thrown into it, and from half the dial those of the last beat
of every fourth bar (not on the stop and jump, which has its own
throw); over the way in it is let down to where the track has it. A
build still lets the echo down for its drop. At 60% in the 34 presets
that mix: the amount is the agent's, not heard.

**Hold** on a track that is mixed into or out of loops the track as it
is with no mix: its own bars from the same start, its wash and its
airlock (`plain` on the timetable's entry, `clock_hold` / `hold:`). The
steps are the same steps, so the band plays on in place and what a way
in or out had cut comes back; pressed past the end of the track's own
bars, it is at the top of the loop. Letting go is the broadcast, which
has moved on.

**The tease** (`x_mix_tease`, 0 to 1, off at 0; at 1 in the 34
presets that mix since 2027-01-01, his choice on q399 to q402). In the last four bars of a drum bridge
(the last half of a shorter one) the next track's first hook is heard
over this track's drums: the first visitor of the next track's script
that plays a tune of its own (a melodica, a horn or a sigh, of two bars
or more), from the next track's own record and in its key, note for
note as that track will play it when the visitor comes, under the
bridge's high-pass. The dial is how loud. It is written on the way out
when the script is (`tease_into` / `teaseInto`; "Now playing" and a
dump name it: "mix out: drum bridge, and the next track's melodica"),
played by the visitors' own code (`visit`) and let through the cut of
that one strip (`mix_mute`). Only the drum bridge has it: it is the one
way out with nothing pitched of the old track left to clash, in the
echo or out of it. After the line the way in is as it was, so the hook
is gone again until the track brings it. Where the next track has no
such visitor nothing is teased.

Not done: the next track's drums, bass or chords before the line. That
needs the sequencer to play two tracks' parts at once.

### Between tracks

Built on 2026-12-29, Eli's ask: "it would be nice if a bit more could
change in between each track, enough to feel a little more interesting /
different, not enough to invalidate the preset."
[`docs/BETWEEN_TRACKS_PLAN.md`](docs/BETWEEN_TRACKS_PLAN.md) is the plan
it was built from. One dial, **Between tracks** (`x_between`, 0 to 1, in
"What it does, and how often" on both pages, and on the board). At 0
every riddim of a preset is dealt from the same dials, as before. It is
at 50% in every preset but `plain` and `bare`, which are one exact idea
each, and `e1`, which is never touched (his word the evening it was
built, before hearing it: "add 50% to all besides those two"). At 50%
four dials lean on a track, each up to 15% of its range.

- **What it does.** When a riddim starts, a few of the preset's dials
  lean one way or the other and stay there until the next riddim, which
  leans a different few. `round(2 + 4 * x_between)` of them: 2 at a touch
  of the dial, 4 at half, 6 at full, and never more than half of those
  the preset has up.
- **How far.** For a dial at `v` in a range `lo` to `hi`, with `u` a
  random number from 0 to 1 and `w` the dial's weight:
  `room = min(v - lo, hi - v, 0.3 * (hi - lo))` and
  `v' = v + x_between * w * room * (2u - 1)`. So a dial in the middle of
  its range leans by up to three tenths of it at full, a dial near either
  end hardly moves, and nothing reaches an end.
- **Three rules keep the preset the preset.** A dial at the bottom of its
  range is not in the draw, so a track never gains a part or an effect;
  a dial that is up never reaches the bottom, so it never loses one. Only
  a few dials a track. And only the dials on the list lean.
- **The list** (`leanKeys` in `engine/desk.scd`, `LEAN` in
  `music/lean.rs`, 54 dials, each with what "This track:" calls it):
  - Written by the clock (the riddim's feel): Sparser, Restless and
    Melodic at half weight, Subject, Off the one, Four-bar phrases, Odd
    cycles.
  - The riddim, on the desk: Octave drops, Voicings, Ninths and
    elevenths, Which riff (with House chords up), Pad, Arpeggio, The
    drummer's hands, Shared pocket, Shuffle, Driving hats, Shaker,
    Congas, Chop and Break swing (with a break up), Triplets, Rolls.
  - Sound: Crunchier, Deeper, Synth, Drift, Metal chords, Squelch, Bass
    presence, Wander, Personalities, Fold, Tails, Reese movement (with
    the bass layer up), Kick punch, Machine drums, Gated room, Break grit
    and Break squash (with a break up).
  - How often things happen: Strip sweeps, Voices recede, Bass throws,
    Kick throws, Tape brake, Catch and hold, Melodica, Horn, Hand drums,
    Sigh, Siren, Drone, Breakdowns, Rewind.
- **Never**: the timetable's dials (the tempo is the first thing a preset
  is), anything that picks one of several, every switch, the scales and
  keys, every fader, send and level, the drum bus, the 808, the bass
  layer's level, the outside voices, the conductor's three biases, and
  the effects that already wander inside a track ("Effects change
  colour"). Five that the plan listed were left off when it was built:
  Kick rumble (a level under the kick, so it reaches the sub), Break
  pitch (off is the middle of its range, not the bottom), and Tunnel
  size, Cloud pitch and the second head's time (each changes kind part
  of the way along, or sets a rhythm, so a lean on it is a jump).
  `tests/between.rs` holds the list to this.
- **Which dials.** Each dial has two random numbers for each riddim, from
  the day and the riddim's place in it (a generator of its own, not the
  riddim's seed). The dials that are up are put in the order of the first
  number and the first few taken, leaving out those the riddim before
  would have drawn where there are others, so that two tracks in a row
  seldom differ in the same thing (about one lean in twenty is shared).
  Of the clock's seven one leans, or two with the dial at 40% or more;
  the rest are from the desk's, with at least one of sound.
- **A function of the time.** The lean depends on the day, the riddim's
  place in it and where the dials stand, and on nothing remembered. The
  same day with the same preset is the same day; joining half way through
  a riddim, or restarting, lands on the same lean; a render of a moment
  has it.
- **The timetable does not move.** The clock's seven are leant as the day
  is laid out, from the feel alone, and none of them changes a riddim's
  tempo or length: on six presets at full, every one of a day's 313
  riddims starts and ends where it does at 0. So moving the dial writes
  the riddims again but does not jump to another place in the day.
- **Where the hand left it is kept.** The dial on the page shows the
  leaned value. What is saved, what a preset holds and what "what has
  changed since" compares is where the hand left it. A dial a hand moves
  is the hand's until the next riddim starts, and its new place is what
  the next lean is taken around; one of the clock's seven re-writes the
  riddim from where the hand put it. Loading a preset, "Back to the
  preset as saved" and Totally random set the centres, and the riddim in
  play leans again at once. With the dial at 0, and on Stop, every dial
  is back where the hand left it.
- **With the station on**, the lean is taken around the station's mix for
  that riddim. The station mixes `x_between` as any dial, so it leans
  only where its two presets have it up.
- **The pages.** "Now playing" has one more line, "This track: sparser,
  more ghost notes, less melodica". The board marks a leaning dial with
  an amber dot (a hand's is white) and its tip says so. The engines name
  the dials and the words in the conductor's report (`cond.lean`,
  `cond.track`).
- **Measured.** At full the median riddim leans five or six dials, three
  of them by a tenth of the range or more. On eight loud presets with the
  low shelf and the makeup up, forty seconds with the dial at full are
  within 0.6 dB of the preset as saved under 160 Hz, and with every dial
  on the list put as far as it could ever lean, all at once (which no
  riddim does), the most is 2.9 dB over the preset as saved (`dark
  rumble`) and the loudest of all the runs is -10.4 dB against the
  ceiling of -9, where `techstep` is as saved
  (`between_tracks_at_its_most_stays_inside_the_limits`).
- **Both engines**: `sc_dump_64` to `66` and `sc_perf_91` to `93` were
  posted from the dev engine with the dial at a half and at full, and the
  browser engine matched them with no change. A dump ends with the lean
  ("DUMP lean", "DUMP this track:").

What this gives and what it does not:

- Restarting the engine resumes the same riddim, bar and desk state.
- Any moment, past or future, can be rendered to a file for analysis.
- The audio itself will differ slightly between runs, because echo tails and
  noise are not reproducible. The music will not.
- Turning a dial on the panel overrides the script for that parameter until
  it is released back to the conductor. Overrides are local and temporary.
  They do not change the broadcast.

### Wander

Two dials beside Between tracks, both 0 to 1 and both off at 0
(2026-12-30, from the A/B page: `ab/THESES.md`, T15). Eli, of the dials
of tone: "i want both. and 2-6 of 54 is way too few", and of the
movement, "we have to wander on the wander- something this obvious
shouldn't be swinging around all track long". `music/lean.rs` and
`engine/desk.scd` ("wander") have the same code.

- **The list** is seven: `x_kit`, `x_squelch`, `x_reese_move` (with the
  bass layer up), `feel_crunch`, `x_warm_crunch`, `x_break_grit` (with
  the break up), `x_chord_fm`. A new one goes at the end, in both
  engines. None reaches the sub.
- **A place for the track** (`x_wander`). With `c` where the hand left
  the dial, `r` its range and `u` the riddim's number for it: the low
  end is `max(lo + 0.08 r, c - 0.45 r)` and the high end
  `min(lo + top r, c + 0.25 r)`, neither on the wrong side of `c`; `u`
  under a half goes toward the low end and over a half toward the
  high, and the dial is how far of the way. Rounded to a thousandth of
  the range. Every dial of the list that is up, every track.
- **Movement** (`x_wander_move`). A dial moves on a track when the
  riddim's second number for it is under 0.6. The track is cut in
  stretches of 16 or 32 bars from its first bar; a stretch is still
  when its first number is a half or more, and otherwise the dial goes
  toward one side (the third number; the other side where there is
  less than a tenth of the range of room) by `x_wander_move * (0.5 +
  0.5 * depth)` of the way to `place -+ 0.45 r` or the dial's end, on
  a raised cosine: at its place when the stretch begins and ends.
  Rounded to a hundredth of the range. The Rust engine sets it every
  tick and SuperCollider four times a second.
- **The chopper rests** (2027-01-01, q356: "off, in to 50, and off
  again" over a steady 40; the drift from 25 to 50 measured as next
  to nothing). `x_space_chop` alone: a stretch that goes down goes
  `x_wander_move` of the way to 0, under its own floor of 25, on a
  wider curve that is at the bottom for the middle two fifths of the
  16 bars. About one stretch in four on a track where it moves. Test:
  `between::the_chopper_rests_at_nothing_for_a_stretch`.
- **The numbers** are from the day, the riddim's place in it, the
  dial's place in the list and the stretch: nothing remembered, so the
  same day is the same day and joining late lands on the same value.
- **The hand's**: a dial moved by hand is the hand's until the next
  riddim, as with a lean. What is saved, and what a preset holds, is
  where the hand left the dial, never where it wandered to.

### Classic basslines

On a Roots dub preset about one track in three plays the bass line of a
classic riddim (2027-01-02; `docs/ROOTS_RIDDIM_CATALOG_SPEC.md` is what
was asked for). The band, the key's other voices, the dubbing and the
track's length are the generator's; the bass is the line, as written.
`music/catalog.rs` and `engine/riddim.scd` ("classic basslines") have
the same code, and both read `config/riddims.tsv`, whose first lines
say how a line is written down. There is no dial.

- **The catalog** is fifteen lines, eleven of them major (five
  mixolydian, six ionian) and four minor: Real Rock, Sleng Teng,
  Stalag 17, Ba Ba Boom, Nanny Goat, Rougher Yet, Mr Bassie, Shank I
  Sheck, Cherry Oh Baby, Bobby Babylon, Boops (54-46); Cuss Cuss, Swing Easy, Tempo,
  Satta Massagana. Each is 7 to 19 notes over two or four bars, every onset
  on a sixteenth (all of them on an eighth). A line with a note off
  the sixteenths, more than 20 notes, or more than 19 semitones from
  its lowest note to its highest is refused as the file is read, and
  the engine says so. No recording and no source is in the repo.
- **Slides** (his asking, 2027-01-02): a note of a line may be
  written with a slide, and is then slid into from the note before
  it, as the generator's slides are (the same glide of the bass, as
  long as the bass's character makes it). Twelve lines have one to
  three; they are the builders', not the records', but Sleng Teng's
  and Shank I Sheck's, which are his. The one dial the
  catalog has is theirs: **Line slides** (`x_line_slide`, 0 to 1,
  resting at 1) is how much of a written slide is played, and at 0
  every note of a line is struck, as before there were slides.
- **Who draws one**: a preset whose name is in the file's list, which
  is the Roots dub category of the two pages (a test says when the
  three differ), or a station between two such presets. A preset of
  another category, one of the user's own, a session with none, and a
  station with one foot outside the category play the generator's
  tracks alone. It goes by the name a preset was loaded under.
- **Which**: from the track's seed (the day's and the track's place in
  it), by a generator of its own. One number says whether: one time in
  three (`odds` in the file). The next says which, with the same
  weight on every line the track's tempo and the sub allow, less the
  line the day's last catalog track played where there is another.
  Nothing is remembered: the same day is the same day, and joining
  late lands on the same track, the same line and the same place in
  its loop. Every line is allowed from 70 to 180 BPM, which is every
  tempo a Roots dub preset plays (84 to 132): most of them are known
  faster, at 140 to 180 in this counting.
- **The key** is the one the line is known in where that puts every
  note inside the bass's span over the sub's lowest note, and
  otherwise the nearest root that does to the one the track had drawn:
  the whole line moves by one interval, and a line that would need a
  note of its own moved is not played. The mode is the line's. A root
  may be up to eleven semitones over the lowest: the generator's own
  roots stop at A.
- **The chords** are one for each bar of the phrase, the file's where
  it has them and otherwise the chord most of the bar's bass is in,
  built on the line's scale as the generator builds its own.
- **What stands down** on a catalog track, so that the line is what is
  heard: the generator's phrases and their development, two basses,
  Switch-up's second phrase, the bass on the echo's rhythm, the
  triplet drop's six notes and triplet bars, the octave under a
  downbeat, the flat second, the note a drop is given and its octave,
  and a change of key. What stays: the track's length, the drums,
  swing, the chords' rhythms, the plan's layers and levels, drops and
  returns (a return is still the loud, crisp note), the mix between
  tracks, the 808's share, one note at a time, and the whole signal
  chain. A muted bass comes back where the track's clock has the loop.
- **Now playing** has the riddim's title in front of the track's name
  ("Real Rock: one-drop in Bb major (mixolydian)"), and the
  visualizer's score has the line as the track's bass.
- **Leaving Roots dub** deals the day again with no line in it: the
  track in play is then the generator's own, taken up as any track
  written again is.
- **Tests**: `catalog::` (the file, who draws, which, the line played
  under every dial that would change a bass, leaving and coming
  back), `safety::every_line_of_the_catalog_at_its_lowest_stays_inside_the_limits`,
  parity cases 112 to 115 and passages 131 to 136 (the tests' own
  catalog, `tests/fixtures/riddims.tsv`, and the repository's), and a
  case of `scripts/check-viz-score.py`. Every other test plays with no
  catalog (`kept` in `tests/suite/main.rs`), as it was measured. A
  line added or taken out moves which track draws which: parity case
  115, passages 135 and 136 and the score's case are posted again
  then (`catalog` among a case's dials is no dial: 0 none, 1 the
  repository's, 2 the tests'; `/sd/dev/catalog` on the dev engine).

## 10. The panel and phone listening

One static web page, reachable only over Tailscale, built for a phone and
organized into four tabs, all of which exist. Listen has the riddim, Hold
and Skip, the conductor's switch and bias dials, and Mark. Dub has pads
for the band or the tape. Still to come: the band meters. Marks go to
`marks/marks.jsonl`, one JSON object a line, with a clip in `renders/`.
`/#dub` and `/#desk` open a tab directly. A held throw or runaway is let go
when the phone disconnects or changes tab.

1. **Listen** (default): output switch, Yield toggle, the main volume's reading, stream
   player + band meters, current riddim info + Hold/Skip, density/wetness/tension
   biases, and a big **Mark** button with 1-tap tags.
2. **Dub**: touch-friendly performance pads — group mutes, momentary **Throw**
   buttons (hold to send snare/stab/voice to echo, release to close),
   **Spring Strike**, **Runaway**, and large Master HPF sweep and Echo
   Feedback/Time controls.
3. **Desk**: full per-channel strips (fader, mute, HPF, sends), FX parameters
   (echo time/feedback/filter/wow, spring/chamber levels, bus drive), and the
   **auto / manual** switch.
4. **Calibrate**: Milestone 0 sweep, mid-band check, and pink-noise controls,
   behind a safety unlock so an accidental tap cannot fire low-frequency test
   tones.

**As built on 2026-12-28, at Eli's asking** ("a big UI pass ... mobile
friendly with a floating collapsible bottom bar that shows the now playing
info and the start stop ... get rid of 'labs' altogether, we just want
lots and lots of well organized dials ... collapse dub desk and cal tabs
behind something"). This is the layout now, in both pages; where the rest
of this document says "the Sound tab" or "the Lab", read "the Dials tab":

- **A bar that floats at the bottom of every tab.** Start and Stop, and
  two lines: the riddim, then the preset, the tempo and the bar. The arrow
  (or a tap on the lines) unfolds the rest: the full "Now playing", Hold
  and Skip. Whether it is open is remembered on the phone.
- **Four tabs**, which stay at the top as the page scrolls. **Listen**:
  the presets, once (with A / B, the list of changes, save and delete, and
  the station folded under them), the output, Mark, Levels. **Dials**:
  every dial that shapes the music, in ten groups by what it is about and
  not by when it was built: Tone, Tempo & form, Bass, Chords & melody,
  Drums & groove, The break, Visitors, Echo & space, The conductor, Balance. A group
  folds, says how many dials it holds, and remembers whether it was open;
  each has "What these do". A box at the top finds a dial by any word in
  its name. A dial shows its name, a line under it for what it does, and
  its value. **Outside**: the recordings, the headlines and the lean, with
  the three dials for them that were in the Lab. **More**: the Dub pads,
  the Desk and Calibrate, as three panes of one tab.
- There is no Lab, and nothing says which batch a dial came from or that
  it has not been heard. Every dial is where it was in the engine: only
  the page changed. `/#dub`, `/#desk`, `/#cal`, `/#sound` and `/#lab`
  still open the right place.

**As built on 2026-12-26, at Eli's asking** (the tabs are as above since
2026-12-28):

- **Seven tabs.** Listen was split: **Listen** keeps Start, Now playing,
  the presets to tap, the output, Mark, and Levels folded away. **Sound**
  has the presets in full, Character and the conductor. **Lab** has the
  experiments, in three sections by when they were built, and the
  station's switch. **Outside** has the recordings, headlines and the lean.
  Then Dub, Desk and Cal. Each is at `/#name`, and a reload comes back to
  the tab it was on.
- **Totally random** (beside A / B; Eli, 2026-12-28: "a super random
  selection from every single dial ... brand new genre"). One press deals
  every saved dial afresh into a preset called `random` and loads it
  (`/sd/preset/random`); another press deals it again, without asking. It
  is a preset like any other from then on: A / B flips between it and the
  one before, "What has changed" counts from the deal, and saving under a
  name keeps it. Its file is this machine's (`.gitignore`), and the
  browser keeps its own. What makes a mix a mix stays where
  `config/desk.yaml` has it or near: the trims, the glue, the outside
  sound's levels and switches, the tape's and the room's strips are kept;
  faders move 5 dB down to 3 up; the bass strips keep their high-pass and
  mostly their dry sends. Everything else is thrown across its range, and
  each experiment that rests at 0 is shut 45 times in 100, so that a deal
  is a different handful of them and not all of them at half. The rules
  are over `deal_dial` in `controller.rs` (`dealDial` in `desk.scd`).
  Twelve deals in the browser engine all stayed under the limiter's
  ceiling and none was silent; `tests/random.rs` holds eight to that.
- **Presets.** A preset is every saved dial, one file in
  `config/presets/<name>.yaml`. The engine saves and loads them
  (`/sd/preset/save name`, `/sd/preset/load name`), remembers which is
  loaded (`state/preset.txt`) and says whether a dial has moved since.
  Loading sets every dial as a hand would, a dial the file does not name
  goes to its built-in value, and "Back to the preset as saved" (it was
  "Reset every dial") returns there. `e1` is Eli's own; `config/desk.yaml`
  is what a fresh engine starts from and holds the same. Names are
  lower-case letters, digits, spaces, `-` and `_`, 24 at most.
  **The list is by genre** (2026-12-28): Roots dub, Deep dub and dub
  techno, House and garage, Techno, Psytrance, Jungle and drum & bass,
  Dubstep and grime, Dancehall, then Yours for any name the pages do not know (a
  save of his own, `random`). Which preset is in which genre is `GENRES`
  in both pages (`panel/static/index.html`, `web/app/index.html`): a new
  preset in the repository is added there, in both. The station's two
  pickers have the same headings. **`e1` is in no list** (his word, the
  same day): the file stays, because a fresh engine and a new visitor to
  the browser version start on it and the tests play it, and where it is
  loaded the pages call it "the starting tuning". It cannot be saved over
  or deleted from a page.
  Under the save buttons a folded list, **What has changed since it was
  saved**, names every dial a save would now write differently, with the
  saved value and the present one (`/sd/preset/changes`; the page asks
  while the list is open). A dial the conductor is playing counts as where
  the hand left it, and the tempo and the echo's time, which are the
  riddim's, are left out. While the band plays, loading a preset leaves
  the tempo dial on the riddim's tempo and not on the one the preset was
  saved under: the spoken lines' pulse and a recording's stutter go by it.
- **Now playing** says the bar, the riddim, the tempo and the seed, and
  under that, while the band plays: how far in and how long to go, the
  bar of the eight, what the conductor is doing and its three variables,
  which strips are cut or thrown, the echo's time and feedback, the
  sweep and a frozen cloud. One line is the engine's own, sent at each
  bar that differs (`/sd/now`): who is sitting out, triplet bars, a ninth
  or an eleventh in the chord, the length of the acid sequence, a squelch
  burst, the bass returning, the airlock.
- **A riddim that takes over in the middle of things** (a preset was
  loaded, a dial re-dealt the day, the clock was moved) cancels the
  conductor's moves that were already on their way for the old one, and
  the new riddim's first step sets every control the conductor plays.
  Otherwise an old move could land after a new one and leave a freeze, a
  runaway or the sweep open with nothing to close it (heard on the phone,
  2026-12-27: a beat repeating until the page was loaded again).
- **A spinner on what was pressed, while the phone catches up.** The
  stream is sent as it is made, so the time the browser spends filling its
  buffer before it plays is how far behind the phone stays: the page
  measures that (and adds any stall) and shows a spinner on a pressed
  button or a moved fader for that long. With the phone's sound off there
  is none. Start and Stop take one press and then wait that long: a second
  press to "make it stop" used to start it again.
- **After a recording the stream is connected again.** The microphone
  takes the phone's sound and iOS does not give it back.

**As built since, for the bonus list:** the Listen tab opens with one
**Start / Stop** button for the whole machine. Start is the band with the
conductor on. Stop takes down the band, the tape and the room tone. The services stay up. A **From outside** section has the
record button, the headlines and the lean (section 16). The page has a
web app manifest and icons, for Add to Home Screen.

**Output**

- Three-way switch: **speakers**, **phone only**, **both**, plus silence.
  The stream itself is always live. The switch turns the engine's speaker
  path on or off and starts or stops the page's own player.
- A **yield** switch: fade the speakers out while another app is playing
  ([section 3](#sharing-the-system-with-the-home-theater)).
- The main volume, shown and not changeable from the phone. The engine has
  no volume of its own.
- The engine always starts with nothing playing.
- An audio player for the stream.

**Stream**

- Compressed audio over HTTP (**AAC or MP3**, for reliable screen-locked
  background playback across iOS and Android), played by the page. Expect a
  delay of a few seconds between turning a dial and hearing it.
- **Control split:** live hand-dubbing happens in the room on the speakers
  (where WebSocket → OSC is instant). Phone-only listening is for monitoring,
  slow bias tweaks, and marking.
- A level meter split into bands, including the sub band. A phone cannot
  reproduce 35 Hz, so the meter is how you see what the sub would be doing.

**Limit worth stating:** bass weight can only be judged on the sub. The phone
is good for judging the desk, the effects, the patterns and the pacing.

**Conductor and riddim**

- Bias dials for density, wetness and tension.
- Current riddim: seed, key, tempo, skeleton, bar, version.
- Hold (stay on this riddim) and skip. Both are local overrides.

**Feedback log**

- A **mark** button with 1-tap quick tags ("this is it", "boomy", "muddy",
  "thin", "repetitive", "harsh") and an optional free-text note.
- Each mark saves a self-contained record to a log file in the repo:
  timestamp, git commit hash, active preset, the **full resolved riddim
  record** (seed, key, tempo, skeleton, patterns, bar, version), and every
  desk and conductor parameter value — so marked moments remain reproducible
  even after calibration or generator changes.
- The engine keeps a rolling **20 to 30 second ring buffer** of live output
  and dumps it to a local gitignored `renders/` folder on every mark, so
  spectral and loudness analysis can inspect the exact audio heard (including
  non-reproducible echo tails).
- This is the main iteration loop. Agents cannot hear the output, so the
  marks and clips are how Eli's ears reach the code. Any marked moment can
  also be re-rendered offline after a change.

**Presets**

- All tunable values live in plain text files in the repo, so a good tuning
  is a commit.

### The board

The whole machine as one view: a desk drawn in CSS and SVG that covers
the page, and on a phone a list of the same parts ("The one view",
below). It is the same page and so the same engine, in both versions.
It was first a view for a desktop screen that opened from a BOARD button
or at `/board` and shut with Esc. On the SuperCollider panel `/board` can stay
open on a monitor while the phone drives.

- **What is on it.** Every strip with its three sends, high-pass, throw
  lamps, pre-fader lamp, cut lamp and fader; every dial and switch of the
  Dials, Outside and Desk tabs as a knob or a lamp in a module of its
  group; the echo, spring, chamber, bus and room units; the presets by
  genre; three needle meters (output, after the limiter, sub), the gain
  reduction, the gate, and the conductor's density, wetness, tension,
  version and bar of eight. Two screens carry the text: one has what the
  bar at the bottom of the page says, the other the preset and "hands on
  the desk", the last controls that moved and where to.
- **It follows and it plays.** A control moves when the engine moves it
  and glows for a moment. Drag a knob or a fader up and down (Shift for a
  fine hand); press a lamp to turn a switch over; hold a throw or the
  runaway. Start, Hold, Skip, Mark, Conductor, Give back, Build & drop,
  Strike the spring, a button for each visitor, Say one now (a headline
  at once, in the Headlines module, and a piece of a recording at once,
  in Your voice; each dim while there is none) and the presets are
  buttons. **Bass style** is a module of its own beside Bass: a key for
  each of the bass's styles, the page's Bass buttons, with the one
  playing lit and what each is in the label by the pointer (it was one
  stepped knob among the bass's dials, named by its value, and Eli did
  not find it: 2026-12-29). A label by the pointer names the control and gives its value,
  and follows the value while it is dragged. A double click, or two
  taps of a finger that do not move it inside four tenths of a second
  (a finger gets no double click from a control it can drag), puts a knob
  or a fader back to what the loaded preset has (it asks the engine for
  the list of changes, so a change past the engine's first 80 is not
  found). A control the conductor was playing that a hand has taken gets
  a white dot until Give back.
- **The kinds of dial** (2026-12-29). Each engine has one list of the
  dials that move the timetable (Slower, Faster, Tempo pin, House tempo,
  Shorter songs, Gap: the music jumps to another riddim) and one of those
  that write the riddim (what is played: the pattern changes as it
  plays); every other dial is sound, or what the conductor does with it
  (`kindTime` and `kindRiddim` in `engine/desk.scd`, `KIND_TIME` and
  `KIND_RIDDIM` in `params.rs`; the page is told in `kinds`). On the
  page the first two have a bar of colour down the left (red, purple),
  with a line at the top of Dials saying which is which, and inside a
  group the timetable's dials come first, then the riddim's, then sound.
  On the board their names are in those colours, in the same order
  inside a module, with a legend under the name plate. The conductor
  wanders only on dials of sound, and a test says so.
- **The tempo.** Tempo & form begins with the tempo as heard and three
  keys: a BPM down, a BPM up, and Pin, which pins the tempo playing or
  lets it go. They move the Tempo pin (`x_tempo_pin`), so each press
  deals the day again and the music jumps to another riddim. The same on
  the board, in the Tempo & form module.
- **A voice that is sounding.** "Say one now" in Your voice and in
  Headlines, and the name of that strip, are lit while the conductor
  names a recording or a headline, or while that strip's meter is over
  -70 dB (the recordings sit low), which is how one asked for by hand is seen.
- **What moves by itself.** A meter beside every fader shows what that
  strip is putting on the desk, after its fader and its mute. Sixteen
  lamps count the steps of the bar. A visitor's button is lit while the
  conductor says it is playing, and Build & drop through a build. The
  second screen ends in a picture of the sound: in the browser version
  the spectrum of the output from 25 Hz to 16 kHz, the octaves under 160
  Hz in amber and given more of the width than their share; on the
  panel, which has no sound of its own to look at, the output's level
  and the sub's over the last half minute.
- **What the engines say for it.** The `meter` message carries, after its
  six numbers, a peak for each strip in the desk's order (the page's own
  meters read only the six). SuperCollider: each strip writes its level
  to a control bus (`desk.scd`), which `main.scd` reads with the meters.
  Browser: the engine keeps the loudest sample each strip added to the
  desk's bus (`dsp/engine.rs`). `cond` carries `hands`, the names of the
  controls in the hand, with commas between; the dot is drawn from that,
  so a hand on the phone is seen too. (With an engine from before, which
  only says how many, the board guesses: the controls touched last when
  the number goes up.) The steps of the bar are counted on the page from
  when the bar's message arrives, so they are near enough beside the
  speakers and not exact. The spectrum is an `AnalyserNode` beside the
  output (`SD.analyser()` in `bridge.js`), made when the board first
  asks, and it changes nothing that is heard.
- **It fits.** The desk is laid out 1080 high and as wide as the window's
  shape asks, then scaled as one piece; the knobs in each region are the
  largest with which every module fits.
- **How it is made.** One file, `panel/static/board.js`, loaded by both
  pages (the web build copies it and makes `board.html`; the panel serves
  `/board` and `/board.js`). It wraps the page's `ctl()`, `toggle()` and
  `build()`, so it learns every control the page makes, with its name,
  range and group: a dial added to the page is on the board with nothing
  done here. A group the board does not know goes into a module called
  More, but for the ones it leaves off on purpose (`LEFT_OFF`: the day's
  lean on the keys, which Eli did not want on the board). The bass's
  styles come from the page too (`BASS_STYLES`). It sets a parameter through the page's `P()` and redraws through
  the page's `reg()`.
- **Not on it:** the day's lean (The day), saving a preset under a new
  name and deleting one, choosing the station's two presets, and
  Calibrate, which stays behind its lock on the page.
- **On it from the SuperCollider panel only** (2026-12-29): the engine's
  lamp is the page's power button, and OUTPUT is the page's output
  buttons as one selector. The selector answers a press and nothing
  else: a key or the wheel over it while it has the focus chooses
  nothing, so that a stray key cannot put the band on the speakers.
  TIPS switches the labels by the hand on and off, and is remembered in
  the browser.
- **The gloss of 2026-12-30** (his ask: more intuitive, and working
  better). What the bullets above say still holds but where this one
  says otherwise.
  - **A closer look.** A module's title, a strip's name, or the other
    button on any control opens that module or strip over the desk at a
    size to read: every dial with its whole name, its value as it moves
    and what it does (the page's own words), the bass's styles with what
    each is, a strip with a tall fader, its meter and its throws by
    name. They are the same controls on the same parameters. The arrows
    go to the next, Esc shuts it.
  - **Find.** `/` (or Ctrl F, or the FIND key) and a few letters: every
    control whose name or description has them stays lit, with the keys
    and presets that match, and the rest goes dim. Enter looks closer at
    the first. Esc shuts it, and so does the key at the bar's end (ESC
    on the desk, CLOSE on a phone, which has no Esc).
  - **Keys.** Space is Start and Stop; H hold, N next (skip), M mark, C
    the conductor, G give back, B build and drop, A the preset before,
    T tips. With the pointer on a control the up and down arrows step it
    (Shift fine), Backspace puts it as the preset has it, Enter looks
    closer. `?` (or HELP) is a card with how to play the board, how to
    read it and every key.
  - **The wheel** over a knob or a fader moves it a hundredth of its
    turn a notch (Shift a fifth of that). Not a dial of the timetable: a
    stray wheel there would send the music to another riddim.
  - **What is off is dim.** A dial at the bottom of its turn and a switch
    that is off are drawn dim, so what the preset uses stands out. A dial
    that chooses between things ("Which break", "Chorus is") is never
    dim. A strip that is cut is dimmed whole, its name in red.
  - **The arcs are right.** A knob was lit from nought wherever its range
    crossed nought, so a send at "off" showed most of an arc (its range
    is -60 to +6 dB). Now it is lit from the middle only where the range
    is the same both ways (a lean, a shift), from the top where nought
    is the top, and from the bottom otherwise.
  - **The first screen** is the name of what is playing with the tempo
    large beside it, a line of where the track is, and then the page's
    "Now playing" a fact to a line (THIS TRACK, THIS BAR, CONDUCTOR,
    DOING NOW, CUT, THROWN, SPACE). The bar of this eight and the
    sixteen steps run along its bottom, over the track's progress. The
    second screen's list is LAST MOVED.
  - **The screens' type is one size, 9 px, and stays there** (Eli,
    2026-12-30: the text "keeps moving as it adjusts sizes"; it had
    been shrunk from 12 px to fit whatever was on the screen). The
    first screen's lines wrap; at a 16:9 window all of it is in the
    glass, and on a narrower one what is over is cut at the bottom. The
    second screen's lines are one line each and a long one ends in
    dots.
  - **The meters** have a reading in dB under each needle; OUT says
    SPEAKERS OFF and dims when the speakers are switched off (it is
    after that switch); the conductor's band, wet and tension are bars
    with numbers, the third of the riddim is TIGHT, DUBBY or DEEP.
  - **The modules are in bays**, a colour each, named along the bottom:
    the riddim (tempo and form, bass, bass style, chords, drums, the
    break), the show (conductor, builds and drops, story, visitors),
    the sound (tone, space, phaser), from outside, and the desk (the
    rack). The colours no longer go round by turn.
  - **The strips** have a name over each run (BAND, VISITORS, OUTSIDE,
    TAPE, RETURNS), a scale in dB beside the faders, a line across each
    slot at 0 dB, and throw keys large enough to hit.
  - **In your hands** is a white ring round the control and **leaning on
    this track** an amber one (they were dots). The legend is along the
    bottom of the desk with the bays, and says the rest too (just
    moved, at nothing, the two kinds of dial).
    Resting the pointer on a mark of the legend dims everything it
    does not mark: a bay's name leaves its modules lit and ringed in
    its colour (the desk's are the rack and the strips), and the others
    leave the controls that are of that kind or in that state.
  - **New on it:** Echo time, a module of keys beside the Tape echo
    (1/4, 1/8 dot and the rest at the tempo playing, the one the echo is
    at lit; Tap, ÷2 and ×2 for the tempo they count from); the tape's
    deck when a tape is loaded (its place, Play, Rewind); and on the
    presets' plate A/B, RANDOM, SAVE and STATION, each the page's own
    button pressed from here.
  - **How.** Two sets of controls can be up, the desk's and the closer
    look's; a control joins the one being built and the closer look
    takes its own away when it shuts (`bind`, `release`, `live` in
    `board.js`). `web/test/browser.mjs` opens a module and a strip,
    searches, and presses the keys.
- **The one view** (2026-12-30, his word: "make it 1 view only"). The
  board is up from the moment the page loads, on every screen, in both
  versions; Esc no longer shuts it. `?panel` in the address leaves the
  old page as it was, with a BOARD button in its header: that is the
  way back if the board is ever broken.
  - **On a phone** (a window under 900 wide, or an upright one) the top
    is the same: the first screen, the name plate with the engine's lamp
    and the output, the transport, the meters. Under it is a list in
    place of the desk: Find, Presets, every module under its bay with
    how many of its dials are up, every strip as a tile with its meter
    (red when cut), and More. A row or a tile opens its closer look full
    screen, one dial to a line, with CLOSE and the arrows at the top.
    The presets' plate opens full screen the same way. There is no
    label by the thumb; the value shows while a knob is dragged.
  - **The first screen's name is one line** (his ask, 2026-12-30): at
    1.28 of the screen's type where it was 1.5, brought down by
    `fitTitle` to no less than six tenths of that where a long name
    would not fit, and ending in dots past that; it is fitted when the
    name or the screen's width changes, not while a riddim plays. The
    facts under it are a notch smaller (0.93). At 1280x800 a name of 53
    letters fits at the smallest size and five lines of facts are whole.
  - **Sheets.** What the board does not draw is the page's own: LISTEN
    (output, the kitchen, the engine's power, saving and deleting
    presets, a mark with tags and a note), OUTSIDE (recording, the
    recordings, the headlines) and STATION (its two presets, the length
    of the turn and its switch: a panel of its own since 2026-12-30, his
    ask, and no longer in Listen). Calibrate has no key: it is a line at
    the bottom of the Listen sheet ("im calibrated"). On the old page
    (`?panel`) the station is a pane of More, beside Calibrate. Each is
    that part of the page itself, moved into a sheet over the board
    while it is up and put back when it shuts (`sheetOpen` in
    `board.js`), so its buttons are the page's. Keys on the name plate
    on a desk, rows under More on a phone.
  - The page's Dials and Desk tabs and its Dub pads are no longer shown
    anywhere but under `?panel`. They are still built, because the board
    learns its controls from them.
  What comes next is in [`docs/BOARD_NEXT.md`](docs/BOARD_NEXT.md).

## 10a. The A/B page

`/ab` on the panel (tailnet only, as the panel is) is a queue of
questions for Eli's ear. Each has two to four clips of the same bars
that differ in the dial asked about, always labelled with what each is.
The clips start together and loop, so switching between them is in
place; they play in the browser of the device the page is open on, not
through the engine. An answer is one of the question's choices and, if
he likes, a line of text. A question may be left for later, and a note
that belongs to no question can be sent from the foot of the page.

`scripts/ab.py` makes a question: it renders each clip offline with
`spacedub-cli render` (the Rust engine, no audio device), two bars
before the clip so the echo and the rooms are full, brings the clips to
the same loudness by turning the louder ones down (unless level is the
question), measures how far each is from the first, and refuses a
question whose clips are the same. The page asks the panel for the
queue every four seconds, so a question shows as soon as it is made:
nothing is pushed. Answers are appended to `ab/answers.jsonl`, and
`scripts/ab.py wait` returns when there are new ones, so an agent can
answer with the next question while he listens. A question can set any
dial anywhere: it need not be a preset as it stands. What the answers
add up to is in `ab/THESES.md`; presets change when a session ends.

## 11. Offline rendering

As built: `scripts/render.py` renders any moment from the private
development engine, **in real time**, with a spectrogram and loudness
figures. Faster than real time needs the engine rebuilt for SuperCollider's
offline mode. Marks (section 10) save the last 30 seconds as heard.

A command renders any time range to an audio file faster than real time,
with a spectrogram and loudness figures. Uses:

- reviewing a 30-minute stretch without waiting 30 minutes
- comparing against a reference track at matched loudness
- re-rendering a marked moment after a change

## 12. References

For calibrating tempo, bass register, spectrum and how much is going on, not
for copying.

- Rhythm & Sound: "King in My Empire", "Carrier", "Mango Drive", "Smile"
- Ghost Dubs: *Damaged*
- Scientist: *Scientist Meets the Space Invaders*, for the echo and spring
- Creation Rebel: *Starship Africa*

Eli supplies the audio files for any of these that get analysed or run
through the desk. They stay out of the repo.

## 13. Milestones

Each one ends with something Eli listens to and a yes or no.

| # | Build | Done when |
| --- | --- | --- |
| 0 | **Plumbing.** Install, headless 4-channel engine (hardware sink + phone tap), watchdog, panel with output switch/volume/yield, HTTP stream to phone, safety-locked calibration page (including mid-band check and system-volume check) | A test tone plays on the sub and on the phone, switchable from the phone, the calibration file is filled in, and a film still sounds right with the engine running and yielding |
| 1 | **Desk and effects.** Strips, SC tape echo, Faust spring, chamber, master safety bus, room tone, Dub/Desk tabs. Tuned with a real record (stereo or 4 local `demucs` stems) on tape in, played by hand from the phone on the speakers | Dubbing a record by hand from the phone on the speakers sounds like dub |
| 2 | **First riddim.** Voices 1 to 8, one hand-written riddim | The riddim alone, played dry and full, is worth nodding to on the sub |
| 3 | **Conductor.** Gesture script over the one riddim, marks, offline render | Thirty minutes of one riddim, desk only, that Eli would leave on |
| 4 | **Generator and clock.** Riddims from seeds, day schedule, seek on start, wash-out transitions | It runs for a day, survives a restart mid-riddim, and no riddim is a dud |
| 5 | **The rest.** Voices 9 to 13, versions, recuts, time of day | Left on all day, by choice |

Milestone 3 is the real test of the idea. If one riddim through the desk does
not hold up for half an hour, nothing after it will fix that.

## 14. Repo layout

```
brief.md            original exchange and critique
spec.md             this file
engine/             SuperCollider: main (safety bus), desk, band, riddim,
                    clock, seq, conductor
dsp/                Faust sources and their SuperCollider class files
panel/              Python: panel server, stream relay, the web page
config/             safety.yaml (limits), system.yaml (names, ports),
                    calibration.yaml (results), desk.yaml (saved tuning),
                    local.yaml (this machine's sources, gitignored;
                    local.example.yaml shows the keys), dials.tsv
                    (every dial), riddims.tsv (the classic basslines)
recordings/         phone recordings (gitignored)
state/              the day's latched lean (gitignored)
reference/          records for tape in (gitignored)
marks/              feedback log
ab/                 the A/B page's questions, his answers, and THESES.md
renders/            offline renders and mark audio clips (gitignored)
scripts/            launchers, link.sh, serve-https.sh, check-safety.py,
                    render.py, dev-capture.py, prepare-tape.sh, build-dsp.sh,
                    systemd units
web/                the browser version: a Rust workspace (the engine again,
                    portable), the page, and their tests. See section 17
                    and web/README.md
docs/               the plans the batches were built from and the reviews
                    (WASM_PLAN, CONTEMPORARY_SOUNDS, BUILDS_AND_DROPS_SPEC,
                    JUNGLE_DNB_PLAN, STORY_PLAN, NEXT_STEPS, BUGS, REVIEW,
                    MUSICALITY_AND_PARITY_REVIEW, ANSWERS) and LISTENING.md.
                    A comment that names one of these files means the one
                    in docs/
```

## 15. Open items

- **Does the amp filter suit films?** Not answered: the hardware knobs were
  left as they were at milestone 0, so nothing changed for films. Yield was
  confirmed with Spotify playing.
- **The sub amp has a 150 Hz low-pass** (found 2026-12-26). To confirm:
  is it switched in, and do the 200 and 400 Hz tones still come out of the
  sub with it in? If not, the crossover question below is closed.
- **The sub does bleed mids.** At milestone 0 Eli could hear the 200 and
  400 Hz tones coming from the sub. Not urgent, but a crossover is wanted
  eventually. He likes the idea of a dedicated sub output from the surround
  jacks; the inline low-pass in front of the RPA9 is the option that leaves
  the desktop's audio profile alone. To decide once there is music to judge
  it with.
- **Low-latency phone mode.** HTTP stream (AAC/MP3) is chosen for version one
  so background playback works cleanly; live hand-dubbing happens on the
  speakers. A WebRTC/WebAudio low-latency mode is deferred unless quiet-house
  live dubbing on headphones becomes a priority.
- **Tempo range and the exact voice list** are starting points and expected
  to change at milestones 2 and 3.

## 16. From outside

Eli's bonus list of 2026-12-26, as built. His words: "make the control
panel permanent on the server, start/stop, button to record audio that
gets auto mixed in subtly, other random inputs same as what my personal
website uses, some library news inputs that get vocoded in". The first two
are in sections 4 and 10. The other three are here. `docs/ANSWERS.md` has what
each was taken to mean.

Three rules hold for all of it (`panel/outside.py`):

- **The machine plays the same with the network down.** A failed fetch, a
  missing file or a missing `config/local.yaml` means no lean, no
  recordings or no headlines, and nothing else.
- **Nothing private goes in the repo.** Where to fetch from is in
  `config/local.yaml`. Recordings are in `recordings/`. Both are ignored.
- **Each has a switch** on the Listen tab, saved with the desk's tuning.

### Outside inputs: the lean

The panel reads the two small public JSON objects that Eli's website
reads, at most hourly, and turns them into a few numbers. Only the numbers
go to the engine. They lean the day; the clock still drives it.

| From | Becomes | Size |
| --- | --- | --- |
| The two colours | A lean on the day's keys: warm colours lean dorian, light ones lean to the higher roots | Mode chance 10% to 60%; roots skewed, never outside D1 to A1 |
| Solar made in the last hour, against the most seen in an hour | Sun out: more density, less wetness | up to about +0.09 and -0.08 |
| The three daily series, each placed in its own last 100 days | Moved more: tension. Practised more: wetness. Rested more: density | ±0.06 each |
| The four quota percentages, averaged | More used: tension | about -0.03 to +0.07 |

- The pushes are added to density, wetness and tension exactly as the
  bias dials are, and are clipped to ±0.2 in total.
- **A script takes the lean as it stood when it was written** and keeps
  it, so an hourly change never rewrites a riddim that is playing.
- **The daily object is taken once per engine day** (4:00 to 4:00) and
  kept in `state/`, so a day keeps its keys even though the object
  changes late in the evening. A riddim's seed, tempo, length and patterns
  never depend on the lean: only its root and mode do, so the day's
  timetable is the clock's alone. Without a reading the keys are the
  seed's, as before.
- A blank reading is no reading, never a zero.
- The one line of text in the daily object is not read at all.
- Which way each input pushes is a guess. Eli's ears decide.

### Outside sound: recordings

- **Record** on the Listen tab: tap, speak for up to ten seconds, tap. It
  needs the HTTPS address. The panel makes the upload a mono 48 kHz file
  at an even level in `recordings/`.
- They are kept until Eli deletes them (2026-12-29, his ask: they used to
  go after a day, and he lost ones he liked). Under Record is a list of
  them, newest first, each with when it was taken, how long it is, a key
  that plays that one now (2026-12-29, his ask: a slice of it into the
  echo, as "Play one now" does with one it picks; `/sd/mic/play` with a
  second number, the recording's place in the list) and a key that
  deletes that one; "Forget them all" deletes every one. The
  engine holds the newest 16 (12 in the browser version, where each is
  copied to the sound thread); an older one is kept and listed as "not
  in play" until newer ones are deleted.
- They play on the `mic` strip, which starts as nearly all sends: the
  fader is at -32 dB and the sends to the echo and the chamber are taken
  before it. Measured, a piece's echo sits about 10 dB under the band.
- **The conductor plays a piece of one now and then**: a slice of 1.5 to
  4 seconds, about once every minute and a half, more often when wet. A new
  recording is played once straight away so that it can be heard to have
  arrived.
- They go wherever the mix goes: the speakers, the phone stream, and the
  clip a Mark saves. Eli's call, 2026-12-26.

### Outside sound: headlines

- Hourly, the panel asks Eli's library tool for the day's articles and
  podcast episodes, takes the **titles** only (never books), picks eight,
  and has Kokoro speak them (`panel/news_tts.py`, a child process, on the
  CPU, nothing leaves the machine).
- The spoken lines are files in the runtime directory, which is memory.
  **The text is never logged, stored or put in the repo**, and is given to
  nothing but the speech synthesizer: it was written by strangers.
- The engine plays a line through an 18-band channel vocoder (`\sdNews`
  in `engine/desk.scd`) whose carrier is the riddim's current chord in
  saws, with a little noise for the consonants. The speech only opens and
  closes the bands, so what is heard is the chord talking. It plays on the
  `news` strip, with sends to the echo and the chamber.
- **The conductor says one every two or three minutes.**
- **MC mode & voice variety** (Outside tab, built 2026-12-27; all four off at 0 so existing scripts and playback are unchanged):
  - `x_mc` (**MC mode**): vocoded headlines ride the riddim frequently (cooldown down to 4 bars at full), with call-and-response double chops and automatic `news.throw_echo` dub throws on the tail.
  - `x_news_vary` (**Vocoder variety**): slices phrases from inside headlines, varies speech cadence (`0.75×` to `1.32×`, occasional reverse), shifts the carrier chord down/up an octave and varies breathiness (`0.15` to `0.85`), varies pulse subdivisions (`0.5×`, `1×`, `1.33×`, `2×`), and pans across stereo.
  - `x_mic_more` (**More of your voice**): weaves recording slices in down to every 4 bars, with `mic.throw_echo` / `mic.throw_spring` throws.
  - `x_mic_vary` (**Voice variety**): wide tape pitch ratios (`0.5×` to `2.0×`, including pitched-up fourths/fifths/octaves), short vocal chops (`0.35–1.2 s`), tempo-synced 2–4 hit rhythmic stutters, radio/megaphone bandpass (`1150 Hz`) or dark underwater low-pass (`850 Hz`) tone colour, and stereo panning.
- **The vocoder's own colours** (Outside tab, built 2026-12-28; Eli: "a
  little more variety"). `x_news_vary` changes what goes into the vocoder
  and where it sits; these change the instrument. All six rest at 0, where
  every line is as it was. The first four and the last are a share of the
  lines, drawn for each line apart from the other dials' draws; the
  ensemble is an amount.

  | Control | Key | What it does |
  |---|---|---|
  | Mouth size | `x_news_formant` | That share of the lines are heard through bands moved against the ones the speech is read in: by up to 0.72 or 0.82 (a giant), 1.2 or 1.38 (a child) at 100%, less far below. |
  | Smear or clip | `x_news_smear` | 85% of the dial: seven of those lines in ten have slow bands (12 ms up, 90 to 350 ms down: the words blur into a choir pad), three have fast ones (1 ms, 8 ms: clipped). As first built: 4 ms and 30 ms. |
  | Monotone or whisper | `x_news_carrier` | Six of those lines in ten are said on the chord's lowest note alone, in octaves (the robot); four have no note at all, only noise. |
  | Held vowels | `x_news_freeze` | 70% of the dial: each band keeps the loudest it has been since the last eighth (six in ten) or sixteenth, so the line moves in held vowels. And 60% of the dial, drawn apart: the line ends on a held chord, a beat or two long, the bands where the last 0.3 s of speech left them, falling to 30%. |
  | Ensemble | `x_news_ensemble` | Three delays of 12 ms, each moving 3 ms at 0.63 Hz and a little at 5.9 Hz, a third of a turn apart, left and right: a string machine's chorus. The amount, on every line. |
  | Other speakers | `x_news_voices` | That share of the lines are the same line by a second speaker. The panel has Kokoro say each line twice, the second time by one of eight voices in turn (`news_voices` in `config/local.yaml` names others); the browser has eSpeak say it again higher or lower, faster or slower. Takes effect at the next hourly batch after a panel restart. |

  Measured in the browser engine (`tests/vocoder.rs`, a synthetic line):
  against the plain line's -27.2 dB, a big mouth -27.1 and a small -28.7,
  slow bands -23.1, fast -27.5, a whisper -28.1, held vowels -26.2, the
  ensemble -28.0; the held chord is 2.6 dB over the line's own level in
  its first half. The whisper's noise and the held levels were set by
  these figures. On the dev SuperCollider engine the same line with
  Mouth size, Smear, Monotone or whisper and Other speakers up came out
  within 3.5 dB of plain, and the held chords ended when they should. Five presets use them:
  `mc session` (all of them), `dark dancehall` (mouths, robots, two
  speakers), `ghost room` (choir, whispers, held chords, ensemble),
  `on-u live` (stutters, two speakers) and `ukg bounce` (mouths, held
  sixteenths, ensemble).

### What these do to the clock

Section 9 says the composition is a function of the time. With the lean
switched off, or unreadable, it still is. With it on, the day's keys and
the conductor's three variables also depend on that day's readings; and
which recording or headline plays depends on what the engine holds at
that moment. The riddims' seeds, starts and lengths do not change.

## 17. The browser version

`web/` is the same machine as a web page. Nothing in sections 1 to 16 is
changed by it: the SuperCollider engine, the panel and the stream run as
they did. The two share `config/presets/`, `config/desk.yaml`,
`config/safety.yaml` and `dsp/SdSpring.dsp`, and neither knows about the
other. How to build, serve and test it is in `web/README.md`. It is served
at https://spacedub.elialbert.com by a Cloudflare Worker that a push to
`main` deploys.

**What it is.** One Rust library, `spacedub-core`, holds everything: the
riddim generator, the clock, the sequencer and the conductor (each a port
of the `.scd` file of the same name), the desk's parameters, presets and
station, the fourteen voices, the strips, the echo, the spring, the
chamber, the room tone, the vocoder, tape in, and the master safety bus.
It is compiled to WebAssembly for the page and natively for a command-line
tool. The page is the panel's page with the server taken out.

**It is the same music.** The clock is a function of the time, so a
browser plays the riddim the desktop engine is on, bar for bar, when the
dials agree. The composition is held to the SuperCollider engine by test:
eleven dumps (`/sd/dev/day` and `/sd/dev/dump`, about 4,800 lines: every
riddim of a day, every block of a plan with its bass phrases, every gesture
of a script) must match line for line. The sound is not the same to the
sample (the noise differs, and the limiter below) but was measured against
captures of the SuperCollider engine on 2026-12-26: every voice alone
within 1 dB at clean settings, the band within 0.8 dB in each of five
bands (35-70 Hz, 70-160, 160-1k, 1-8k, 8-20k), the conducted mix within
1.5 dB, and the visitors with their effects within 0.1 dB overall.
**Nobody has listened to it yet.**

**Two threads.** The sound engine runs in the browser's audio thread (an
AudioWorklet) in blocks of 64 samples, as scsynth does. The controller
(clock, sequencer, conductor, dials) runs in a worker, about 150 ms ahead,
and sends the engine events stamped with the audio frame they are for:
SuperCollider's timestamped bundles. Notes land on their sample whatever
the page is doing. The engine reports its frame fifty times a second and
each report is the controller's tick.

**Protecting whatever it plays through.** The safety bus is the same
chain with the same numbers (section 5), which are constants in
`web/crates/spacedub-core/src/safety.rs` and are checked against
`config/safety.yaml` by a test: change the YAML and the test fails until
the constant is changed too. `tests/safety.rs` is `check-safety.py` run
offline at 44.1, 48 and 96 kHz. One difference, on the safe side: the
limiter holds the signal two 5 ms windows instead of one, so its gain has
arrived before a sudden peak does, and nothing passes -1 dBFS. (The
SuperCollider limiter lets a little of a sudden peak through.) The
watchdog is kept: if the controller stops, the output closes in two
seconds. The page's volume slider goes down from the ceiling and never up.

**What differs from the desktop.**

| | Desktop | Browser |
| --- | --- | --- |
| Where the sound is made | The computer, for the speakers and the phone stream | The device the page is open on |
| Phone | An MP3 stream, 3 to 12 s behind | Made on the phone: no delay, but see the lock screen below |
| Speakers / Phone only / Kitchen only, Yield, main volume | Yes | None: one output, and a volume for the page |
| Dials, presets, station | Files in `config/` and `state/` | This browser (`localStorage`); presets go to and from files |
| Marks | `marks/marks.jsonl` and `renders/` | This browser; the clip and the records are saved as files from the Listen tab |
| Tape in | `reference/tape/` | A file picker: one file, or four stems |
| Your voice | Sent to the computer | Stays on the device (the newest twelve play; kept until deleted). **Bring in files** (2027-01-01) takes audio files chosen on the device as recordings: each made one channel, cut at ten seconds and levelled as a take is, dated by a panel recording's name where it has one, kept once however often it is brought in. The site is public, so the house's recordings never go by way of it or the repo: they are put on the device by hand |
| The lean | The panel fetches two addresses | The page fetches them: each must allow it (CORS) |
| Headlines | The library tool and Kokoro | Lines typed in, and lines fetched from an address (plain text, a feed's titles, the sentences in any JSON, or `@name` for a Bluesky account's posts), spoken by eSpeak in the page. A browser that has been told nothing reads Eli's public daily file, for the lean and for the lines |
| Strips | 24, or 21 with one tape file | Always 25: `tape` and the four stems |
| Rendering | Real time | `spacedub-cli render`: 13 times real time |

The headlines' voice is rougher than Kokoro's. Only its loudness in
eighteen bands is ever heard.

**Locked screens.** iOS suspends a page's sound when the phone locks or
another app comes forward. The Listen tab's switch that routes the sound
through the media player keeps it playing (Eli's iPhone, from the home
screen, 2026-12-27), and is on unless switched off in that browser.

**Not known yet.** What the engine costs on a phone. On this desktop it
takes 8% to 15% of the audio thread, by preset.

