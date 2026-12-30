# Between tracks: each riddim a little different

**Built on 2026-12-29, all four steps in one go.** `spec.md`, section 9,
"Between tracks", says what it does now; `docs/LISTENING.md` where to
start him. Where the build left this plan:

- **Five dials came off the list**: Kick rumble (a level under the kick,
  so it reaches the sub), Break pitch (its off is the middle of the
  range, not the bottom), and Tunnel size, Cloud pitch and the second
  head's time (each changes kind part of the way along or sets a rhythm:
  a lean is a jump). The four dials newer than the plan (the drum bus's
  three and Mellow melodica) are not on it: his call.
- **Two draws, not one.** The seven dials the clock writes the notes from
  (Sparser, Restless, Melodic, Subject, Off the one, Four-bar phrases,
  Odd cycles) are drawn from the feel alone, one of them or two; the rest
  from the desk. Drawn together, a hand on Crunchier would have dealt the
  day again. "At least one of each group" became: at least one of sound
  among the desk's.
- **"Leaves out what the riddim before leaned"** leaves out what that
  riddim would have drawn by itself, not what it ended up with, so that
  no riddim's lean depends on the whole chain back to 4:00.
- **The length check came out clean**: none of the seven moves a riddim's
  tempo or length, so the dial writes the riddims again without jumping.
- **The dial goes in twentieths**, as the clock's other dials do.
- **The board does not flash a leaning dial**: it marks it with an amber
  dot for as long as it leans.
- The build changed no preset. The same evening he asked for 50% in all
  of them but `plain` and `bare`; `e1` was left at 0 with them. The rest
  of step 5 (the amounts, which leans come off) waits for his ear.

The plan as it was written. Eli's ask of 2026-12-29: "it would be nice if a bit
more could change in between each track, enough to feel a little more
interesting / different, not enough to invalidate the preset."

The round before this one (`STATE.md`, branch `worktree-wander-board`)
made the effects move inside a track. This one is about the step from
one track to the next.

## What he gets

One dial, **Between tracks** (`x_between`, 0 to 1, default 0, in the
Conductor group). At 0 every riddim of a preset is dealt from the same
dials, as now. Turned up, each riddim leans a few of the preset's dials
one way or the other when it starts, and they stay there until the next
riddim. The lean is small, it is around where the preset has each dial,
and it is undone at the next riddim, which leans a different few.

"Now playing" says what this track's lean is, in words: "This track:
crunchier, more ghost notes, less melodica". The board flashes the few
dials that moved at the bar the riddim starts.

## The three rules that keep the preset the preset

1. **Off stays off, and on stays on.** A dial at the bottom of its range
   is not moved, so a track never gains a part or an effect the preset
   does not have. A dial that is up never reaches the bottom, so a track
   never loses one.
2. **A few dials a track, not all of them.** Three to six dials lean on
   any one riddim (see "How many"). Every dial moving a hair is not
   heard as anything; a handful moving visibly gives a track a character
   of its own.
3. **Some dials never lean.** The list is below. The tempo, the style of
   the bass, every level that reaches the sub and every switch are the
   preset's alone.

## Which dials can lean

The lists of kinds (`kindTime`, `kindRiddim` in `engine/desk.scd`;
`KIND_TIME`, `KIND_RIDDIM` in `params.rs`) are where this starts.

**Sound, per track** (heard on the next note, nothing is rewritten):

- Tone: Crunchier, Deeper, Synth, Drift, Metal chords, Squelch.
- Bass: Bass presence, Wander, Personalities, Fold, Tails, Reese
  movement.
- Drums: Kick punch, Kick rumble, Machine drums, Gated room, Break
  pitch, Break grit, Break squash.
- Space: Tunnel size, Cloud pitch, Echo shifter, the second head's time.
  (Their amounts already wander inside a track; these are the ones that
  do not.)
- How often things happen, which are the conductor's and the visitors'
  own dials: Strip sweeps, Voices recede, Bass throws, Kick throws, Tape
  brake, Catch and hold, Melodica, Horn, Hand drums, Sigh, Siren, Drone,
  Rolls, Breakdowns, Rewind.

**The riddim, per track** (what is played; safe here because a riddim
is written once, when it starts, and never under a note):

- Sparser, Restless, Melodic.
- Subject, Off the one, Four-bar phrases, Odd cycles, Octave drops.
- Voicings, Ninths and elevenths, Which riff, Pad, Arpeggio.
- The drummer's hands, Shared pocket, Shuffle, Driving hats, Shaker,
  Congas, Chop, Break swing, Triplets.

**Never:**

- The timetable: Slower, Faster, Tempo pin, House tempo, Shorter songs,
  Gap. The tempo is the first thing a preset is.
- Anything that picks one of several: the Bass buttons, Which break,
  Bass layer is, Chorus is, Ring modulator is, the arpeggio's three
  pickers, Key change is. A lean on one of these is a jump.
- Every switch.
- Scales and keys: Phrygian, Major keys, Flat second, Key change. A
  preset in a minor key stays in it.
- Anything that reaches the sub or the limiter: faders, sends, the low
  shelf, the kick's duck, the bus drive and makeup, the glue, 808,
  Bass layer's level, the calibration and safety values.
- The outside voices and their dials, the lean on the day, the
  conductor's three biases and its own switch.
- `x_between` itself and "Effects change colour".

The list is written once in each engine beside the kinds (`leanKeys` /
`LEAN`), each entry with its weight (below). A test says that none of
them is in the Never list, that every one is on the desk, and that none
is of the timetable's kind.

## How far a dial leans

For a dial at `v` in a range `lo` to `hi`, with `u` a random number for
this riddim and this dial, from 0 to 1:

    room  = min(v - lo, hi - v, 0.3 * (hi - lo))
    v'    = v + x_between * w * room * (2u - 1)

- `room` is how far the dial is from the nearer end, and no more than
  three tenths of its range. So a dial near either end hardly moves, a
  dial in the middle moves most, and nothing reaches an end.
- `w` is the dial's weight, 1 unless the list says less. Sparser,
  Restless and Melodic start at 0.5: they change the most for the least.
- At `x_between` 1 a dial at the middle of a 0 to 1 range leans by up to
  0.3 either way. At 0.5, the suggested setting for a preset, by up to
  0.15.
- A dial at `lo` is not in the draw at all (rule 1).
- The result is rounded as the clock rounds that dial today (a
  twentieth for the note-writing dials), so the riddim's key is stable.

## How many, and which

Of the dials on the list that are up, each riddim leans

    n = round(2 + 4 * x_between)       (so 2 at a touch, 4 at half, 6 at full)

of them, and never more than half of those that are up. Which ones: a
shuffle of the list by this riddim's random numbers, the first `n`
taken. At least one of the `n` is from the sound group and at least one
from the riddim's, where both have a dial up, so that every track
differs in what it plays and in how it sounds.

The next riddim's draw leaves out the dials this one leaned where it
can, so two tracks in a row do not differ in the same thing.

## Where the random numbers come from

From the day and the riddim's place in it, which the clock has before
the riddim is written (`riddimFor.(day, k, tint, feel)` in
`engine/clock.scd`): a generator seeded from `day`, `k` and a prime of
its own. Not from the riddim's seed, which is made from the dials.

So the lean is a function of the time, the preset and the dial, and of
nothing remembered:

- The same day with the same preset is the same day, lean and all.
- Joining half way through a riddim, or restarting the engine, lands on
  the same lean.
- A render of a moment (`spacedub-cli render`) has it.
- "The next draw leaves out what this one leaned" is worked out from
  `k - 1`'s draw, which is computed, not remembered.

## How it reaches the music

The station already does both halves of this, between two presets
(`spec.md`, "The station"). This is the same machinery with a different
source of values.

- **The dials that write the notes** go to the riddim generator as a
  `feel`. The clock asks for the feel of each riddim as it lays out the
  day (`ctx[\stationFeel]`, `layout`): add `ctx[\leanFeel] = { |day, k,
  feel| ... }`, which returns the feel with the leans in. The day's key
  gets `x_between` in it.
- **Every other dial** is set on the desk when the riddim starts, as
  `stSetAll` does, and where it rests is told to the conductor
  (`ctx[\condRebase]`), so a dial the conductor has borrowed wanders
  around the leaned value.
- **Where the hand left it is kept.** The value that is saved, that a
  preset holds and that "what has changed since" compares is the hand's,
  never the leaned one. `stRestore` and the `held` test in the preset's
  save are the pattern.
- **With the station on**, the lean is applied to the station's mix for
  that riddim, not to the hand's values.

Check before building: that none of the riddim's dials on the list
changes how long a riddim is. If one does (Sparser is the one to look
at), moving `x_between` deals a different day and the music jumps, as
Slower does; that dial then either comes off the list or the dial's help
says so.

## The hand

- A dial a hand moves during a riddim is the hand's until the next
  riddim starts, and its new place is the centre the next lean is taken
  around. The same rule as the station's.
- The note-writing dials are different under the station (they spring
  back). Here they do not: a hand on Sparser re-writes the riddim as it
  does today, from where the hand put it, and the lean returns at the
  next riddim.
- Loading a preset, "Back to the preset as saved" and Totally random
  set the centres. The lean of the riddim playing is applied again
  straight away, so that a preset loaded half way through a riddim
  sounds as it would have had it been loaded before.
- `x_between` at 0, and Stop, put every dial back where the hand left
  it.

## What the pages show

- **Now playing**: one more line, "This track: " and up to six words or
  pairs, each from a table beside the list ("crunchier" / "cleaner",
  "more ghost notes" / "fewer ghost notes"). Nothing with the dial at 0.
- **The dial's value**: a leaned dial shows the leaned value, as a
  borrowed one does today. The board marks it the way it marks a
  control in the hand, in another colour, so that a dial sitting away
  from the preset is not a mystery. The engines name the leaned dials in
  a message of their own (`lean` in `cond`, beside `hands`).
- **"What has changed since"** does not list a lean.
- **The board** flashes them at the riddim's first bar by itself: they
  are desk values changing.

## Presets

No preset is changed by the build: `x_between` is 0 in all of them until
Eli has heard it. Then the suggestion is 0.5 on the presets he leaves
running (the station's two, the dub ones), and 0 where a preset is one
exact idea (`plain`, `bare`).

Totally random deals it as any `x_` dial. The station mixes it.

## Tests

- **At 0 nothing moves**: every parity fixture as it is, and a passage
  with the dial named at 0 against the same with it not named.
- **The three rules**, over a whole day of riddims on six presets at
  `x_between` 1: no dial that was at its bottom has moved; no dial that
  was up is at its bottom; no dial off the list has moved; the tempo and
  the length of every riddim are what they are at 0 (or, if the check
  above found a dial that changes the length, the test names it).
- **How far**: no dial is further from the preset than the formula
  allows, and at 1 the median riddim has at least three dials more than
  a tenth of their range away.
- **A function of the time**: the day dealt twice is the same; a riddim
  joined at bar 40 has the desk of one played from bar 0.
- **The hand's value is what is saved**: save a preset in the middle of
  a leaned riddim, and the file has the centres.
- **Safety**: `tests/safety.rs` and `scripts/check-safety.py` with the
  dial at 1 on the loudest presets. Nothing on the list reaches the sub,
  and the test proves it and does not take the list's word.
- **Both engines**: new `sc_dump` and `sc_perf` fixtures at 0.5 and 1
  from the dev engine, matched note for note.

## In what order

1. The list and the formula in both engines, the sound group only,
   applied at the riddim's start. `x_between` on the page. Tests for the
   rules. This is the smaller half and can be heard by itself.
2. "This track:" in Now playing, and the board's mark.
3. The riddim's group, through the clock's feel. The length check first.
4. Fixtures from the dev engine, the safety run, `spec.md`.
5. After he has heard it: the amounts, and which presets get it.

## For his ear, once it is built

- Is a track's lean heard at all at 0.5? At 1, is the preset still the
  preset?
- Three to six dials: too few to notice, or about right?
- Which leans are worth it and which are noise? The list is long on
  purpose; the ones he cannot hear come off.
- Should the sound group and the riddim's group have a dial each? One
  dial is simpler; two would let a preset keep its notes and change its
  sound, or the other way round.

## Left out on purpose

- **The tempo.** A few BPM either way between tracks would be heard more
  than anything on the list, and it is what DJs do. But it moves the
  timetable, and "the same preset at another tempo" is close to another
  preset. A dial of its own later, if he wants it.
- **A lean with a memory**, such as a slow drift over an hour. The
  station is that, and it is a function of the clock.
- **Leaning toward another preset.** Also the station.
