# spacedub — spec

Written 2026-12-26. Status: agreed direction, nothing built yet. The reasoning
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
- Everything in the output is synthesized. No recorded samples in version one.
- The composition is a function of the wall clock, so starting the machine
  joins a broadcast that has in effect always been playing.
- Eli can listen and turn dials from his phone over Tailscale, with the
  speakers silent.

### Not in version one

- Recorded samples in the output. Eli's position is "limited, or no to start".
  The desk gets a spare input channel so this can be revisited
  ([section 5](#5-the-desk)).
- Streaming to the rest of the house.
- A dedicated subwoofer output channel. The desktop has one stereo analog out.
- Any GUI on the desktop itself. The phone panel is the only interface.

## 2. Decisions so far

| Question | Decision |
| --- | --- |
| Style axis | Lean Rhythm & Sound. Start with roots structure (full riddim, skank, one-drop) and adjust by ear. |
| Samples | None in the output to start. Real records allowed as development input. |
| Voices | Yes, synthesized. |
| Playback | Desktop only, through the big sub. |
| Remote | Phone listening and a control panel, private to the tailnet. |
| Clock-driven composition | Yes, from the start. |
| Synthesis engine | SuperCollider, with Faust for the echo and spring. |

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
       -> Rockville RPA9 power amp, bridged, volume dial, no crossover
            -> big passive subwoofer, ported, make unknown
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
- **A subsonic filter around 25 Hz and a limiter sit on the output** to
  protect the sub and the headroom. The exact filter frequency comes out of
  calibration.

### The sub gets a full-range signal

Neither the preamp nor the RPA9 has a low-pass, so mids and highs reach the
sub. Decided 2026-12-26: **start with it as it is and listen.**

- The engine keeps its own output above the bass range clean, and the sub's
  natural roll-off does the rest.
- If the bass turns out muddy or the sub is easy to locate by ear, the next
  things to try, in order:
  1. A dedicated subwoofer output from the desktop's surround jacks,
     low-passed in software. Best result, but it changes the desktop's audio
     profile and cabling, so it touches the home theater.
  2. A hardware low-pass box in front of the RPA9.

### Protecting the sub

The sub's specs are unknown, the amp is bridged, and it has no limiter.
Sustained low sine bass is the hardest signal a driver can be given. So:

- **Calibration finds the limits by ear, from quiet upward.** The sweep
  starts at low level. The lowest usable frequency is where output drops
  away or the driver starts to sound strained, and the subsonic filter goes
  just below it.
- **Until calibration is done, the subsonic filter sits at a conservative
  35 Hz** and the limiter ceiling is low.
- **The box is ported.** Below the port's tuning frequency the driver is
  unloaded and can be damaged with little audible warning. Calibration finds
  the tuning by ear and by hand: sweeping down, the air moving at the port
  is strongest at tuning, and below it the port goes quiet while the cone
  visibly moves much more. The subsonic filter is steep and sits at or just
  above that frequency. Nothing the engine plays goes below it.
- **The riddim generator never picks a root below the filter.** The lowest
  bass note is set by this sub, not by taste.
- "Push it hard" is the goal, and it is reached by raising the ceiling in
  steps after calibration, not by starting there.

### Sharing the system with the home theater

The same desktop and speakers are Eli's home theater. That must keep working
exactly as it does now.

- **The engine changes nothing system-wide.** It does not touch the default
  output, the PipeWire sample rate or buffer settings, Easy Effects, or the
  bass boost. It adds one stream of its own and connects it to the hardware.
- **Other apps are unaffected.** Films and everything else keep going through
  Easy Effects and the bass boost as before, and PipeWire mixes the two at
  the hardware.
- **Hardware changes are shared.** The amp's high-pass, the sub dial and the
  preamp knobs affect films too. A high-pass on the mains with the big sub
  carrying the bass is a normal home theater arrangement, but Eli should
  check a film after setting it. If the theater sounds worse, the theater
  wins and the engine adapts in software.
- **Yield.** The engine watches for other apps playing audio and fades its
  speaker output to silence while they do, then fades back after they have
  been quiet for a while. The stream to the phone keeps going. This is on by
  default and can be switched off in the panel.

### Calibration

A page in the control panel, used once at the start and again if the room or
gear changes:

- Sine tones and a slow sweep from 20 to 120 Hz, to find where the sub stops
  being useful and where the room booms.
- Pink noise for setting the sub's level against the speakers.
- The results go in a `calibration` file: lowest usable frequency, problem
  frequencies, preamp and amp settings. The riddim generator reads it when
  choosing keys.

## 4. Architecture

Three processes, each a systemd user service.

| Process | Job | Built with |
| --- | --- | --- |
| **Engine** | All sound and all musical decisions | SuperCollider (`scsynth` + `sclang`), headless |
| **Panel** | Web page with dials, bridge to the engine | Python, one static HTML page, WebSocket to OSC |
| **Stream** | Encodes the engine's output for the phone | ffmpeg reading a PipeWire tap |

- The engine is one language on purpose. Sequencing, the desk and the
  conductor all live in `sclang`.
- The panel talks to the engine over OSC on localhost. The engine works with
  the panel stopped.
- The panel and stream bind to the Tailscale address only. Nothing listens on
  the LAN or the internet.

### To install (Eli runs these, they need sudo)

SuperCollider, sc3-plugins, Faust and the PipeWire JACK shim are not on the
machine yet. The exact `apt` line comes with milestone 0, after checking
which packages Ubuntu 26.04 ships and whether `sclang` runs headless as
packaged.

## 5. The desk

Every voice goes through a channel strip. Each strip has:

- fader and mute
- a sweepable high-pass filter
- three sends: echo, spring, chamber

The returns come back as channels of their own, so the echo can be sent to
the spring, and to itself.

| Effect | Character | Built with |
| --- | --- | --- |
| Tape echo | Filter and saturation inside the feedback loop, feedback rideable past unity, wow and flutter, delay time movable while sounding | Faust |
| Spring | Splashy, can be "struck" as a gesture | Faust |
| Chamber | Long, dark, for the far distance | SuperCollider built-ins or sc3-plugins |
| Phaser | Mainly for hats | SuperCollider |

The master bus: shared saturation, glue compression, mono below about 100 Hz,
subsonic filter, limiter.

One spare strip, **tape in**, accepts external audio. In development it
carries a real reggae record so the effects can be tuned against known
material. It is muted in normal running. It is also where recorded material
would enter if that is ever allowed.

## 6. The band

Thirteen voices, all synthesized. The first eight are needed for the first
riddim. The rest follow.

| # | Voice | Role | Approach |
| --- | --- | --- | --- |
| 1 | Bass | The melody of the track | Sine with light saturation, real fundamentals from the mid 30s Hz, slides and ghost notes |
| 2 | Kick | Weight, kept clear of the bass | Pitch-swept sine, short click |
| 3 | Snare / rim | The one-drop, main echo target | Noise plus tuned resonators |
| 4 | Hat | Pulse | Metallic oscillators and noise, through the phaser |
| 5 | Chord stab | The Rhythm & Sound signature | Detuned saws, resonant low-pass, short envelope |
| 6 | Skank | Offbeat chop | Muted plucked string model |
| 7 | Organ bubble | Motion between the beats | Additive drawbar tones |
| 8 | Room tone | Hum, air, hiss; feeds the echo when the band is muted | Filtered noise and low sines |
| 9 | Lead hook | Melodica-like fragment | Reed-style oscillator |
| 10 | Percussion | Shaker, tuned hand drum | Noise bursts, resonators |
| 11 | Voice | Wordless, mostly drowned in echo | Formant synthesis |
| 12 | Counter-line | Horn-ish answer to the hook | Filtered saw with breath noise |
| 13 | Siren and one-shots | Desk punctuation | Swept oscillators |

## 7. The riddim

A riddim is the unit of composition. It is generated whole from a single seed
and is fully described by a small data record:

- root and mode (minor: aeolian or dorian), with the root chosen from the
  calibration file's good frequencies
- tempo, fixed for the riddim's life. Starting range: 62 to 72 BPM felt in
  half time
- swing and how far behind the beat the drummer sits
- one or two chords
- a pattern for each voice, one to four bars long
- a hook for the lead and an answer for the counter-line
- length in bars, giving a life of 10 to 20 minutes

The same seed always produces the same riddim.

## 8. The conductor

The conductor plays the desk. It does not write notes.

**Three slow variables:** density, wetness, tension. They set how likely each
gesture is. The local hour sets their baseline: sparser and heavier at night.

**Gestures.** Each is quantized to the bar, starts on a phrase boundary of 4,
8 or 16 bars, and has a cooldown.

| Gesture | What happens |
| --- | --- |
| Bass drop | Bass muted for 2 to 8 bars, then returned on a downbeat |
| Drums only | Everything but drums and room tone muted |
| Bass and room | Drums out, bass alone in the space |
| Throw | Echo send opened for one hit |
| Runaway | Echo feedback pushed past unity, then caught |
| Time smear | Echo time moved while the loop is full |
| Sweep | High-pass filter rides up a channel or the whole mix, then drops |
| Strike | The spring is hit |
| Reveal | A hidden voice (hook, voice, counter-line) let through for a phrase |
| Wash out | Everything dissolved into the returns; used to end a riddim |

**Tension accounting.** The conductor tracks how long the bass has been
withheld and how long since the last payoff. It will not stack drops without
a return, and it will not leave the mix full for too long.

**Versions.** Within a riddim's life the conductor makes several passes with
different rules, like the A and B sides of a single: a fuller version first,
then sparser, stranger ones.

## 9. The clock

The whole composition layer is a pure function of the time.

- A fixed epoch is chosen once and never changed.
- Each UTC day has a seed derived from the date. From it comes the day's
  ordered list of riddims and their lengths.
- At a riddim's start the conductor generates the **entire gesture script**
  for that riddim from its seed.
- To join at any moment: find today's riddim containing now, regenerate its
  script, and seek to the current bar.
- Some riddims are **recuts**: their seed points back to a riddim from an
  earlier day, played with a new script.
- Local time, not UTC, drives the time-of-day baseline.

What this gives and what it does not:

- Restarting the engine resumes the same riddim, bar and desk state.
- Any moment, past or future, can be rendered to a file for analysis.
- The audio itself will differ slightly between runs, because echo tails and
  noise are not reproducible. The music will not.
- Turning a dial on the panel overrides the script for that parameter until
  it is released back to the conductor. Overrides are local and temporary.
  They do not change the broadcast.

## 10. The panel and phone listening

One web page, reachable only over Tailscale, built for a phone.

**Output**

- Three-way switch: **speakers**, **phone only**, **both**.
- A **yield** switch: fade the speakers out while another app is playing
  ([section 3](#sharing-the-system-with-the-home-theater)).
- Speaker volume, with a hard ceiling set in a config file and not changeable
  from the phone.
- The engine always starts with speakers at a low, safe level.
- An audio player for the stream.

**Stream**

- Compressed audio over HTTP, played by the page. Expect a delay of a few
  seconds between turning a dial and hearing it.
- A level meter split into bands, including the sub band. A phone cannot
  reproduce 35 Hz, so the meter is how you see what the sub would be doing.

**Limit worth stating:** bass weight can only be judged on the sub. The phone
is good for judging the desk, the effects, the patterns and the pacing.

**Desk**

- Per channel: fader, mute, sends.
- Echo: time, feedback, filter, wow. Spring and chamber levels. Bus drive.
- A switch between **auto** (the conductor plays) and **manual** (you play
  the desk yourself).

**Conductor and riddim**

- Bias dials for density, wetness and tension.
- Current riddim: seed, key, tempo, bar, version.
- Hold (stay on this riddim) and skip. Both are local overrides.

**Feedback log**

- A **mark** button with an optional note ("bass too boomy", "this is it").
- Each mark saves the time, seed, bar and every parameter value to a log file
  in the repo.
- This is the main iteration loop. Claude cannot hear the output, so the
  marks are how Eli's ears reach the code. Any marked moment can be
  re-rendered exactly.

**Presets**

- All tunable values live in plain text files in the repo, so a good tuning
  is a commit.

## 11. Offline rendering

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
| 0 | **Plumbing.** Install, headless engine connected straight to the hardware, panel with output switch and volume, yield, stream to the phone, calibration page | A test tone plays on the sub and on the phone, switchable from the phone, the calibration file is filled in, and a film still sounds right with the engine running and yielding |
| 1 | **Desk and effects.** Strips, echo, spring, chamber, master bus, room tone. Tuned with a real record on tape in, played by hand from the panel | Dubbing a record by hand from the phone sounds like dub |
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
engine/             SuperCollider: synthdefs, desk, conductor, clock
dsp/                Faust sources for echo and spring
panel/              Python bridge and the web page
config/             calibration, presets, volume ceiling
marks/              feedback log
scripts/            render, service units, install notes
```

## 15. Open items

- **What is the sub?** A label on the back or the driver size would still
  help. Not blocking.
- **Does the amp filter suit films?** Checked at milestone 0.
- **Stream delay.** A few seconds is assumed to be tolerable for dial
  turning. If it is not, a low-latency stream is a bigger piece of work.
- **Tempo range and the exact voice list** are starting points and expected
  to change at milestones 2 and 3.
