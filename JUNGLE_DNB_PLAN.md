# Jungle, drum and bass, and their relations: a plan for the builder

Written 2026-12-28, after the dub presets got their builds (`spec.md`,
"The builds on the dub presets"). Eli asked for a plan to add jungle, drum
and bass and some related styles: what is missing, what could be added,
how the presets would work, and a handoff.

**Built the same day, all four batches** (Eli: "keep going do it all! i'll
listen later"). What was built, every figure, and where the build left
this plan is in `spec.md`, "Jungle and drum and bass: the eighth batch".
The departures, in short: the halftime break's snare is on slots 8 and 24
(not 16); the funk break and the shuffle changed places in the dial's
order; the bass layer was fixed by turning it over, not by moving its
corner; the reese's wobble has four rates, not three; the stretch is the
recordings' only; the rave stabs are a switch and two riffs of their own
(the plan's first was a riff that existed); grit's extra chamber send, the
break bus, footwork and the hoover are not built (section 4.5). This
document is kept as the reasoning. "Nothing here is built" below was true
when it was written.

Read `AGENTS.md` first. Everything below keeps its rules: two engines kept
the same by hand, every new thing behind a dial that rests at 0 where every
note is what it was, nothing that touches the sub's protection, and nobody
but Eli hears anything.

## 1. The idea the whole plan hangs on

**Jungle is a dub riddim at half time with a break at double time over
it.** A jungle record at 170 BPM has a reggae bassline, a skank and a
vocal that move at 85, and drums that move at 170. This machine already
writes the first half of that sentence: the bass phrases, the skank, the
plan's blocks, the conductor's drops and throws, the echo, the MC.

So the plan does **not** teach the generator a new 170 BPM skeleton. It
keeps the riddim where dub has it, at 80 to 88 BPM, and adds one layer in
the sequencer, **the break**, which plays thirty-second notes of that bar:
sixteenths at 160 to 176. Call the riddim's own tempo the *frame*.

What that buys:

- The bass, the chords, the visitors, the plan, the conductor and the
  builds work unchanged, at the pace they were written for. A four-bar
  dub drop is still nine seconds, not five. The echo's three sixteenths
  are a dotted quarter of the break, which is the jungle delay.
- No generator change but the tempo, so every existing dump holds.
- The sub sees the same long notes it sees in dub. No new class of risk.
- **Halftime drum and bass falls out for nothing**: it is the frame's own
  drums with the break's hats on top.
- Any dub preset becomes a jungle preset by three dials, which is the A/B
  Eli needs to judge it (`dub plate` against `jungle dub`).

The same layer, with its slots read as sixteenths over two bars instead
of thirty-seconds over one, gives the styles that live at their own
tempo: two-step garage, breakbeat, dubstep. One switch chooses.

What it costs, and the answer to each:

| Cost | Answer |
| --- | --- |
| "Now playing" would say 86 BPM | The pages show twice the frame while the break is at double time (section 4.1). |
| The riddim's swing leans the odd sixteenths of the frame, which are the break's off eighths: wrong for a break | At double time the sequencer plays every voice straight (as Four on the floor does) and the break has a swing of its own on its sixteenths. `x_pocket` still leans the upper parts. |
| The build's roll doubles to sixteenths of the frame | At double time the roll's rates are one step faster (section 4.6). |
| The written kick, snare and hat are in the way | They stand down while the break plays, as the written snare does under the build's roll. |

## 2. What the machine has that carries over

Checked in the code on 2026-12-28. "Where" is the Rust file; the
SuperCollider one has the same name.

| Jungle wants | The machine has | Where |
| --- | --- | --- |
| Reggae bass at half time, long and low | Bass styles 1 to 5 and 13 (`deep sub`), `x_octave`, `x_tail`, `x_subject`, the crisp return | `music/riddim.rs`, `music/seq.rs` |
| A reese | The bass layer's third kind (`x_bass_layer`, `x_bass_kind` over 75%): three saws 1.1% apart | `dsp/band.rs` `HouseBass` |
| Skank, organ bubble, piano | The dub chords, `x_piano` | `music/seq.rs` |
| Ragga chat, fast | `x_mc`, and under `x_dancehall` a cadence of 1.32 to 1.72 times | `music/conductor.rs`, `controller.rs` |
| Sirens, horns, a rewind | The siren and horn visitors, `x_brake` | `music/conductor.rs` |
| Drops, breakdowns, a breath, the heavy first note | The seventh batch and `x_dub_build` | `build_info`, `play_step` |
| Chopped vocals, stutters | `x_vox`, `x_mic_vary` (2 to 4 hit stutters), `x_news_vary` | `controller.rs` |
| Atmosphere | The drone, the cloud and its freeze, the tunnel, ninths and elevenths | `dsp/desk.rs` |
| Rolls | `x_stutter`, the build roll (it already plays off the grid, at `td + o * step_dur`) | `music/seq.rs` |
| Percussion loops over the drums | `x_congas`, `x_shaker` | `music/seq.rs` |

## 3. What is missing

In the order it matters.

1. **A break.** The drums are three patterns of a bar each on a grid of
   sixteen (`kick`, `snare`, `hat` in `Riddim`), three skeletons (one-drop,
   rockers, steppers), ghost notes and a fill. There is no kick on the
   "and of three", no pushed snare, no ride, nothing faster than the
   grid but a roll. `ukg bounce` has said so since it was written
   (`STATE.md`: "has no two-step kick to switch to").
2. **Chopping.** A break is re-cut bar by bar: a beat repeated, the order
   turned round, a rush of snares into the one, a hole. Nothing in the
   machine re-orders a pattern.
3. **The break as one thing.** A sampled break is one mono loop: pitch it
   and the kick, the snare and the ride move together; it has one grit
   and one room. Here they are three voices on three strips.
4. **A ride and a crash.** The hat is six square waves through a
   band-pass, 35 ms long. Nothing rings.
5. **A reese that moves.** The layer's reese has a fixed low filter. The
   sound of the style is that filter opening and closing over a held
   note. And it is high-passed twice at 85 Hz, which took 0.8 dB off 70
   to 160 Hz of `dub plate` at 30% (measured 2026-12-28): its corner
   works against the bass's own second harmonic. That wants looking at
   before the layer is leaned on.
6. **Tempo that can be pinned.** The draw is 116 to 144, scaled by Slower
   and Faster, and House tempo is a switch for one band. Jungle, garage,
   dubstep and footwork are four more bands.
7. **A pad.** Chords here are stabs. Atmospheric jungle is a chord held
   for four bars with a slow front.
8. **Stretched voices.** The cyclic time-stretch of an old sampler: a
   voice slowed without its pitch moving, in audible grains.
9. **Form at the break's pace.** A build's roll, and edits that gather
   before a drop and clear on it.

Not missing, though it looks it: a 170 BPM clock. `x_fast` already takes
the draw to 180. It is the wrong way in, for the reasons in section 1.

## 4. What to build

Every control rests at 0 and at 0 changes nothing: no note, no script, no
sample. New random choices come from `hash(seed, bar, K)` with a new `K`
or from a generator of their own, never from `rnd` or `rf` (`NEXT_STEPS.md`,
"How to add a control", is still the recipe).

### 4.1 Batch 1: the break

Seven controls, a new group on the Dials tab, **The break**, under Drums
& groove.

| Name | Parameter | What it does |
| --- | --- | --- |
| Break | `x_break` | 0 to 1. Over 0 the break plays and the written kick, snare, hat, ghost notes, turnaround pickup and `x_stutter` rolls stand down. The dial is how much of it: every hit has a weight and plays when the weight is at least 1 less the dial (as the house riff does), so the kicks and the backbeat are there from the start and the ghosts and the ride fill in. |
| Double time | `x_break_double` | Switch. Off: a slot is a sixteenth and a break is two bars long (garage, breakbeat, dubstep). On: a slot is a thirty-second and a break is one bar of the frame (jungle, drum and bass); every voice plays straight; the pages show twice the tempo. |
| Which break | `x_break_kind` | 0 to 1. Six tables from plain to busy. The dial picks a neighbouring pair and the riddim's seed one of the two, as Which riff does. "Now playing" names it. |
| Chop | `x_break_chop` | 0 to 1. How often a bar of the break is re-cut, and how hard. |
| Break pitch | `x_break_pitch` | -12 to 12 semitones, 0 at rest. The kick's tune and sweep, the snare's `pitch` and the hats' band move together, and every decay shortens or lengthens by the same ratio, as a sample would. |
| Break swing | `x_break_swing` | 0 to 1. The break's odd slots later, by up to a third of a slot. |
| Break grit | `x_break_grit` | 0 to 1. The three voices' `crunch` up, their decays shorter and their tops cut, toward a twelve-bit sampler; and the snare, the ghosts and the ride a few dB further into the chamber, so the break has one room. |

**The tables.** Thirty-two slots. Each hit is (slot, voice, weight,
level): voices are kick, snare, ghost (the snare, soft and dull), hat,
ride, open hat. The tables are in one `const` in `music/seq.rs` and one
array in `engine/seq.scd`, like `HOUSE_RIFFS` and `VOX_PATS`. These are
starting points, written from the shape of the styles and not from any
record; Eli's ears decide what stays.

| Kind | Kick | Snare | Ghost | Top |
| --- | --- | --- | --- | --- |
| Halftime | 0, 11 (soft) | 16 | 30 | hats on the even slots, an open hat at 28 |
| Two-step | 0, 10, 16, 26 | 4, 12, 20, 28 | 15, 31 | hats on the even slots, louder off the beat |
| Roller | 0, 10, 16, 22, 26 | 4, 12, 20, 28 | 7, 14, 23, 30 | hats on every slot, accents on the even ones |
| Funk break | 0, 2, 10, 11, 16, 18, 26 | 4, 12, 20, 30 | 7, 9, 15, 23, 25, 28 | ride on the even slots, a crash at 0 of every eighth bar |
| Shuffle | 0, 10, 16, 19, 26 | 4, 12, 20, 28 | 13, 29 | hats on every slot, the off ones loud (a tambourine's part) |
| Tearout | 0, 6, 10, 16, 22, 27 | 4, 12, 15, 20, 28, 31 | 7, 9, 23, 25 | ride on the even slots, open hats at 14 and 30 |

The backbeat and the first kick have weight 1; second kicks 0.8; the top
0.6 to 0.4; ghosts 0.5 to 0.3.

**Where it plays** (`play_step` in `music/seq.rs`, `playStep` in
`engine/seq.scd`). On step `s` of bar `b`:

- double time: slots `2s` and `2s + 1`, at `td` and `td + step_dur / 2`;
- otherwise: slot `(b mod 2) * 16 + s`, at `td`.

An odd slot is later by the swing. Hits go to the kick, snare and hat
voices on their own strips, so mutes, throws, the duck, the pump, the
phaser and the builds all act on the break without knowing it is there.
The break is silent in the airlock, where the plan has a drum sitting
out, in the breath, and under the build's roll (the snare's hits only).
The duck is triggered by the break's kicks at weight 0.8 or over.

**The chop.** A bar of the break is eight slices of four slots. For each
bar one number, `hash(seed, bar, K)`, decides whether it is cut and how.
The odds are the dial times 0.15 in an ordinary bar, 0.5 in the fourth bar
of a phrase and 0.9 in the eighth; never in the first bar of a phrase or
the first bar after a drop, which play clean. The cuts:

| Cut | What it does |
| --- | --- |
| Echo | the second half replays the first |
| Turn | slices 2 and 6 change places |
| Back | the last four slices in the order 7, 6, 5, 4 |
| Stutter | the last two slices are slice 0 four times at half length |
| Rush | the last slice is four snare hits (eight over 60% of the dial), each a semitone lower than the one before |
| Hole | the last two slices are silent |
| Dip | the last two slices one and three semitones down |

Over 60% of the dial two cuts may share a bar. The cuts are a function of
the bar alone, so a throw the conductor aims with `real_hit` can ask the
same function what is really played (it must: see section 6).

**The ride and the crash.** One new argument on the hat, `ring` (0 to 1):
at 0 the hat as it is; toward 1 its six squares spread to a ride's
partials, the band-pass opens and the decay is the note's (0.25 to 0.9 s).
A crash is the sweep's cymbal splash, which exists (`IMPACT` on `SWEEP`).
No new voice and no new strip.

**The frame's tempo.** One generator input, `x_tempo_pin`, 0 to 180 BPM, 0
at rest. Over 0 the tempo draw gives the pin plus or minus 3%, rounded to a
whole BPM, and Slower, Faster and House tempo are left out. It is the
*frame's* tempo: 86 for a jungle riddim. It joins `Feel` (fifteen numbers
become sixteen), `feelNow`, the day's cache key in `clock.scd` and the
script's key, exactly as `x_house_bpm` did. The pages show
`bpm * 2` while `x_break_double` is on and `x_break` is over 0.

**Presets of batch 1**, each an existing dub preset with the group on:

| Preset | From | Settings |
| --- | --- | --- |
| `jungle dub` | `dub plate` | pin 86, double time, break 70%, funk break, chop 30%, swing 20%, grit 40%. Everything else `dub plate`'s, the dub hand included. The preset to A/B against its parent. |
| `ragga jungle` | `black ark` | pin 84, double time, break 85%, funk break to tearout, chop 65%, pitch +2, grit 60%, `x_mc` up, the siren up, congas kept. |
| `halftime` | `deep night` | pin 85, double time, break 55%, halftime, chop 10%, grit 20%, kick rumble kept. |
| `ukg bounce` | itself | break 80%, two-step, double time off, swing 55%, in place of its written drums. Its tempo stays the draw's. |

### 4.2 Batch 2: the bass

- **Fix the layer's corner first.** Measure `x_bass_layer` at 30%, 60% and
  100% of each kind against the bass alone, 70 to 160 Hz, on `dub plate`
  and `deep house`. If it still takes level away, move the layer's two
  high-passes from 85 Hz to 110 or make the second an all-pass's partner:
  whichever leaves the band no lower than the bass alone. This changes the
  four presets that use the layer, so it goes behind the fix's own
  measurement in `spec.md` and their fixtures are posted again.
- **Reese movement** (`x_reese_move`, 0 to 1): the reese's low-pass rides
  between 180 Hz and 180 times 2 to the power of 3.5 times the dial, over
  the note, on one of four shapes picked by the block (opening, closing,
  one slow swell, a wobble in time: a half, a quarter or a triplet eighth
  of the frame). Two new arguments to the house bass.
- **Three bass styles** (`feel_bass` 14 to 16), locked like 6 to 13:

  | Style | What it plays |
  | --- | --- |
  | 14 Sub roller | Two or three notes to a bar of the frame, three to seven steps long, the last sliding into the next bar's first. The sub of a roller. |
  | 15 Reese steps | One note of two bars, then a bar of two or three short ones a third or a fourth away. Written for the reese layer over it. |
  | 16 Wobble | One note a bar, held, for the wobble to work on; every fourth bar two. Dubstep. |

  Styles 1 to 5 stay the first choice for ragga jungle: they are its
  basslines already.
- **Presets**: `techstep` (from `tunnel dread`: pin 86, two-step, grit 70%,
  style 15, reese 80% moving 60%, Phrygian, the drone), `dubstep` (from
  `pressure`: pin 140, double time off, halftime, style 16, reese with the
  wobble, drop impact 80%).

### 4.3 Batch 3: atmosphere and voices

- **Pad** (`x_pad`, 0 to 1): the stab's chord again on the organ's voice
  with a front of half a bar to two bars and held to the chord's change,
  ninths as `x_ext9` says, into the chamber. Level by the dial. The plan's
  "stab sitting out" does not silence it; the conductor's cut of the
  chords does.
- **Stretch** (`x_mic_stretch`, 0 to 1, a share of the recordings and of
  the spoken lines): the clip is played at 0.5 to 0.7 of its speed in
  grains of 40 to 90 ms that repeat, at its own pitch. In the browser
  engine the clip player reads its buffer by grain; in SuperCollider
  `Warp1` or `GrainBuf` on the same buffer. Measure the level against the
  plain clip, as `tests/vocoder.rs` does for the colours.
- **The MC's cadence by itself** (`x_mc_fast`, 0 to 1): the 1.32 to 1.72
  times cadence and the tighter gaps that `x_dancehall` switches on, on a
  dial, so that a jungle preset has them without the dembow.
- **Rave stabs**: two more riffs for `x_house_chords` (a stab on the
  "and" of every beat; three stabs and a rest), and with `x_chord_fm` up
  they are the metal chord planed in parallel, which is the sampled-chord
  sound. No new voice.
- **Presets**: `atmospheric` (from `zion orbit`: pin 82, roller, chop 15%,
  pad 70%, cloud, ninths, style 13 or 14, breakdowns 40%), `liquid` (from
  `melodic`: pin 87, roller, piano, chops, pad 40%).

### 4.4 Batch 4: form at the break's pace

- **The roll at double time**: with `x_break_double` on, the build roll's
  rates are one step faster (a four-bar build goes eighths, sixteenths,
  thirty-seconds, thirty-seconds of the frame) and it borrows the break's
  pitch.
- **Edits gather**: in a build the chop's odds rise to the dial itself
  over the last two bars, and the Hole is not drawn where there is a
  breath.
- **The drop plays clean**: the first two bars after any drop have no cut
  and the full table, whatever the dial (the weight threshold is 0).
- **The break through a breakdown**: nothing to build. A breakdown cuts
  the kick's strip, so the break plays on as snares and ride, which is
  the intro of half the records in the style. Check it in a render.
- **Rewind** (`x_rewind`, 0 to 1, a share of the builds): the tape brake
  over the build's last bar, the breath, and the drop. It is the brake
  and the breath that exist, aimed at a target. The clock does not jump:
  a riddim's bar is a function of the time of day.

### 4.5 Later, and only if he asks

- **Footwork** (160, kicks in threes): needs slots in triplets, which the
  tables above do not have. A second table type of twenty-four slots.
- **A break bus**: the kick, snare and hat strips summed through one drive
  and one compressor before the desk. It is the honest answer to "the
  break as one thing", and it is the only thing in this plan that would
  touch the signal path, so it needs `scripts/check-safety.py` on the dev
  engine and the safety tests at three sample rates. Build grit first and
  ask him whether the break holds together without it.
- **A hoover, a mentasm**: a voice of its own.

### 4.6 What is deliberately not in the plan

- **No samples.** The machine synthesizes everything, and a sampled break
  is somebody's recording: `AGENTS.md`, "Reference recordings stay out of
  the repo". The break is the three drums the machine has, played in a
  break's shape.
- **No 170 BPM skeleton** in the generator (section 1).
- **Nothing under the bass's lowest note**, no change to
  `config/safety.yaml`, no dial that raises the shelf or the makeup.

## 5. Protecting the sub

The limits are the master bus's and are not touched. What this plan adds
to the low end, and how each is held:

- **More kicks.** A funk break has seven kicks to a bar of the frame where
  a one-drop has one. Each is the same drum ahead of the same clipper, so
  its peak is what it is, but the energy under 160 Hz over a second goes
  up. The break's kick is therefore shorter and higher than the dub kick
  by default (decay 0.6 of the riddim's, tune up a fourth), and deeper
  only as `feel_deep` says. Measure the loudest second under 160 Hz with
  the break at full on `jungle dub` against `dub plate` by the test that
  exists (`builds_stay_inside_the_limits`, the shelf and the makeup at
  6 dB): `dub plate` is at -8.4 dB there with its build dials at rest and
  -8.8 with them at their most, and the test allows the ceiling (-9) plus
  1.5. The break must not be louder there than `dub plate` is.
- **Break pitch down** lowers the kick. Its fundamental is clamped at the
  lowest note the sub allows, as `safe_hz` does for the bass.
- **The reese** stays high-passed. Its movement is a low-pass above 180 Hz.
- **Held sub notes** (styles 14 to 16) are sines at low crest: what the
  thermal ceiling exists for. Forty bars of each at full, with the shelf
  and the makeup at 6 dB, in `tests/safety.rs`, as
  `builds_stay_inside_the_limits` does.

## 6. Where the two engines can drift, and what to watch

- **The conductor aims throws at real hits** (`real_hit`, `hit_step`): with
  the break on, the kick, snare and hat that sound are the break's. Give
  the conductor one function, `break_hits(r, bar, voice)`, that both it
  and the sequencer call, in both engines, or throws will open on
  silence. This is the same bug class as `BUGS.md` 47 and the House riff.
- **Voice pools in the browser engine.** Ten snares and ten hats, four
  kicks (`dsp/band.rs`, near line 2247). A roller's hats on every slot
  with a ride ringing 0.9 s is more than ten at once. Run
  `spacedub-cli lost` with the break at full and size the pools until it
  reports none; SuperCollider has no such limit, and a note cut short in
  one engine only is a parity failure nobody sees in the note lists.
- **Floats in the tables.** Slot times are `td + step_dur / 2`. Post the
  passages early (below) and compare times to five places, as `perf` does.
- **`x_tempo_pin` re-deals the day.** It must be in `clock.scd`'s
  `cacheKey` (the `x_house_bpm` and `x_dancehall` bugs were both a
  missing key).
- **The pages show twice the tempo** from two places (`renderNow` and the
  bar at the bottom) in two files. The tempo dial's tap (`tape_bpm`) and
  the vocoder's pulse stay on the frame.
- **Load.** Twice the notes. `node web/test/smoke.mjs 30 x_break=1
  x_break_double=1` and compare with the 9.9% of today.

## 7. How to prove it without ears

One new test file, `web/crates/spacedub-core/tests/jungle.rs`, printing
its figures like `house.rs` and `drops.rs`:

- at 0, nothing: the older fixtures untouched, and the dev SuperCollider
  engine posting `sc_dump_1` and `sc_perf_3` as they are;
- each table: the hits a bar by voice, at 30%, 60% and 100% of the dial;
- double time against not: the same slots at half the spacing;
- the chop at 0 cuts nothing; at 100% the eighth bars are cut nine times
  in ten, the first bar of a phrase never, and the bar after a drop never;
- break pitch at +12 and -12: the kick's, the snare's and the hats'
  spectral centres move together, and the kick's fundamental never goes
  under the lowest note;
- swing moves the odd slots and no other note;
- the written drums are silent under the break and back when it is 0;
- the levels of the kick, snare and hat strips with the break at full
  against the written drums, and 35 to 160 Hz with it (section 5).

New fixtures from the dev engine: a dump and a sixteen-bar passage for
each of `jungle dub`, `ragga jungle` and `halftime`, and one passage of
`ukg bounce` with its new drums. `STATE.md` says how to post them ("How
to post fixtures again", and the note "For the next agent" about the
clock and `/sd/dev/goto`). And the levels of each new sound on the two
engines, strip by strip, by the method in `STATE.md` ("How the levels
were compared").

## 8. The order of work

Each batch is a commit or two, pushed, with `spec.md` (a new subsection
of section 6, "Jungle and drum and bass: the eighth batch"), `STATE.md`
and the fixtures in the same commit as the code.

1. **Batch 1a**: `x_tempo_pin` alone, in both engines and both pages, with
   the doubled display. Dumps at 0 unchanged; a dump at pin 86 posted.
2. **Batch 1b**: the tables, `x_break`, `x_break_double`, `x_break_kind`,
   `x_break_swing`, and `break_hits` for the conductor. `jungle dub` and
   the new `ukg bounce`. **Stop here and ask Eli to listen**: `dub plate`
   against `jungle dub`. If the break does not read as a break, the rest
   of the plan waits on that answer.
3. **Batch 1c**: the ride, the chop, pitch and grit. `ragga jungle`,
   `halftime`.
4. **Batch 2**: the layer's corner, the reese's movement, styles 14 to
   16. `techstep`, `dubstep`.
5. **Batch 3**: the pad, the stretch, the MC's cadence, the two riffs.
   `atmospheric`, `liquid`.
6. **Batch 4**: form.

## 8a. Notes from the first reading of the code (2026-12-28, evening)

Eli has since said: **"keep going do it all! i'll listen later"**. So the
stop after batch 1b in section 8 is lifted: build every batch, and keep
`STATE.md`'s list of what to listen to in order. No code of this plan is
written yet; these are the decisions reached while reading for batch 1,
so the builder need not reach them again.

- **The pin needs no new generator input.** Carry it in the House tempo
  slot of `Feel` (`house_bpm`): 0 is off, 1 is House tempo, 60 or more is
  a pin in BPM. Then the fifteen-number `feel` array, the day's cache key,
  the script's key and the station's rounding (that slot already rounds to
  1) are untouched. Only where the slot is filled changes: `feel_now` in
  `music/clock.rs` and `clock.scd` line 51, and `station_feel` in
  `controller.rs` with its twin in `desk.scd` near line 1078. In the
  generator: `pinned = house_bpm >= 60`, and the tempo is the pin times
  (0.97 + 0.06 times the same tempo draw), rounded as the line there
  rounds. A pin under 60 is off.
- **The station and Totally random**: `x_tempo_pin` joins `ST_SNAP` (a mix
  of 0 and 86 is not a tempo) and the list of dials a deal keeps where
  they are; `x_break_double` joins the deal's list of switches
  (`controller.rs` near lines 164 and 1490, `desk.scd` near 994 and 1439).
- **Note arguments.** A note has 29 slots, shared by voice (`events.rs`,
  `np`). The kick's tune: SuperCollider's `sdKick` already has `freq`
  (56); the browser's `Kick` has 56 written in, so read `np::FREQ` there
  with 56 as the default. The hat has slots 7 and 8 free: `RING` and
  `H_TUNE` (SuperCollider `ring = 0`, `tune = 1`). The snare needs
  nothing new: `tone`, `decay` and `pitch` are there. Each new name goes
  in `slot()` in `tests/parity.rs`, or the passages panic.
- **The ride**, the same in both engines so that 0 and 1 are exactly the
  hat as it is: the six squares at `f * 2.1 * tune * (1 + ring * s)` with
  `s` = 0, 0.11, -0.06, 0.17, 0.29, -0.09; the band-pass at
  `9200 * tune * (1 - 0.4 * ring)` with `rq` 0.7 + 0.5 * ring; the
  high-pass at `6500 * tune * (1 - 0.45 * ring)`. The browser's `Hat`
  keeps its partials in a constant in `render`: they move to the voice.
- **What stands down under the break** in `play_step`: the written kick
  loop, the written snare loop, the ghost notes (both the rim taps and
  the soft kick), the pocket's pickup, the `x_stutter` roll, and the whole
  hat section (its triplet branch, the pattern and the driving hats). The
  shaker and the congas stay. `pat("kick")`, `pat("snare")` and
  `pat("hat")` still say whether the plan has that drum sitting out, and
  the break obeys them.
- **Silence in the breath is free**: `note()` drops everything while
  `seq.hush` is set. The roll is `roll_on`: the break's snares and ghosts
  check it.
- **One pure function**, `break_bar(seed, cycle, dials, mode)`, returns
  the bar's hits after the chop: (slot as a float, voice, level, weight,
  semitones). The sequencer and the conductor both call it. A cycle is one
  bar of the frame at double time and two bars otherwise, so the chop's
  odds are said once, in cycles: none where `cycle mod 4` is 0, the dial
  times 0.9 where `cycle mod 8` is 7, times 0.5 where `cycle mod 4` is 3,
  times 0.15 elsewhere. `mode` is for the builds (clean after a drop, the
  dial's own odds in the last two bars of a build, no Hole before a
  breath); the conductor asks without it, which is near enough for aiming
  a throw at so dense a part.
- **Slots to time.** Double: step `floor(q / 2)`, and
  `(q - 2 * step) * step_dur / 2` after it. Otherwise: bar
  `floor(q / 16)` of the pair, step `floor(q) mod 16`. Stutter and Rush
  make half slots, so `q` is a float. The swing is on slots whose floor is
  odd, a third of a slot at full.
- **Straight time at double time** is two lines at the top of `play_step`:
  the riddim's swing and its lag are left out of `swing` and `td` (the
  Shuffle dial's term stays).
- **Grit is the notes only** (crunch up, decays down): the plan's "a few
  dB further into the chamber" would be a send the conductor borrows, and
  is left for the break bus of section 4.5.
- **The crash** in the funk break and the tearout: the sweep voice on the
  sigh's strip, falling, with `impact`, on slot 0 of every eighth cycle.
- **Measured today, to design against**: the snare's body is 235 to
  178 Hz and its rim 437 Hz and up; the kick settles at
  `56 * (1 - 0.24 * deep)` Hz and never under 1.08 times the lowest note;
  the pools are four kicks, ten snares, ten hats.

## 9. For Eli to decide

None of these blocks batch 1; each has the default the plan assumes.

| Question | Assumed |
| --- | --- |
| Which jungle first: ragga, atmospheric or techstep? | Ragga: it is the nearest to what the machine is. |
| Is a break made of the machine's own three drums acceptable, or is a break not a break without a sample? | Synthesized, and judged after batch 1b. |
| Should the pages say 172 BPM or 86? | 172. |
| Should the station (day and night presets) be able to cross from a dub preset into a jungle one? | Yes: the pin moves only when a riddim starts, like every dial that writes the notes. |
| The dub presets changed today have not been heard. Listen to them before the break goes over them? | Yes, if it is no trouble: `jungle dub` inherits `dub plate`'s builds. |

## 10. Files the builder will touch

| What | SuperCollider | Browser engine |
| --- | --- | --- |
| The pin | `engine/riddim.scd`, `engine/clock.scd` (`feelNow`, `cacheKey`) | `music/riddim.rs` (`Feel`), `music/clock.rs` |
| The break, the chop, the tables | `engine/seq.scd` (`playStep`) | `music/seq.rs` (`play_step`) |
| `break_hits` for throws | `engine/conductor.scd` (`makeScript`) | `music/conductor.rs` (`real_hit`) |
| The ride, the reese's movement, the pad | `engine/band.scd` | `dsp/band.rs`, `events.rs` (`np`) |
| The stretch | `engine/desk.scd` (the clip players) | `controller.rs`, `dsp/engine.rs` |
| The dials | `ctx[\deskAdd]` in `seq.scd` or `conductor.scd` | `params.rs` |
| The pages | `panel/static/index.html` | `web/app/index.html`, `web/test/browser.mjs` |
| Presets | `config/presets/` | the same files |
| Tests | the dev engine (`SPACEDUB_INSTANCE=dev scripts/run-engine.sh`) | `tests/jungle.rs`, `tests/parity.rs`, `tests/safety.rs` |
