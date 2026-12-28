# A story for each track: a plan for the builder

Written 2026-12-28, evening, for Eli to read before anything is built.
He asked for three things:

1. The rising siren build should come once a track, not twice, on every
   preset.
2. A drop should sometimes bring a new bass pattern, or triplet bass.
3. More widely: what can the conductor do so that a track has more of a
   story, and how should that differ between presets?

**Built the same night, all four batches** (Eli: "all in one go im busy
rn"). What was built, every figure, and where the build left this plan
is in `spec.md`, "Story: the ninth batch". His answers to section 10:
(1) the rising build is the pitched riser, so the Siren visitor is left
as it was; (2) the tape brake is left alone for now; (3) the new bass
pattern stays until the plan next changes the bass, and the triplets are
short; (4) `dubstep` got the eight dials and nothing else in it was
touched; (5) all four batches at once. The other departures, in short:
one second phrase for every chapter of the plan in the chapter's own
style, not two a riddim; an intro thins a break by its kick, not a
high-pass; Saved for the drop has no row of switches; and section 7.2
(the voice has a place) is not built. This document is kept as the
reasoning. "Nothing here is built" was true when it was written.

Read `AGENTS.md` first. Everything below keeps its rules: two engines kept
the same by hand, every new thing behind a dial that rests at 0 where every
note is what it was, nothing that touches the sub's protection, and nobody
but Eli hears anything.

## 1. The short version

A track today is a steady state. Things happen in it, but nothing happens
*once*, and no drop is different from the one before it. The plan gives
every track **one main drop** and makes the rest of the track point at it.

Eight dials in a new group on the Dials tab, **Story**, in four batches:

| Batch | Dial | Control | In a sentence |
| --- | --- | --- | --- |
| 1 | Once a track | `x_once` | The siren, the pitched riser and the rewind play into the main drop only. The other builds are small ones. |
| 2 | Switch-up | `x_switch` | The bass comes back from a drop with another phrase, and under a break the break changes too. |
| 2 | Triplet drop | `x_drop_trip` | The first two or four bars after a drop are in triplets. |
| 3 | Intro | `x_intro` | The band comes in a voice at a time, and the bass's entrance is the first drop. |
| 3 | Arc | `x_arc` | The main drop is put about three fifths of the way through, the longest and the hardest, with a quiet stretch before it. |
| 3 | Saved for the drop | `x_saved` | One voice the preset has is kept out until the main drop, and stays from then on. |
| 3 | Outro | `x_outro` | The band leaves a voice at a time before the wash. |
| 4 | Signature move | `x_motif` | One gesture of two bars belongs to this track and comes back every sixteen. |

Batches 1 and 2 are his two asks and can be heard on their own. I
recommend building those two, having him listen, and then doing 3 and 4.

## 2. What a track is today (measured)

Seventy-two tracks of every preset, from `spacedub-cli dump` at twenty
minute steps through one day. A track is about 4.8 minutes: 100 to 185
bars.

**Every build is the same build.** A build leads out of each breakdown
and each dub drop of four bars or more that took the bass or the drums
away. All of them get the same dials.

| Presets | Builds a track | Range |
| --- | --- | --- |
| The four house presets, `ukg bounce`, `acid warehouse` | 2.6 to 2.8 | 0 to 6 |
| `techno`, `dark rumble`, the two psy presets | 3.0 to 3.4 | 1 to 7 |
| The jungle presets | 2.5 to 4.0 | 0 to 9 |
| The eighteen dub presets, `dubstep` | 3.8 to 5.2 | 0 to 11 |

So the pitched riser on `tech house` is heard 2.6 times a track on
average and up to five times (it plays into every build), and `dub plate` has a breath and a heavy
bass note four or five times a track.

**The siren into a return comes twice or more in about half the tracks.**
It is the Siren visitor: on a drop of two bars or more, with odds of 30%
of the Siren dial, it plays through the last bar before the band comes
back. Each drop draws for it alone.

| Preset | Sirens a track | Tracks with two or more |
| --- | --- | --- |
| `darkpsy` | 2.2 | 67% |
| `dubstep` | 2.1 | 54% |
| `on-u live` | 1.8 | 58% |
| `forest psy` | 1.7 | 54% |
| `pressure`, `space echo` | 1.6 | 46%, 47% |
| `black ark`, `dub plate`, `ragga jungle`, `acid warehouse` | 1.4 to 1.5 | 43% to 46% |
| `jungle dub` | 1.0 | 26% |

The tape brake draws the same way: 2.8 to 4.5 a track on `space echo`,
`black ark`, `dubstep`, `ghost room`, `on-u live`, `pressure`, `ragga
jungle` and `dub plate`.

**A drop almost never brings a new bass phrase.** The riddim's plan
changes the bass in its own time, in blocks of eight bars, and the
conductor places drops without looking at it. Of the builds counted
above, about one in eight on most presets lands on the bar where the
phrase changes, which is chance. On the presets with a locked bass (`techno`, `dark
rumble`, `darkpsy`, `techstep`) the phrase changes about once a track
or less, so there a drop never does. One `tech house` track is the
plain case: drops at bars 48 and 96, and one bass phrase from bar 0 to bar 160.

**There is no beginning and no end.** Every voice plays from bar 0 under
the echo of the track before. The first drop of any kind starts at bar 8
to 16 on the median track. The end is eight bars of wash.

**Nothing places the breakdowns.** Each sixteen-bar line draws for one.
Their returns fall evenly between a third and two thirds of the track,
and where there are two, nothing makes the second differ from the first.

**What is already there to build on:**

- `build_info` / `buildAt` says where any step stands in a build, from the
  script alone. Every new choice below is one more answer from it.
- Each build has one number of its own (`hb`), so a choice made from it is
  the same on every hearing.
- The psytrance triplets (`x_triplets`) already play the bass and the hats
  in triplets for a bar, in both engines.
- The plan already keeps every bass phrase it wrote (`bass_phrases`).
- Drop impact already holds the congas and the driving hats back through
  a breakdown and lets them in on the drop.
- Versions (`x_versions`) already leans the three thirds of a track apart.

## 3. The idea the plan hangs on

**One of the builds in a track is the main drop. The others are lesser.**

A new function beside `build_info`, written once when the script is
written (`track_form` in `conductor.rs`, `trackForm` in `conductor.scd`),
ranks the track's builds:

- **With breakdowns**: the main drop is the last breakdown's return that
  still has 24 bars of track after it. If there is none, the last one.
- **Without breakdowns** (the dub and jungle presets): the longest dub
  drop that a build leads out of, and of equals the one nearest three
  fifths of the way through.
- **A build asked for by hand** ("Build & drop now") is always played as
  a main drop.
- A track with no build at all has no main drop, and nothing below
  happens in it.

`build_info` then answers one more thing: `rank`, main or lesser. Every
dial in this plan reads it. The rank is a function of the script, like
everything else there, so joining in the middle of a track gives the same
answer.

## 4. Batch 1: Once a track (`x_once`)

His first ask. 0 to 1, and 0 is everything as it was.

At full:

- **The siren into a return**: one a track at most. The script is written
  as it is now, and then every siren into a return but one is taken out.
  The one kept is the one into the main drop if the draws put one there,
  and otherwise the nearest to it. Taking them out after the fact moves no
  other gesture.
- **The pitched riser**: into the main drop only. A lesser build keeps the
  noise riser at 60% of its level, with no climbing tone.
- **The rewind**: on the main drop only, where its own dial would have
  played it.
- **A lesser build is a small build**: the filter build at half its
  depth, the roll without its thirty-second or triplet ending and
  climbing half as far, a breath of half a beat with no sound alone in
  it, and the crash at half level. The heavier first bass note stays as
  it is.

Between 0 and 1 the dial is the share of lesser builds that are made
small, and the odds that each extra siren is taken out. Each lesser build
decides from its own number, so it is the same on every hearing.

What it does to the counts in section 2: the pitched riser on the house
presets from 2.6 a track to exactly one; the siren from up to 2.2 a track
to one at most.

**Presets**: `x_once` at 100% on 36 of the 39. `e1`, `plain` and `bare`
are left alone, as always.

**Not in it unless he says**: the tape brake. It comes three or four
times a track on eight presets, drawn the same way. It could take the
same rule (question 2 in section 10).

## 5. Batch 2: what the drop brings

His second ask. Two dials. Each is the share of drops that get the thing,
and the main drop gets it first: at 30% it is the main drop only on most
tracks, at 100% every drop that has a build.

### 5.1 Switch-up (`x_switch`)

The bass comes back from the drop playing another phrase.

**Where the phrase comes from.** The generator writes two spare phrases
for every riddim when it writes the rest (`drop_phrases` in the riddim
record), from a generator of their own so that nothing else moves:

- **The free styles** (drone, answer, pulse, slide, walk): a
  fresh phrase in a neighbouring style, on the same root and chords. It
  keeps the first note of the phrase it replaces, so the drop still lands
  where the drop lands.
- **The locked styles** (on the beat, rolling sixteenths, the pump, the gallop, the
  house rolls, the sub roller, Reese steps, the wobble): the grid is the
  style, so the phrase keeps its onsets and changes what is on them. One
  of four, by the riddim's seed: the last beat of the second bar answers
  on another note of the chord; every fourth note an octave up where the
  top allows; the fourth beat of the second bar left empty; or, for Reese
  steps and the wobble, the long note and the short ones change places.

**How long it stays.** For the peak: sixteen bars after a breakdown,
eight after a dub drop. Then the plan's own phrase is back. That is A, B,
A, and it is the smallest change to the code: the sequencer asks one
function which phrase a bar plays, and the conductor asks the same one to
aim its bass throws.

**Under a break** (the jungle presets) the break switches as well: for
the same bars "Which break" is the next of the six, so a roller comes
back as a funk break.

**"Now playing"** says "new bass" for those bars.

### 5.2 Triplet drop (`x_drop_trip`)

The first bars after the drop are in triplets: four bars after the main
drop, two after a lesser one. Two shapes, chosen by what the preset
already is:

- **The gallop**, where the kick is four on the floor: the bass plays the
  second and third of each beat's three, between the kicks, and the hats
  go to triplets with it. This is what Psytrance triplets plays today,
  switched on by the drop. The one change: it follows the phrase's notes
  where today it sits on the root.
- **Broad triplets**, everywhere else: six bass notes to the bar, the
  first on the one, each on the note the phrase would have been holding
  there. New code in both engines, about as long as the gallop's. The
  drums play straight under it.

The drop's first bass note stays on the downbeat and stays the heavy one.
The dial at 0 leaves Psytrance triplets exactly as it is, and the two can
both be up (`darkpsy`, `forest psy`).

**The sub.** Triplets are more bass notes in a bar. The safety test runs
with this dial, Drop impact and the shelf at their most before any
preset uses it, and the notes get shorter before the ceiling moves.

**"Now playing"** says "triplet drop".

## 6. Batch 3: form

### 6.1 Intro (`x_intro`)

The band comes in a voice at a time, and **the bass's entrance is the
track's first build**: it gets the breath and the heavy note the preset
already has, as a lesser build. The dial is the length: 4 bars under
35%, 8 to 75%, 16 above (8 where the track is under 96 bars).

The order comes from what the preset is, with no dial of its own:

| The preset has | First | Then | Last, on the first drop |
| --- | --- | --- | --- |
| A four-on-the-floor kick | Kick and hats | Chords, with the filter opening | Bass, clap and the rest |
| A break | Pad or skank, and the break thinned by its high-pass | The break at full weight | Bass |
| Neither (dub) | Drums and skank | Organ and stab | Bass |

Something plays from bar 0 in every one of them, under the echo of the
track before, so there is still no silence between tracks.

It is written as cuts at the head of the script, in a pass of its own.
The script's own gestures in those bars are taken out, as a breakdown
takes them out.

### 6.2 Arc (`x_arc`)

Where the main drop falls, and what leads to it.

- **With breakdowns**: they are placed, not drawn. The main one returns
  on the sixteen-bar line nearest three fifths of the way through, at the
  longest length the Breakdowns dial allows. If the dial's odds give the
  track a second, it returns near a third of the way through, at the
  shortest length. Breakdowns still says how many.
- **Without breakdowns**: the main drop is the dub drop nearest three
  fifths of the way through, made eight bars long if it was shorter.
- **The stretch before it**: no other drop in the sixteen bars before the
  main drop begins, so the band is whole when it goes.
- **The slow variables**: tension climbs over those sixteen bars and
  falls after the drop; density is held down through the intro.

Between 0 and 1 the dial is how far the returns are moved from where the
draws had them toward those places, in steps of sixteen bars.

### 6.3 Saved for the drop (`x_saved`)

One voice is kept out of the whole track until the main drop, and plays
from there to the end. It is the one thing the second half has that the
first did not.

It is chosen by the riddim's seed from whichever of these the preset has
up: the ride, the congas, the shaker, the piano, the vocal chops, the
pad, the bass layer, the acid sequence, the driving hats, the kick's
rumble. The dial is the odds that a track saves one. Preset by preset
the list can be cut down (`x_saved_which`, a row of switches) if a
preset should never lose, say, its piano.

### 6.4 Outro (`x_outro`)

Eight bars before the wash (sixteen above 75%), the band leaves in the
intro's order turned round: on a dub preset the chords go and the drums
and bass play alone into the wash; on a club preset the bass goes and
the kick and hats run out.

## 7. Batch 4: memory

### 7.1 Signature move (`x_motif`)

Today every throw, strike and sweep is drawn by itself, so no two are
related. With this dial one figure of two bars is drawn for the track
(say: the snare into the echo on the last beat of a fourth bar, and the
spring struck on the next one) and played at the same place every
sixteen bars, with odds of the dial. The script's own throws in those
two bars stand down. In the last third of the track the figure goes to
another effect.

### 7.2 The voice has a place

Only where the preset already speaks (`x_mc`, headlines, recordings),
and with no dial of its own: with Intro up, one line is moved into the
intro's first bars; with Outro up, one into the outro. Nothing new is
said, and nothing about how lines are fetched or logged changes.

## 8. Preset by preset

Starting values. All of it is unheard, so these are guesses to be
turned.

| Family | Once | Switch-up | Triplet drop | Intro | Arc | Saved | Outro | Motif |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Roots dub (`dub plate`, `black ark`, `nyabinghi`, `melodic`, `call and answer`, `odd time`, `phrygian`, `mc session`, `on-u live`) | 100 | 35 | 15, broad | 40 | 50 | 50 | 50 | 60 |
| Deep and dark dub (`deep night`, `ghost room`, `space echo`, `zion orbit`, `tunnel dread`, `berlin chord`, `broken pole`, `biokinetics`, `pressure`) | 100 | 25 | 10, broad | 60 | 50 | 40 | 60 | 50 |
| House (`tech house`, `piano house`, `deep house`, `club 128`, `ukg bounce`) | 100 | 60 | 15, gallop (`deep house` 0) | 80 | 80 | 70 | 80 | 30 |
| Techno (`techno`, `dark rumble`, `acid warehouse`) | 100 | 30 | 25, gallop | 100 | 60 | 80 | 100 | 20 |
| Psy (`darkpsy`, `forest psy`) | 100 | 60 | 75, gallop | 60 | 80 | 50 | 60 | 20 |
| Jungle (`jungle dub`, `ragga jungle`, `atmo dnb`, `liquid`, `techstep`, `halftime`) | 100 | 70 | 20, broad (`halftime` 40) | 90 | 70 | 60 | 60 | 40 |
| `dubstep` | 100 | 90 | 50, broad | 100 | 100 | 50 | 60 | 30 |
| `dark dancehall` | 100 | 40 | 30, broad | 50 | 50 | 50 | 50 | 50 |
| `e1`, `plain`, `bare` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

Why they differ:

- **Dub** is a version of a tune that is already playing: a short intro,
  a modest arc, and the engineer's own repeated move (Motif high).
- **House and techno** are built from layers coming in: long intros and
  outros, a saved voice, and one placed main drop. Techno's bass is its
  grid, so Switch-up is low there.
- **Psy** already has triplets as its own move, so the drop uses them
  most.
- **Jungle** has a convention this fits exactly: an intro without the
  bass, the drop, and a second drop with another break.
- **Dubstep** is the most formal of all: intro, drop, break, a second
  drop with a new bassline. Its dials are the highest.

`dubstep` is a file Eli saved from the panel. Only the eight new lines
would be added to it (question 4).

## 9. How it is built and proved

**Order.** Each step is committed and pushed on its own, in both engines.

1. `track_form` and `rank` in `build_info`, with nothing reading them:
   every fixture unchanged.
2. Batch 1: Once a track. Presets. Eli listens.
3. Batch 2: Switch-up, then Triplet drop. Presets. Eli listens.
4. Batch 3: Arc, Intro, Outro, Saved.
5. Batch 4.

**Where the two engines can drift.** The spare phrases are written by
the generator, the one place where the two have drifted before: they get
dump lines of their own (`DUMP dropphrase`, printed only with Switch-up
up, so the old fixtures stand). Broad triplets fall between sixteenths,
where SuperCollider's and the browser's timing code differ: a passage of
them goes into `tests/parity.rs` first.

**Proved without ears**, in a new `tests/story.rs` and with fixtures from
the dev SuperCollider engine:

- At 0, every older dump and passage is unchanged, and the browser engine
  renders the same samples.
- Over a day of every preset with Once a track at full: no track has two
  sirens into a return, two pitched risers or two rewinds.
- With Switch-up at full, the bass notes in the bars after every main
  drop differ from the bars before the build, and are the same again
  after the peak.
- With Triplet drop at full, the bass onsets in those bars fall on thirds
  of a beat, or sixths of a bar, and the first is on the downbeat.
- With Intro up, there is no bass before the first drop and something
  sounds in every bar from 0; 35 to 100 Hz steps up on the drop.
- With Arc at full, the main drop's return is within eight bars of three
  fifths of the track, and no drop starts in the sixteen bars before it.
- The limits, with all eight dials, the six build dials and the shelf at
  their most, on one preset of each family.

**"Now playing"** gets one new line: where the track is. "Intro", "first
drop", "main drop in 12 bars", "after the main drop", "outro". It is the
quickest way for Eli to tell whether the story he hears is the one that
was written.

## 10. For Eli to decide

1. **Which sound is the rising siren build?** I count two that fit. The
   Siren visitor in the last bar before the band comes back (27 presets;
   twice or more in about half the tracks where its dial is up), and the
   pitched riser (eight club presets; every build, 2.6 to 3.4 a track). Batch 1
   limits both to once. Say if only one of them was the trouble.
2. **The tape brake too?** It comes three or four times a track on eight
   dub and jungle presets. I left it alone.
3. **How long should the new bass pattern stay?** I planned the peak
   only (sixteen bars, then the old phrase back). The other choice is
   that it stays until the plan next changes the bass by itself.
4. **`dubstep` is your file.** May the eight new dials be added to it,
   with nothing else in it touched?
5. **Batches 1 and 2 first, then listen?** Or all four in one go, as
   with jungle.

## 11. Files the builder will touch

- `web/crates/spacedub-core/src/music/conductor.rs`, `engine/conductor.scd`:
  `track_form`, the rank, the siren's limit, the intro and outro passes,
  where breakdowns are placed, the motif.
- `web/crates/spacedub-core/src/music/seq.rs`, `engine/seq.scd`: which
  phrase a bar plays, the triplet drop, the saved voice, the small build.
- `web/crates/spacedub-core/src/music/riddim.rs`, `engine/riddim.scd`:
  the spare phrases.
- `web/crates/spacedub-core/src/params.rs`, `engine/desk.scd`, both
  pages: the Story group and its eight dials.
- `web/crates/spacedub-core/tests/story.rs` (new), `tests/parity.rs`,
  `tests/safety.rs`, and new fixtures.
- `config/presets/*.yaml` (36 of 39), `spec.md` (a ninth batch),
  `STATE.md`.
