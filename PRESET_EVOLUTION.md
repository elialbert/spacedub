# PRESET_EVOLUTION.md

A list of dial changes, preset by preset, for the builder agent to apply.
Written on 2026-12-30 by a reading agent, from Eli's ask:

> make each preset 10-30% *more* of what it is, by identifying the dials
> that would match it well, and increasing their usage. this doesn't
> preclude decreasing some dials as well. the goal is to make each preset
> stand out from the others, and make it more of itself, more interesting,
> without getting cheesy.

Nothing here has been applied and nothing has been heard. It was made by
reading `spec.md`, `docs/LISTENING.md`, the 61 files in `config/presets/`,
the dial glosses on the panel and the parameter tables, on `main` with the
builder's uncommitted work in the tree. Every "now" value below was read
out of the preset file by a script, and every "to" value was checked
against the dial's range. 55 presets, 720 rows. Eli answered the reading's seven questions the
same day; his answers are at the end and are already in the rows.

## What the reading found

Three things explain most of the rows.

1. **A preset made from another still has its parent's desk.** Most of
   the newer presets were made as "the parent with these dials changed, so
   the two can be compared". That was right for building them and it is
   why they blur now. `hip hop`'s MC speaks through `ghost room`'s
   whispering choir and its "short dry room" has a 4.8 s spring;
   `footwork` has `dub plate`'s horn, sigh and piano; `electro` and
   `melodic techno` have `techno`'s tunnel, cloud and drone to the
   decimal; `ragga jungle` has all of `black ark`'s phasers over a break
   at 168; `deep 140`, called "space, not weight", has `pressure`'s
   console and drive. For these, **more of itself mostly means less of
   its parent**, and the rows say whose each leftover is.
2. **The starting tuning's four numbers are in twenty presets.** Odd
   cycles 41%, Phrygian 33%, Four-bar phrases 13% and Off the one 10% are
   `e1`'s, carried unchanged into presets as unlike as `pressure`,
   `ghost room` and `dub plate`. Where a preset has a reason to be
   straighter, warmer or darker, the rows move them. (On the locked bass
   styles, 6 and up, three of the four do nothing, so those are left.)
3. **Some presets lack the one thing their name promises.** `pressure`
   ("steppers pressure cooker") has Steppers at 0. `grime` has no MC.
   `club 128` has no driving hats. `broken pole` has no crackle and
   `berlin chord` no hiss. `darkpsy`'s "laser-click kick" has Kick punch
   at 0. `berlin chord`'s chord has no standing send to the echo. And
   three headers promise more than the file holds: `acid warehouse` (the
   sequence 0.92, the hats 0.85; the file has 0.8 and 0.7), `forest psy`
   (the sequence 0.74; 0.46) and `darkpsy` (the echo -16 Hz; -12.1).

## The rules these rows were held to

- **Never touched**: `e1` (his word), `plain` (the baseline the tests
  measure against), `random` (the engine writes it).
- **A light hand** on the three files that are his own saves: `dubstep`,
  `ukg bounce`, `chill hip hop`. `bare` gets six rows and keeps Between
  tracks at 0.
- **The three candidates** (`dubstep wobble`, `grime hook`, `deep 140
  space`) get exactly their parent's rows, so each still differs from its
  parent only in the bass he is being asked to compare.
- **Nothing that reaches the sub goes up**: no row raises
  `bass_shelf_db`, `bus_makeup`, `bass.fader`, `glue_makeup`, `band_trim`,
  `bus_drive` or any strip's fader, with one exception: `amapiano`'s
  organ strip is opened so that its pad can be heard. Kick rumble goes up on six presets by
  0.07 to 0.1 and each row says so; `dark rumble`'s own rumble is left,
  because it was the loudest preset in the Between-tracks low-end test.
  Five rows are sends into an effect, the only level-like rows: the two
  new ones on `berlin chord`, and 1 to 2 dB more on `nyabinghi` (hand
  drums to the spring), `mc session` (the line to the echo) and `call
  and answer` (the horn to the echo).
- **The tempo and the length are not touched**: no row is a dial of the
  timetable (Slower, Faster, Tempo pin, House tempo, Shorter songs, Gap).
- **Major keys is not touched**: the spec says it "would rewrite every
  note of a preset".
- **No more breakdowns on the house presets** ("too many drops"), and
  Breakdowns is not added to any dub preset (the spec left that for his
  word).
- **Less melodica almost everywhere** ("i'm not loving the melodica
  sound ... less cheesy"). Where the hook is the point (`call and
  answer`, `dub plate`, `steppers`) it stays, and the next-generation
  table at the end says which other instrument might take it.
- **Against cheese**: risers, pitched risers and snare rolls come *down*
  on the presets whose genre does not announce its drops (`deep house`,
  `minimal`, `amapiano`, `dub disco`, `jazz techno`, `tech house`).
  Sirens come down more often than up. Squelch stays at or under 12% on
  the roots presets, as the spec capped it.
- **Steps of the dials were respected**: a row that crosses one says so
  (Outro to 16 bars at 75%, driving hats' sixteenths above 25%, congas'
  and machine percussion's quiet hits from 50%, the tunnel tuned from
  50% and with a fifth from 75%, the cloud's octaves under 35% and over
  65%, Switch-up and Triplet drop reaching lesser drops only above 50%,
  Drop impact's octave-down first note from 50%).
- **The old retrofit budget is knowingly exceeded.** The New ground plan
  allowed two new techniques a preset and five presets a technique, and
  said of the 808 "these two and no more". That was a budget for adding
  unheard things one batch at a time. This list is a different ask, and
  several presets the spec calls "full" (`black ark`, `on-u live`,
  `space echo`, `club 128`, `liquid`) get a new technique here. The 808
  is still on no new preset.

## What applying this costs

- **The "kind" column** is the engine's own (`KIND_RIDDIM` in
  `params.rs`). **riddim**: the notes are written again, so the preset's
  dumps move (151 rows). **sound**: everything else (569 rows). Of
  those, the rows on a how-often dial (visitors, throws, brakes, sweeps,
  recede, the Story and build dials, the conductor's three biases) move
  the conductor's script, so a `perf` fixture of that preset can move
  too. A row on an effect or a tone moves no fixture.
- **Presets with fixtures in `tests/parity.rs`**, most first: `tech
  house` and `jungle dub` (14 each), `dub plate` (11), `melodic` (8),
  `piano house` (7), `deep house` (6), `dubstep` (5), `techstep`,
  `techno`, `space echo`, `pressure`, `grime hook` (4), and two or three
  each on most of the rest. `cargo test --release --test parity` names
  what moved; `STATE.md`, "Posting fixtures", says how to post again.
- **`deep night` has effect rows only**, because the three station
  fixtures mix it with `e1` and are posted by hand.
- **A sensible order**: (1) the effect and tone rows of every preset,
  which move no fixture and are most of the list; (2) the script rows;
  (3) the riddim rows, a genre at a time, posting fixtures after each.
  `pressure`'s Steppers and `ukg bounce`'s House chords are the two
  largest single rows: each has a note.
- **Each file's header** gets a line in the house style, for example:
  `# More of itself (2026-12-30, Eli: "make each preset 10-30% more of
  what it is"): <the rows in a sentence>. Not heard.` The three headers
  that disagree with their files should be made to agree, whichever way.
- A dial that goes from 0 to something joins the Between-tracks draw for
  that preset (a dial at the bottom of its range never leans). That is
  wanted here, and it is why a few leftovers go to exactly 0.

## How to read a table

"now" is the value in the file today; "(not in file)" means the file
does not name the dial and it rests at 0. "to" is the proposed value.
Each preset opens with what it is, what there is more of, and what there
is less of.


## Roots dub

### `dub plate`

**Is:** the twelve-inch arc on worn acetate: tight, then dubbed, then cavernous. **More of it:** a stronger arc and exit, more of the dub hand in the middle, a longer last room. **Less:** the leftover odd cycles and Phrygian of the starting tuning, which belong to other presets.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_arc` | 0.5 | **0.7** | sound | the arc is the preset: the main drop placed and climbed to on more tracks |
| `x_outro` | 0.5 | **0.75** | sound | 75% is where the outro becomes sixteen bars: the dub side leaves a voice at a time |
| `x_recede` | 0.6 | **0.7** | sound | the B-side hand |
| `x_strip_sweep` | 0.6 | **0.68** | sound | the B-side hand |
| `x_echo_bass` | 0.4 | **0.55** | sound | its own trick from batch 6, more often |
| `x_rit` | 0.5 | **0.65** | sound | the plate slows into the wash |
| `x_motif` | 0.6 | **0.7** | sound | a signature throw is what makes a version a version |
| `chamber.time` | 6.2 | **7** | sound | Versions stretches the last third from here: a deeper cavern |
| `spring.decay` | 3.2 | **3.6** | sound | a longer drip |
| `x_tail` | 0.45 | **0.55** | sound | the bass sags more in the long notes |
| `room_crackle` | -28 | **-26** | sound | 2 dB more acetate; still 12 dB under what he heard as a fault |
| `x_poly` | 0.414 | **0.25** | riddim | odd cycles are `odd time`'s; this one is square roots reggae |
| `x_phrygian` | 0.33 | **0.22** | riddim | warmer: fewer flat seconds |

### `black ark`

**Is:** Perry's overload: everything through phasers that ring, a hot spring, wobbling tape. **More of it:** more phaser feedback, a flanger sweep on the chords, a hotter spring, more hiss. **Less:** the MC (that is `mc session`) and the melodica.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_phase_fb` | 0.62 | **0.75** | sound | "high-feedback strip phasers" is its first line |
| `x_phaser` | 0.65 | **0.75** | sound | the hat's notches |
| `x_phase_echo` | 0.65 | **0.72** | sound | the echo return swirls too |
| `x_chorus` | 0 (not in file) | **0.3** | sound | new here, with the kind below: a slow flanger over eight bars on the chords |
| `x_chorus_kind` | 0 (not in file) | **0.8** | sound | flanger (from 67%) |
| `spring.drive` | 6.5 | **7.5** | sound | hotter into the tank |
| `spring.bright` | 0.5 | **0.58** | sound | splashier |
| `x_aux_catch` | 0.65 | **0.75** | sound | catch and hold more often |
| `x_console` | 0.5 | **0.58** | sound | the four-track pushed |
| `x_ring` | 0.15 | **0.2** | sound | a touch more metal on the repeats |
| `feel_synth` | 0.32 | **0.24** | sound | tape and wood, less synthesizer |
| `room_hiss` | -56 | **-54** | sound | 2 dB more tape; 8 dB under the fault level |
| `x_mc` | 0.55 | **0.45** | sound | leave the toasting to `mc session` |
| `x_melodica` | 0.5 | **0.42** | sound | fewer hooks; the desk is the lead |

### `nyabinghi`

**Is:** a circle of drummers in a warm room: heartbeat, talking drum, tines, strings. **More of it:** more hand percussion and looser hands, a drier and woodier room. **Less:** desk gestures, phasers, siren, anything electric.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_congas` | 0.6 | **0.7** | riddim | more of the circle |
| `x_shaker` | 0.4 | **0.5** | riddim | more of the circle |
| `x_ghosts` | 0.85 | **0.9** | riddim | the loosest drummer of any preset |
| `x_phrase4` | 0.13 | **0.3** | riddim | the bass leaves a bar for the drums to answer |
| `x_phrygian` | 0.33 | **0.15** | riddim | earthy, not eerie |
| `x_poly` | 0.414 | **0.3** | riddim | a steadier heartbeat |
| `cond_wetness` | 0.1 | **0.03** | sound | drier: a room, not a desk |
| `echo.head2` | 0.35 | **0.2** | sound | less machine in the echo |
| `x_phase_hat` | 0.25 | **0.12** | sound | hardly any phaser |
| `x_phaser` | 0.154 | **0.05** | sound | hardly any phaser |
| `x_siren` | 0.08 | **0** | sound | no siren at a grounation |
| `x_brake` | 0.15 | **0.08** | sound | hardly any tape tricks |
| `x_kick_throw` | 0.321 | **0.2** | sound | fewer desk gestures |
| `x_bass_throw` | 0.196 | **0.12** | sound | fewer desk gestures |
| `chamber.damp` | 0.68 | **0.75** | sound | a warmer, darker room |
| `spring.decay` | 3.4 | **3.8** | sound | the warm spring is its one effect: a little longer |
| `perc.send_spring` | -10 | **-8** | sound | the drums into it |
| `x_melodica` | 0.65 | **0.55** | sound | see the next-generation table: this preset most wants another lead |

### `on-u live`

**Is:** Sherwood live at the desk: catch and hold, rolls, redline, a spiralling echo. **More of it:** every desk move more often and harder; a harder drum. **Less:** melodica and horn, which soften it.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_aux_catch` | 0.82 | **0.9** | sound | its headline move |
| `x_stutter` | 0.78 | **0.85** | riddim | the 32nd rolls |
| `x_console` | 0.72 | **0.8** | sound | redline |
| `echo.shift_hz` | 15 | **17** | sound | the spiral a little steeper (the spec calls fifteen a spiral) |
| `x_gate` | 0.2 | **0.3** | sound | the gated room from 7 dB under the snare to about 5 |
| `x_kick_punch` | 0.4 | **0.5** | sound | a harder front |
| `x_drum_drive` | 0.2 | **0.28** | sound | the drums into the desk |
| `x_strip_sweep` | 0.6 | **0.72** | sound | hands on the filters |
| `x_kick_throw` | 0.55 | **0.62** | sound | more kick into the echo |
| `x_brake` | 0.72 | **0.78** | sound | more tape stops |
| `x_micro` | 0.58 | **0.65** | riddim | clicks and taps (nearly all there by 70%) |
| `cond_tension` | 0.22 | **0.3** | sound | more big gestures |
| `x_ring` | 0 (not in file) | **0.12** | sound | new here: a little metal on the repeats, African Head Charge's clang |
| `x_ring_tune` | 0 (not in file) | **0.35** | sound | a fixed pitch, not in key |
| `x_melodica` | 0.25 | **0.15** | sound | out of the way |
| `x_horn` | 0.3 | **0.2** | sound | out of the way |

### `mc session`

**Is:** the toaster and the crew over a sound system. **More of it:** the crew trading lines, some fast chat, the band receding under the voice, the selector's rewind. **Less:** every other lead (melodica, horn, sigh, chops) that talks over the MC.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_news_voices` | 0.5 | **0.65** | sound | two speakers trade more of the lines |
| `x_news_pulse` | 0.72 | **0.8** | sound | the lines open and close with the riddim |
| `x_mc_fast` | 0 (not in file) | **0.3** | sound | new here: some lines at a ragga pace (under 50% they are no closer together) |
| `x_mic_more` | 0.75 | **0.8** | sound | more of the room's voices |
| `x_recede` | 0.4 | **0.5** | sound | the band steps back under the voice |
| `cond_density` | 0.15 | **0.08** | sound | a little less band |
| `x_gate` | 0.2 | **0.28** | sound | the snare's room |
| `x_siren` | 0.55 | **0.62** | sound | sound system |
| `x_stutter` | 0.65 | **0.7** | riddim | turnaround rolls |
| `x_rewind` | 0 (not in file) | **0.25** | sound | new here: the pull-up, into the main drop only (Once a track is on) |
| `news.send_echo` | -7 | **-6** | sound | the line's tail further into the echo |
| `x_melodica` | 0.18 | **0.08** | sound | leave the top to the MC |
| `x_horn` | 0.25 | **0.15** | sound | leave the top to the MC |
| `x_sigh` | 0.15 | **0.08** | sound | leave the top to the MC |
| `x_vox` | 0.3 | **0.2** | riddim | fewer chops under a spoken line |

### `call and answer`

**Is:** a conversation: bass and its answer, hook and horn, left head and right head, two speakers. **More of it:** harder left and right, the second bass and the talking drum as more answerers, late entries. **Less:** sigh and siren, which answer nobody.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `echo.width` | 0.8 | **1** | sound | the two heads hard left and right |
| `echo.head2` | 0.7 | **0.8** | sound | the answering head louder |
| `x_kick_throw` | 0.321 | **0.42** | sound | this dial is also the second bass: another answer |
| `x_perc` | 0.25 | **0.4** | sound | the talking drum is an answerer |
| `x_news_voices` | 0.6 | **0.75** | sound | two speakers |
| `x_offbeat` | 0.2 | **0.3** | riddim | an answer comes in late |
| `x_voicing` | 0.5 | **0.6** | riddim | the chord answers itself in another spread |
| `horn.send_echo` | -9 | **-7** | sound | the answer echoes as far as the call |
| `x_motif` | 0.6 | **0.7** | sound | a signature exchange |
| `x_sigh` | 0.2 | **0.1** | sound | not part of the conversation |
| `x_siren` | 0.15 | **0.05** | sound | not part of the conversation |

### `melodic`

**Is:** harmony in bloom: walking bass, two chords always, saws, ninths, moving voicings. **More of it:** richer chords, a string-machine shimmer, a quiet held pad, a wider and brighter room. **Less:** desk tricks and crunch.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_ext9` | 0.5 | **0.65** | riddim | more ninths and elevenths |
| `x_voicing` | 0.85 | **0.9** | riddim | the voicings never sit still |
| `x_chorus` | 0 (not in file) | **0.3** | sound | new here: with the kind below, a string machine on the saws |
| `x_chorus_kind` | 0 (not in file) | **0.5** | sound | ensemble (`lovers rock`, its child, has the plain chorus) |
| `x_pad` | 0 (not in file) | **0.2** | riddim | new here: the chord held quietly under the walk |
| `x_sigh` | 0.52 | **0.6** | sound | a voice on the chord |
| `echo.width` | 0.72 | **0.82** | sound | wider |
| `chamber.time` | 4.5 | **5.2** | sound | the bloom |
| `chamber.lpf` | 2600 | **3000** | sound | the bloom, brighter |
| `feel_crunch` | 0.24 | **0.18** | sound | cleaner |
| `x_strip_sweep` | 0.256 | **0.18** | sound | harmony, not desk tricks |
| `x_brake` | 0.15 | **0.08** | sound | harmony, not desk tricks |

### `phrygian`

**Is:** desert mysticism: the flat second everywhere, a gliding bass that sags, a drone. **More of it:** more drone, a tuned resonance like sympathetic strings, a sinking echo, frame drums. **Less:** the melodica's share (see the next-generation table).

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_drone` | 0.35 | **0.5** | sound | the drone is half its mood |
| `x_b2_bass` | 0.85 | **0.92** | riddim | the flat-second pickup nearly every time |
| `x_tail` | 0.75 | **0.82** | sound | sagging tails |
| `x_tunnel` | 0 | **0.22** | sound | new here: with the tuning below, a resonance in key on the echo and chamber |
| `x_tunnel_tune` | 0.35 | **0.62** | sound | tuned to the key (50 to 75%) |
| `x_phase_chords` | 0.55 | **0.65** | sound | the dark chord phaser |
| `x_phase_rate` | 0.11 | **0.09** | sound | slower |
| `echo.shift_hz` | 0 | **-2** | sound | new here: each repeat sinks a little |
| `chamber.time` | 7.5 | **8.5** | sound | more distance |
| `x_perc` | 0.55 | **0.65** | sound | frame drum and talking drum |
| `feel_synth` | 0.55 | **0.45** | sound | toward plucked strings and tines |
| `x_poly` | 0.25 | **0.35** | riddim | a long modal cycle now and then |
| `x_melodica` | 0.82 | **0.75** | sound | a little less of the reed |

### `odd time`

**Is:** clockwork: threes and fives against four in the bass, the echo, the clicks. **More of it:** every cycle odd, more late starts, triplet stretches, a triplet main drop. **Less:** melodica and sigh.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_poly` | 0.92 | **1** | riddim | every phrase in three bars or five beats |
| `x_offbeat` | 0.55 | **0.65** | riddim | off the one |
| `x_triplets` | 0 (not in file) | **0.15** | riddim | new here: three inside four, a few stretches a riddim |
| `x_drop_trip` | 0.15 | **0.3** | sound | the main drop comes back in triplets on six tracks in ten |
| `echo.head2` | 0.75 | **0.85** | sound | the 2:3 head louder |
| `x_micro` | 0.65 | **0.7** | riddim | the five and seven clicks (all there by 70%) |
| `x_stutter` | 0.35 | **0.45** | riddim | more turnaround rolls |
| `x_congas` | 0.4 | **0.5** | riddim | more cross-rhythm |
| `x_ghosts` | 0.65 | **0.72** | riddim | ghost rims |
| `x_melodica` | 0.35 | **0.25** | sound | rhythm is the lead |
| `x_sigh` | 0.2 | **0.12** | sound | rhythm is the lead |

### `bare`

**Is:** architecture: one long note, an octave drop, a tail, an empty bar, a vast dark room. **More of it:** emptier and longer, by a little. Between tracks stays at 0, as he asked.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_phrase4` | 0.45 | **0.55** | riddim | more empty fourth bars |
| `x_octave` | 0.55 | **0.62** | riddim | deeper downbeats |
| `x_tail` | 0.55 | **0.65** | sound | longer sag |
| `chamber.time` | 9 | **10.5** | sound | a vaster room |
| `echo.hi` | 1500 | **1350** | sound | darker repeats |
| `x_sigh` | 0.28 | **0.22** | sound | the sighs rarer still |

### `lovers rock`

**Is:** soft, major, warm: electric piano, organ bubble, a seven-inch. **More of it:** more chorus, sweeter chords, a soft loose drummer, a softer echo. **Less:** every hard desk gesture.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_chorus` | 0.45 | **0.52** | sound | the electric piano's shimmer |
| `x_ext9` | 0.5 | **0.6** | riddim | sweeter chords |
| `x_sigh` | 0.52 | **0.6** | sound | a backing "ah" |
| `x_ghosts` | 0.45 | **0.55** | riddim | a soft drummer |
| `x_pocket` | 0.75 | **0.82** | riddim | the band leans together |
| `x_shaker` | 0.3 | **0.4** | riddim | a little more shaker |
| `x_drift` | 0.815 | **0.7** | sound | steadier tone |
| `echo.hi` | 3400 | **3000** | sound | softer repeats |
| `echo.drive` | 7 | **6** | sound | softer repeats |
| `room_crackle` | -30 | **-28** | sound | 2 dB more seven-inch |
| `x_kick_throw` | 0.321 | **0.2** | sound | fewer gestures |
| `x_bass_throw` | 0.196 | **0.12** | sound | fewer gestures |
| `x_reverse` | 0.15 | **0.08** | sound | no backwards voices in a love song |
| `x_melodica` | 0.72 | **0.62** | sound | a little less of the reed |

### `steppers`

**Is:** `dub plate` militant: four kicks, bass on the beat, the horn section. **More of it:** the kick pumping the bass and the echo, an open hat on the offbeat, snare rolls, more tension. **Less:** melodica.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `duck_db` | 3.5 | **4.2** | sound | the four kicks pump the bass |
| `x_space_duck` | 0 | **3** | sound | new here: and the echo breathes with them |
| `x_drive_hat` | 0 (not in file) | **0.2** | riddim | new here: the open hat on the offbeat (under 25% no sixteenths) |
| `x_kick_punch` | 0 (not in file) | **0.25** | sound | new here: a knock on the front; it takes a little from the low end, not adds |
| `x_stutter` | 0 | **0.3** | riddim | new here: militant rolls into the turns |
| `x_siren` | 0.7 | **0.75** | sound | sound system |
| `x_subject` | 0.75 | **0.82** | riddim | the bassline holds its shape |
| `cond_tension` | 0.12 | **0.2** | sound | more big gestures |
| `cond_density` | 0 | **0.1** | sound | more of the band in |
| `echo.drive` | 10 | **11** | sound | a harder echo than `dub plate` |
| `x_drop_impact` | 0.5 | **0.6** | sound | the return lands harder (from 50% the first note may go an octave down where the sub allows) |
| `x_melodica` | 0.8 | **0.65** | sound | the horn leads here |

### `digital dub`

**Is:** the 1980s digital riddim: a machine's drums, a square bass, a gated snare. **More of it:** less drummer and more machine, a clave and cowbell, stabbed square notes, a cleaner digital echo. **Less:** hand drums, melodica, tape wobble, drift.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_kit` | 0.8 | **0.88** | sound | nearly all machine |
| `x_gate` | 0.2 | **0.3** | sound | the gated snare of the decade |
| `x_machine_perc` | 0 (not in file) | **0.3** | riddim | new here: cowbell and clave, main hits only (under 50%) |
| `x_clap` | 0 (not in file) | **0.25** | sound | new here: a machine clap in the backbeat |
| `x_square_art` | 0 (not in file) | **0.25** | sound | new here: a quarter of phrases have the square as hard stabs (less low end under them, not more) |
| `feel_synth` | 0.62 | **0.78** | sound | digital |
| `feel_crunch` | 0.4 | **0.48** | sound | eight-bit grit |
| `x_ghosts` | 0.6 | **0.3** | riddim | a machine has no hands |
| `x_drift` | 0.815 | **0.55** | sound | a machine does not drift |
| `echo.wow` | 0.373 | **0.25** | sound | a digital delay |
| `echo.flutter` | 0.3 | **0.2** | sound | a digital delay |
| `echo.hi` | 2600 | **3200** | sound | brighter repeats |
| `x_perc` | 0.75 | **0.5** | sound | hand drums give way to the machine |
| `x_melodica` | 0.75 | **0.5** | sound | fewer hooks |

## Deep dub and dub techno

### `deep night`

**Is:** the night half of the station: slow, cavernous, dark. **More of it:** only dials of the effects, because the three station fixtures mix this file with `e1`. A longer room, a slower echo, a dark cloud under it.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `chamber.time` | 10.5 | **11.5** | sound | more cavern |
| `echo.smear` | 0.85 | **0.95** | sound | the echo bends more slowly |
| `x_phase_echo` | 0.45 | **0.52** | sound | the slow phased echo |
| `x_space_duck` | 3.5 | **4.5** | sound | the kick opens a hole in the room |
| `x_cloud` | 0 | **0.15** | sound | new here: a faint cloud, with the pitch below |
| `x_cloud_pitch` | 0.5 | **0.2** | sound | an octave down (under 35%) |
| `x_tail` | 0.65 | **0.72** | sound | longer sag on the long notes |

Left alone on purpose: every dial of notes or of the script. If the builder is posting the station fixtures anyway, the next things to try are Phrygian 33 to 45% and Drone 45 to 55%.

### `ghost room`

**Is:** haunted: voices recede, come back reversed, stretched, whispered, frozen. **More of it:** stretched and backwards voices, more cloud and freeze, more whisper, more hiss. **Less:** melodica and horn: hooks are not ghosts.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_mic_stretch` | 0 (not in file) | **0.3** | sound | new here: slices go by at half speed in grains |
| `x_reverse` | 0.78 | **0.85** | sound | more backwards voices |
| `x_cloud` | 0.4 | **0.5** | sound | more of the frozen cloud |
| `x_freeze` | 0.5 | **0.6** | sound | more of the frozen cloud |
| `x_news_carrier` | 0.6 | **0.68** | sound | more whisper |
| `x_sigh` | 0.78 | **0.85** | sound | the wordless voice |
| `x_tunnel` | 0.35 | **0.42** | sound | the dark pipe |
| `x_aux_catch` | 0.4 | **0.5** | sound | catch and hold |
| `echo.shift_hz` | 4.5 | **5.5** | sound | the repeats drift a little further |
| `room_hiss` | -58 | **-56** | sound | 2 dB more empty room |
| `x_phrygian` | 0.33 | **0.45** | riddim | eerier |
| `x_melodica` | 0.28 | **0.15** | sound | not a ghost |
| `x_horn` | 0.3 | **0.15** | sound | not a ghost |

### `space echo`

**Is:** the tape echo as the lead instrument. **More of it:** more feedback, wow and drive, the bass playing the echo's rhythm, more thrown into it and more band receding behind it. **Less:** melodica and sigh.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `echo.fb` | 0.55 | **0.6** | sound | longer trains (`deep 140` sits at 0.62) |
| `echo.wow` | 0.55 | **0.62** | sound | more tape |
| `echo.flutter` | 0.45 | **0.5** | sound | more tape |
| `echo.drive` | 10.5 | **11.5** | sound | more tape |
| `x_echo_bass` | 0 (not in file) | **0.35** | sound | new here: the bass comes back on the echo's three sixteenths. Made for this preset |
| `x_brake_key` | 0.4 | **0.5** | sound | the brake decides the key on half the brakes |
| `x_kick_throw` | 0.5 | **0.6** | sound | more into the echo |
| `x_bass_throw` | 0.42 | **0.47** | sound | more into the echo (the dial tops out at 0.5) |
| `x_recede` | 0.65 | **0.72** | sound | the dry band steps back and the echoes stay |
| `x_phase_echo` | 0.75 | **0.8** | sound | the phased return |
| `x_ring` | 0.2 | **0.25** | sound | a little more metal on the repeats |
| `cond_wetness` | 0.26 | **0.32** | sound | more into the effects |
| `room_hiss` | -56 | **-54** | sound | 2 dB more tape |
| `x_melodica` | 0.4 | **0.3** | sound | the echo leads |
| `x_sigh` | 0.35 | **0.25** | sound | the echo leads |

### `zion orbit`

**Is:** weightless: slow phasers, a crystalline room, a shimmer cloud, a gliding bass. **More of it:** more lines with no drums, a longer room, a rising echo, more cloud, a lighter kick. **Less:** siren, melodica, drop impact: nothing lands hard in orbit.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_beatless` | 0.2 | **0.28** | riddim | more weightless lines |
| `x_cloud` | 0.55 | **0.65** | sound | more shimmer |
| `x_freeze` | 0.6 | **0.7** | sound | more shimmer held |
| `chamber.time` | 12 | **13.5** | sound | vaster |
| `x_phase_rate` | 0.09 | **0.075** | sound | slower sweeps |
| `echo.shift_hz` | 5.5 | **7** | sound | the repeats rise a little faster |
| `x_drone` | 0.6 | **0.68** | sound | bowed glass |
| `x_poly` | 0.55 | **0.62** | riddim | odd cycles: no ground under it |
| `x_key` | 0.25 | **0.3** | sound | the held chord leads a key change a little more often |
| `feel_deep` | 0.65 | **0.55** | sound | a lighter kick and brighter filters (it is at the built-in 0.65) |
| `x_drop_impact` | 0.5 | **0.35** | sound | softer landings |
| `x_siren` | 0.4 | **0.25** | sound | earthbound |
| `x_melodica` | 0.45 | **0.35** | sound | earthbound |

### `tunnel dread`

**Is:** The Bug's weight: slow, Phrygian, folded bass in a concrete tunnel, the desk in the red. **More of it:** more tunnel, redline, fold and rumble; giants' voices; a harder return. **Less:** sweeps and sighs.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_tunnel` | 0.78 | **0.85** | sound | more concrete |
| `x_console` | 0.75 | **0.82** | sound | further into the red |
| `x_fold` | 0.72 | **0.8** | sound | more snarl |
| `x_rumble` | 0.35 | **0.42** | sound | more under the kick: low end, so a small step |
| `x_space_duck` | 7.5 | **8.2** | sound | heavier ducked air |
| `x_ring` | 0.15 | **0.2** | sound | the repeats more metal |
| `echo.drive` | 12 | **13** | sound | a dirtier echo |
| `feel_crunch` | 0.52 | **0.58** | sound | dirtier |
| `x_news_formant` | 0.6 | **0.7** | sound | more lines said by giants |
| `x_drop_impact` | 0.6 | **0.7** | sound | the return lands harder |
| `x_phrygian` | 0.9 | **1** | riddim | always |
| `x_b2_bass` | 0.85 | **0.9** | riddim | the flat second nearly every phrase |
| `x_strip_sweep` | 0.35 | **0.25** | sound | nothing so polite as a sweep |
| `x_sigh` | 0.35 | **0.28** | sound | fewer sighs |

### `pressure`

**Is:** a steppers pressure cooker: fast, dense, crunchy, ducked hard. **More of it:** actual steppers kicks on half the riddims, the drum bus (compression is pressure), harder ducking, more fold and console. **Less:** melodica and horn, empty bars, odd cycles.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_steppers` | 0 (not in file) | **0.5** | riddim | new here: it is called steppers and has none; four kicks on about half the riddims. The largest change in this file: see the note |
| `x_drum_squash` | 0 (not in file) | **0.25** | sound | new here: the drums through the bus (it takes from the sub, not adds) |
| `x_drum_drive` | 0 (not in file) | **0.15** | sound | new here |
| `duck_db` | 5.5 | **6** | sound | the top of the dial |
| `x_space_duck` | 6 | **7** | sound | the kick punches the air |
| `x_kick_punch` | 0.3 | **0.42** | sound | a harder front |
| `x_fold` | 0.55 | **0.65** | sound | more snarl |
| `x_console` | 0.45 | **0.55** | sound | console push |
| `x_stutter` | 0.45 | **0.55** | riddim | more rolls |
| `cond_density` | 0.2 | **0.28** | sound | denser |
| `x_poly` | 0.414 | **0.2** | riddim | straight |
| `x_phrase4` | 0.13 | **0.05** | riddim | no empty bars |
| `x_melodica` | 0.22 | **0.12** | sound | no room for it |
| `x_horn` | 0.32 | **0.25** | sound | no room for it |

**Steppers at 50% is the recommendation** (Eli asked what it should be). At 0 the name is not true; at 100% it would be `steppers` played fast and every riddim would have the same kick. At a half, about one riddim in two has four kicks and the rest keep the kicks they were dealt, so the preset keeps its variety and gains the thing it is named for. What separates it from `steppers` is everything else: fast, dense, crunchy, the drum bus, a pulse bass. `x_steppers` deals the day again and moves `pressure`'s four fixtures (one of them has every dial set). `grime`, `dubstep` and `deep 140` were made from this file but do not read it: they are not affected.

### `berlin chord`

**Is:** Basic Channel: one metal chord, its echo, hiss, a pumping room, no visitors. **More of it:** the chord sent into the echo and chamber on every hit (it has no standing send now), hiss, more pump, a slower phased echo. **Less:** change.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `stab.send_echo` | -60 | **-16** | sound | new here: every chord leaves a trail, which is the genre. Now only the conductor's throws reach the echo |
| `stab.send_chamber` | -60 | **-14** | sound | new here: and a tail in the room |
| `room_hiss` | -70 | **-58** | sound | new here: dub techno's hiss, 12 dB under the fault level |
| `echo.fb` | 0.55 | **0.6** | sound | longer trails |
| `echo.shift_hz` | 2.8 | **3.5** | sound | the barber pole a little faster |
| `x_chorus` | 0.2 | **0.28** | sound | the chorused chord |
| `x_phase_echo` | 0.2 | **0.3** | sound | the trail moves |
| `x_phase_rate` | 0.08 | **0.06** | sound | slowly |
| `x_pump` | 3 | **3.8** | sound | the breathing |
| `x_space_duck` | 6.5 | **7.2** | sound | the breathing |
| `x_cloud` | 0.42 | **0.5** | sound | the shimmer |
| `x_subject` | 0.7 | **0.8** | riddim | the pulse holds its shape |
| `feel_restless` | 0.35 | **0.28** | riddim | hypnotic |
| `x_strip_sweep` | 0.4 | **0.3** | sound | fewer events |

The two sends add level on the returns, not on the sub (both returns are high-passed at 150 Hz). Listen first on the dev engine: if the echo fills up, -18 is the next step.

### `broken pole`

**Is:** Pole: a broken filter's crackle, clicks in five and seven, a spiralling echo, frozen grains. **More of it:** the crackle itself (it has none), more freeze, odder and emptier phrases, a jumpier echo. **Less:** nothing much: it is already spare.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `room_crackle` | -80 | **-26** | sound | new here: the crackle is what Pole is named for. 12 dB under the fault level |
| `room_hiss` | -70 | **-62** | sound | a little air with it |
| `x_cloud` | 0.72 | **0.8** | sound | more grains |
| `x_poly` | 0.72 | **0.8** | riddim | odd cycles |
| `x_phrase4` | 0.35 | **0.42** | riddim | more empty bars |
| `feel_sparse` | 0.68 | **0.72** | riddim | emptier |
| `echo.shift_hz` | -8.5 | **-10** | sound | a steeper downward spiral |
| `echo.smear` | 0.18 | **0.14** | sound | the echo time jumps rather than bends |
| `x_reverse` | 0.5 | **0.6** | sound | more backwards slices |
| `x_recede` | 0.45 | **0.55** | sound | the dry sound drops away |
| `feel_crunch` | 0.25 | **0.32** | sound | a little more fracture |
| `x_drift` | 0.85 | **0.95** | sound | nothing sits still |
| `x_beatless` | 0 (not in file) | **0.12** | riddim | new here: now and then a line with no drums at all |

### `biokinetics`

**Is:** Porter Ricks under water: a fourteen-second room, a large cavity, a cloud an octave down, a drone, pressure. **More of it:** longer and more muffled, more pump, more seasick. **Less:** change.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `chamber.time` | 14.5 | **16** | sound | deeper water |
| `chamber.lpf` | 1850 | **1650** | sound | more muffled |
| `echo.hi` | 1800 | **1600** | sound | more muffled |
| `x_tunnel` | 0.65 | **0.72** | sound | the cavity |
| `x_freeze` | 0.82 | **0.88** | sound | the cloud held |
| `x_pump` | 2 | **3** | sound | the pressure wave on the chords |
| `x_space_duck` | 5 | **6** | sound | and on the room |
| `x_rumble` | 0.4 | **0.48** | sound | more under the kick: low end, so a small step |
| `x_phase_echo` | 0.5 | **0.58** | sound | slow currents |
| `echo.wow` | 0.55 | **0.62** | sound | seasick |
| `room_hiss` | -70 | **-60** | sound | new here: a little surface noise |
| `feel_restless` | 0.3 | **0.25** | riddim | slower to change |

## Downtempo and ambient

### `trip hop`

**Is:** Bristol: a sampled break slowed down, a heavy sub, a pad, a dark long room. **More of it:** more record (grit, squash, crackle, a mixer's drive), a string machine on the pad, a deeper bass. **Less:** its parent's dub phasers and tunnel, melodica and horn.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_break_grit` | 0.6 | **0.68** | sound | more old sampler |
| `x_drum_squash` | 0.5 | **0.55** | sound | more glue |
| `x_break_swing` | 0.35 | **0.4** | riddim | a lazier head-nod |
| `room_crackle` | -26 | **-24** | sound | 2 dB more record |
| `x_console` | 0 | **0.3** | sound | new here: the mix through a mixer pushed a little |
| `x_chorus` | 0 (not in file) | **0.2** | sound | new here: with the kind below, a string machine on the pad |
| `x_chorus_kind` | 0 (not in file) | **0.5** | sound | ensemble |
| `x_pad` | 0.5 | **0.58** | riddim | more of the pad |
| `feel_deep` | 0.8 | **0.85** | sound | heavier |
| `x_tail` | 0.45 | **0.55** | sound | the sub sags |
| `x_phrygian` | 0.33 | **0.45** | riddim | darker |
| `x_phase_echo` | 0.82 | **0.6** | sound | `ghost room`'s phaser, less of it |
| `x_phaser` | 0.55 | **0.35** | sound | `ghost room`'s phaser, less of it |
| `x_tunnel` | 0.35 | **0.2** | sound | `ghost room`'s pipe, less of it |
| `x_melodica` | 0.28 | **0.12** | sound | not here |
| `x_horn` | 0.3 | **0.2** | sound | not here |

### `hip hop`

**Is:** boom bap: a squashed gritty break, piano stabs, chops, an MC, a short dry room. **More of it:** drier, a knock on the kick, more chops and piano, an MC who sounds like an MC. **Less:** the haunted room it was made from: the long spring, the phasers, the smeared whispering choir of `ghost room`'s vocoder.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_news_smear` | 0.85 | **0.4** | sound | the MC still has `ghost room`'s choir: halve it |
| `x_news_ensemble` | 0.55 | **0.2** | sound | and its string machine |
| `x_news_carrier` | 0.6 | **0.3** | sound | and its whisper |
| `x_news_voices` | 0.3 | **0.5** | sound | a second MC instead |
| `x_mc` | 0.6 | **0.68** | sound | more bars |
| `x_mc_fast` | 0 (not in file) | **0.2** | sound | new here: a few lines at double pace |
| `x_kick_punch` | 0 (not in file) | **0.3** | sound | new here: the boom |
| `x_drum_snap` | 0.4 | **0.45** | sound | more crack through the squash |
| `x_vox` | 0.55 | **0.62** | riddim | more chops |
| `x_piano` | 0.5 | **0.58** | sound | more piano |
| `x_ghosts` | 0.3 | **0.4** | riddim | the drummer's hands |
| `x_switch` | 0.25 | **0.4** | sound | a beat switch at the main drop on eight tracks in ten |
| `cond_wetness` | 0.05 | **-0.05** | sound | dry |
| `spring.decay` | 4.8 | **2.5** | sound | a short spring: it has `ghost room`'s 4.8 s |
| `echo.wow` | 0.58 | **0.4** | sound | a steadier echo |
| `echo.smear` | 0.75 | **0.5** | sound | a steadier echo |
| `x_phase_hat` | 0.55 | **0.3** | sound | less phaser |
| `x_phase_echo` | 0.3 | **0.15** | sound | less phaser |
| `x_recede` | 0.5 | **0.35** | sound | the beat stays in front |
| `x_melodica` | 0.28 | **0.1** | sound | not here |

### `chill hip hop`

**Is:** beats to relax to: wobbling tape, crackle, a chorused electric piano, soft swung drums. **A light hand:** this file is his save. **More of it:** more wow, jazzier chords, softer hands. **Less:** siren and sweeps.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `echo.wow` | 0.8 | **0.85** | sound | more cassette |
| `x_chorus` | 0.55 | **0.6** | sound | more shimmer on the keys |
| `x_ext9` | 0.7 | **0.8** | riddim | jazzier |
| `x_voicing` | 0.45 | **0.6** | riddim | the chord moves under the hand |
| `x_pad` | 0.35 | **0.42** | riddim | a little more pad |
| `x_ghosts` | 0.3 | **0.4** | riddim | softer hands |
| `x_break_swing` | 0.5 | **0.55** | riddim | lazier |
| `cond_tension` | -0.2 | **-0.28** | sound | calmer |
| `x_siren` | 0.228 | **0.1** | sound | nothing alarming |
| `x_strip_sweep` | 0.4 | **0.3** | sound | fewer events |
| `x_ring` | 0.568 | **0.1** | sound | the ring modulator was at 57%, the highest of any preset: "probably accident" (Eli). A tenth leaves a faint ring on the repeats; `x_ring_tune` stays |

### `psydub`

**Is:** where psy meets dub: a slow one-drop under an arpeggio in threes, supersaws, squelches, a key change. **More of it:** more arpeggio and squelch, a crystalline tuned tunnel, tribal hand drums, alien voices, a livelier phaser than its parent. **Less:** nothing.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_arp` | 0.6 | **0.68** | riddim | the arpeggio in more blocks, a little louder |
| `x_squelch` | 0.2 | **0.28** | sound | the genre's squelch (the 12% cap was for the roots presets) |
| `x_tunnel` | 0 | **0.2** | sound | new here, with the tuning below |
| `x_tunnel_tune` | 0.35 | **0.8** | sound | tuned three octaves up with the fifth on the right (above 75%): crystalline |
| `x_perc` | 0.25 | **0.45** | sound | tribal hand drums |
| `x_congas` | 0 (not in file) | **0.3** | riddim | new here: main hits only (under 50%) |
| `x_phase_rate` | 0.09 | **0.14** | sound | livelier than `zion orbit`'s slow sweep |
| `x_phase_echo` | 0.55 | **0.65** | sound | the echo swirls |
| `x_build_filter` | 0.7 | **0.78** | sound | the breakdowns open wider |
| `x_key` | 0.3 | **0.35** | sound | a little more often |
| `x_mic_stretch` | 0 (not in file) | **0.3** | sound | new here: stretched voices |
| `x_news_formant` | 0.3 | **0.45** | sound | alien mouths |

### `ambient dub`

**Is:** the ghost room without drums: drone, pad, cloud, the echo ringing in key. **More of it:** fewer drums still, more drone, pad and cloud, a longer room, slower to change. **Less:** every visitor that is an event.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_beatless` | 0.85 | **0.9** | riddim | nine lines in ten with no drums |
| `x_drone` | 0.6 | **0.7** | sound | more |
| `x_pad` | 0.6 | **0.68** | riddim | more |
| `x_super` | 0.2 | **0.28** | sound | a little more supersaw in the pad |
| `x_chorus` | 0.35 | **0.42** | sound | the ensemble |
| `x_cloud` | 0.7 | **0.78** | sound | more |
| `x_freeze` | 0.5 | **0.62** | sound | held longer |
| `x_ring` | 0.2 | **0.25** | sound | the repeats ring |
| `chamber.time` | 8.2 | **10** | sound | a longer room |
| `x_tail` | 0.45 | **0.6** | sound | the long bass notes sink |
| `x_mic_stretch` | 0 (not in file) | **0.4** | sound | new here: stretched voices |
| `feel_restless` | 0.78 | **0.6** | riddim | slower to change |
| `x_melodica` | 0.28 | **0.12** | sound | an event |
| `x_horn` | 0.3 | **0.15** | sound | an event |
| `x_siren` | 0.38 | **0.15** | sound | an event |
| `x_vox` | 0.4 | **0.25** | riddim | fewer chops |
| `x_strip_sweep` | 0.75 | **0.5** | sound | fewer moves |
| `x_kick_throw` | 0.55 | **0.3** | sound | there is seldom a kick to throw |

## House and garage

### `deep house`

**Is:** warm and long: round sub, a reese over it, electric piano ninths, a soft clap, a long room. **More of it:** the reese moving slowly, more chorus, a longer warmer room, a rounder kick. **Less:** the risers and the roll: deep house does not announce its drops. Melodic is his own setting and is left. No more breakdowns ("too many drops").

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_reese_move` | 0 (not in file) | **0.3** | sound | new here: the reese's filter rides each note, gently |
| `x_chorus` | 0.2 | **0.3** | sound | the electric piano |
| `chamber.time` | 2.6 | **3.2** | sound | the long warm room |
| `chamber.lpf` | 4500 | **4000** | sound | warmer |
| `x_pump` | 5 | **5.5** | sound | the chords breathe |
| `x_shuffle` | 0.45 | **0.5** | riddim | a little more swing |
| `x_ghosts` | 0.25 | **0.32** | riddim | a hand on the drums |
| `feel_deep` | 0.55 | **0.6** | sound | deeper |
| `x_kick_punch` | 0.35 | **0.28** | sound | a rounder kick |
| `x_sigh` | 0.3 | **0.38** | sound | a soulful "ah" |
| `x_riser` | 0.25 | **0.15** | sound | quieter |
| `x_pitch_riser` | 0.25 | **0.15** | sound | quieter |
| `x_snare_build` | 0.15 | **0.08** | sound | hardly a roll |

### `piano house`

**Is:** the bright one: a hard busy piano, a tune in the bass, a lift. **More of it:** more lift in tempo and key, more piano, brighter hats, a gated clap, more chops. **Less:** phaser.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_lift` | 0.5 | **0.65** | sound | the tempo lift |
| `x_key` | 0.2 | **0.3** | sound | the main drop comes back higher on six tracks in ten |
| `x_key_move` | 0 | **0.25** | sound | a tone or a minor third |
| `x_piano` | 0.9 | **0.95** | sound | all piano |
| `x_voicing` | 0.6 | **0.7** | riddim | the chords move about the keyboard |
| `x_drive_hat` | 0.6 | **0.68** | riddim | brighter top |
| `x_shaker` | 0.35 | **0.42** | riddim | brighter top |
| `x_vox` | 0.45 | **0.52** | riddim | more chops |
| `x_gate` | 0 (not in file) | **0.15** | sound | new here: a little gated room on the clap |
| `feel_crunch` | 0.3 | **0.36** | sound | the sampler |
| `x_pump` | 3 | **3.5** | sound | a little more pump |
| `x_phase_hat` | 0.3 | **0.2** | sound | cleaner |

Not Warm grit here even once it is heard: it takes 68 dB off the piano above 6 kHz, and this piano is meant to be bright and hard.

### `tech house`

**Is:** negative space: a short hard kick, a rolling bass, one metal stab, tension. **More of it:** more crack and duck, a moving hat, a grittier bass, a signature move. **Less:** risers. The spec trimmed its percussion on purpose, and he found it had too many drops: nothing is added to either.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_drum_snap` | 0.5 | **0.6** | sound | more crack through the squash |
| `duck_db` | 5 | **5.5** | sound | the kick clears the bass |
| `x_space_duck` | 8 | **8.5** | sound | and the room |
| `x_phaser` | 0.25 | **0.35** | sound | the hat's notches move |
| `x_chord_fm` | 0.7 | **0.78** | sound | the one stab, more metal |
| `x_fold` | 0.15 | **0.25** | sound | grit on the roll |
| `x_motif` | 0.3 | **0.45** | sound | a move that belongs to the track |
| `x_micro` | 0.25 | **0.2** | riddim | more space |
| `x_riser` | 0.65 | **0.55** | sound | less announcement |
| `x_pitch_riser` | 0.55 | **0.45** | sound | less announcement |

### `club 128`

**Is:** peak time: full drive, the most pump of any preset, gleaming stabs, a DJ's filter. **More of it:** the pump at its most, driving hats (it has none), more filter, a tempo lift, straighter time. **Less:** melodica, horn and hand drums.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_pump` | 4.5 | **5.5** | sound | "max sidechain pump": the most of any preset |
| `x_space_duck` | 8.5 | **9** | sound | the top of the dial |
| `x_drive_hat` | 0 (not in file) | **0.35** | riddim | new here: an open hat on the offbeat and some sixteenths. A club preset without them |
| `x_strip_sweep` | 0.7 | **0.8** | sound | the DJ's filter |
| `x_build_filter` | 0.7 | **0.78** | sound | the DJ's filter |
| `x_lift` | 0 (not in file) | **0.4** | sound | new here: faster after the main drop |
| `x_key` | 0.2 | **0.25** | sound | a little more often |
| `x_chord_fm` | 0.65 | **0.72** | sound | the gleam |
| `x_machine_perc` | 0.3 | **0.4** | riddim | more of the main hits (still under 50%) |
| `x_kick_punch` | 0.55 | **0.62** | sound | harder |
| `x_shuffle` | 0.35 | **0.25** | riddim | straighter: Detroit drive |
| `x_perc` | 0.35 | **0.25** | sound | out of the way |
| `x_melodica` | 0.15 | **0.05** | sound | out of the way |
| `x_horn` | 0.2 | **0.1** | sound | out of the way |

### `ukg bounce`

**Is:** two-step: a swung break, ghost notes everywhere, an off-the-one bass, pitched voices. **A light hand:** this file is his save. **More of it:** shuffle on top of the swing, chords as a riff (it has no riff), more chops, a garage MC's pace.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_shuffle` | 0 | **0.25** | riddim | new here: Shuffle works on a break and adds to its swing |
| `x_house_chords` | 0 | **0.35** | riddim | new here: the stab as a two-bar riff. See the note |
| `x_riff_busy` | 0 | **0.45** | riddim | the 3-3-2 and offbeat riffs |
| `x_vox` | 0.45 | **0.55** | riddim | the chopped vocal is the genre |
| `x_mc_fast` | 0 | **0.25** | sound | new here: some lines at pace |
| `x_switch` | 0.6 | **0.7** | sound | a second bassline on lesser drops too |
| `x_pump` | 2.5 | **3** | sound | a little more bounce |

`x_house_chords` changes what the stab plays on every track: the biggest step here. If it is too much for a file that is his, skip that row and the one under it.

### `minimal`

**Is:** tech house with most of it taken out: clicks for percussion, a rare stab, a very short room, long tracks. **More of it:** take more out: the builds, the roll, the riser; a softer clap; a tiny blip. **Less:** almost everything.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_riser` | 0.3 | **0.1** | sound | minimal does not announce |
| `x_pitch_riser` | 0.2 | **0.05** | sound | minimal does not announce |
| `x_snare_build` | 0.4 | **0.15** | sound | hardly a roll |
| `x_stutter` | 0.2 | **0.1** | riddim | hardly a roll |
| `x_drop_impact` | 0.8 | **0.5** | sound | a smaller landing |
| `x_clap` | 0.6 | **0.5** | sound | softer |
| `x_clap_ease` | 0.7 | **0.8** | sound | softer |
| `x_house_chords` | 0.2 | **0.15** | riddim | the stab rarer |
| `x_strip_sweep` | 0.8 | **0.6** | sound | fewer moves |
| `cond_density` | 0.1 | **0** | sound | less of the band |
| `feel_sparse` | 0.45 | **0.5** | riddim | sparser |
| `x_phaser` | 0.6 | **0.7** | sound | the hat through the phaser is its colour |
| `x_ghosts` | 0.35 | **0.45** | riddim | micro-swing in the hands |
| `x_subject` | 0.7 | **0.8** | riddim | the bass holds one idea |
| `x_squelch` | 0 | **0.08** | sound | new here: a tiny blip now and then |

### `jazz techno`

**Is:** `minimal` played by hands: an electric piano riff, beeps in threes, a square bass, a one-note vocoder. **More of it:** looser hands, richer chords, a chorus on the piano, more vocoder on one note, a stabbed square. **Less:** its parent's phasers and clicks, and the builds.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_ghosts` | 0.35 | **0.5** | riddim | played |
| `x_arp` | 0.6 | **0.68** | riddim | the beeps |
| `x_ext9` | 0.9 | **0.95** | riddim | jazz |
| `x_voicing` | 0.8 | **0.88** | riddim | jazz |
| `x_riff_busy` | 0.5 | **0.6** | riddim | a busier hand |
| `x_chorus` | 0 (not in file) | **0.25** | sound | new here: the electric piano's chorus |
| `x_mc` | 0.7 | **0.78** | sound | the vocoder often |
| `x_news_carrier` | 0.3 | **0.45** | sound | on one note |
| `x_news_freeze` | 0.6 | **0.68** | sound | in held vowels |
| `x_square_art` | 0 (not in file) | **0.3** | sound | new here: the square as a stabbed hook in a third of phrases |
| `x_phaser` | 0.6 | **0.4** | sound | `minimal`'s colour, less |
| `x_phase_hat` | 0.7 | **0.5** | sound | `minimal`'s colour, less |
| `x_micro` | 0.5 | **0.35** | riddim | `minimal`'s clicks, fewer |
| `x_riser` | 0.3 | **0.15** | sound | less announcement |
| `x_snare_build` | 0.4 | **0.25** | sound | less announcement |

### `dub disco`

**Is:** disco dubbed: congas, open hats, a major key, a long loud echo, the dub hand on the builds. **More of it:** the dub hand between the builds too (it has almost none), a phaser on the chords, more congas and chops. **Less:** risers.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_recede` | 0.2 | **0.35** | sound | the dry band drops and the echoes stay: the dub in dub disco |
| `x_kick_throw` | 0 | **0.25** | sound | new here: things thrown into the echo |
| `x_bass_throw` | 0.14 | **0.25** | sound | more thrown into the echo |
| `x_echo_bass` | 0 (not in file) | **0.3** | sound | new here: the bass on the echo's rhythm after a dub drop |
| `x_dub_build` | 0.8 | **0.9** | sound | the breath keeps its echo |
| `x_phase_chords` | 0.4 | **0.5** | sound | the disco phaser |
| `x_chorus` | 0.35 | **0.42** | sound | the string machine |
| `x_congas` | 0.7 | **0.78** | riddim | more |
| `x_drive_hat` | 0.6 | **0.68** | riddim | the open hat |
| `x_vox` | 0.3 | **0.4** | riddim | more chops |
| `x_key` | 0.4 | **0.45** | sound | nearly every main drop lifts |
| `x_riser` | 0.25 | **0.15** | sound | the echo does this job |
| `x_pitch_riser` | 0.25 | **0.15** | sound | the echo does this job |

### `amapiano`

**Is:** the log drum in front of a soft, often absent kick, shakers, long intros. **More of it:** the kick thinner in the later thirds, less pump (a soft kick pumps less), more chant, a longer breath before the log drum lands. **Less:** risers, rolls, open hats, clap.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_kick_ver` | 0.8 | **0.9** | sound | the versions thin the kick more often |
| `x_pump` | 5 | **4** | sound | a soft kick pumps softly |
| `x_space_duck` | 6 | **5** | sound | a soft kick pumps softly |
| `x_drop_gap` | 0.35 | **0.5** | sound | a breath of a beat before the log drum comes back |
| `x_congas` | 0.5 | **0.58** | riddim | more |
| `x_vox` | 0.3 | **0.4** | riddim | chants |
| `x_chorus` | 0.2 | **0.28** | sound | the keys |
| `x_switch` | 0.6 | **0.7** | sound | the log drum's figure changes at lesser drops too |
| `x_drive_hat` | 0.45 | **0.3** | riddim | the shaker leads, not the open hat |
| `x_clap` | 0.5 | **0.4** | sound | lighter |
| `x_riser` | 0.25 | **0.12** | sound | not this genre |
| `x_pitch_riser` | 0.25 | **0.12** | sound | not this genre |
| `x_snare_build` | 0.15 | **0.05** | sound | not this genre |
| `organ.fader` | -60 | **-8** | sound | the pad plays on the organ's strip and the strip was shut, so the file's Pad at 50% was silent. `melodic techno` opened its own to -4 for the same reason |
| `x_pad` | 0.5 | **0.6** | riddim | and a little more of it now that it is heard |

The organ's bubble comes back with the strip: `deep house` had it shut. The pad has nothing under 150 Hz, so this is not a row that reaches the sub. If the bubble on the offbeats fights the log drum, the answer is a way in for the pad without the bubble (the same wish `docs/LISTENING.md` already records for `melodic techno`), not a lower fader. Measure the organ strip before and after.

## Techno

### `techno`

**Is:** his dub techno: hypnotic four on the floor, a tunnel, a frozen cloud, builds that are all filter and room. **More of it:** more tunnel and metal, the offbeat open hat, a little more rumble, slower to change. **Less:** rolls (its builds have none), hand drums, sighs.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_tunnel` | 0.58 | **0.65** | sound | more pipe |
| `x_chord_fm` | 0.72 | **0.78** | sound | the dub chord, more metal |
| `x_drive_hat` | 0.13 | **0.25** | riddim | the open hat on the offbeat, without the sixteenths (those start above 25%) |
| `x_rumble` | 0.25 | **0.35** | sound | more under the kick: low end, so a small step |
| `x_phase_hat` | 0.5 | **0.58** | sound | the hat sweeps |
| `x_subject` | 0.65 | **0.75** | riddim | the bass holds its idea |
| `feel_restless` | 0.735 | **0.62** | riddim | hypnotic |
| `x_stutter` | 0.55 | **0.4** | riddim | fewer rolls |
| `x_perc` | 0.25 | **0.15** | sound | out |
| `x_sigh` | 0.306 | **0.2** | sound | out |

### `dark rumble`

**Is:** the rumble: a cavern under the kick, a dark sequence, relentless hats, pumped air. **More of it:** darker filters, more tunnel, cloud and drone, more Phrygian. Rumble itself stays at 88%: it was the loudest preset in the low-end test. **Less:** rolls, MC, hand drums.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `feel_deep` | 0.52 | **0.6** | sound | every filter lower |
| `chamber.lpf` | 2400 | **2100** | sound | a darker room |
| `x_tunnel` | 0.65 | **0.72** | sound | more concrete |
| `x_cloud` | 0.48 | **0.55** | sound | the dark cloud |
| `x_drone` | 0.55 | **0.62** | sound | more drone |
| `x_fold` | 0.42 | **0.5** | sound | the bass snarls |
| `x_space_duck` | 8.8 | **9** | sound | the top of the dial |
| `x_phrygian` | 0.78 | **0.88** | riddim | darker |
| `x_b2_bass` | 0.68 | **0.75** | riddim | darker |
| `feel_restless` | 0.4 | **0.33** | riddim | relentless |
| `x_stutter` | 0.62 | **0.45** | riddim | fewer rolls |
| `x_mc` | 0.25 | **0.15** | sound | fewer words |
| `x_perc` | 0.18 | **0.1** | sound | out |

### `acid warehouse`

**Is:** peak-hour acid: a screaming sequence, a folded bass, fast phasers, rolls. **More of it:** the sequence and hats back up to what its own header says (0.92 and 0.85; the file has 0.8 and 0.7), a drum machine and a gated clap in a warehouse, more squelch. **Less:** siren.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_seq` | 0.8 | **0.88** | riddim | the header promises 0.92 |
| `x_drive_hat` | 0.7 | **0.8** | riddim | the header promises 0.85 |
| `x_squelch` | 0.65 | **0.72** | sound | more snarl in the line |
| `x_kit` | 0 (not in file) | **0.35** | sound | new here: the snare and hats toward a drum machine |
| `x_clap` | 0 (not in file) | **0.3** | sound | new here: a clap in the backbeat |
| `x_gate` | 0 (not in file) | **0.2** | sound | new here: the warehouse on the snare |
| `x_snare_build` | 0.5 | **0.6** | sound | the roll into the drop |
| `x_phase_fb` | 0.75 | **0.8** | sound | the phasers ring |
| `x_console` | 0.55 | **0.62** | sound | hotter |
| `feel_crunch` | 0.45 | **0.5** | sound | hotter |
| `x_tunnel` | 0.45 | **0.5** | sound | the pipe |
| `x_siren` | 0.65 | **0.55** | sound | a little less rave siren |
| `x_sigh` | 0.05 | **0** | sound | out |

### `melodic techno`

**Is:** the arpeggio, the supersaw pad, long breakdowns, a key lift. **More of it:** more saw, three octaves, a string machine on the pad, a bigger brighter hall, more chords, a tempo lift. **Less:** what it kept from `techno`: tunnel, metal, fold, drone, Phrygian.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_super` | 0.5 | **0.6** | sound | more saw |
| `x_arp_span` | 0.5 | **0.7** | riddim | three octaves (from 67%) |
| `x_chorus` | 0 (not in file) | **0.25** | sound | new here: with the kind below, strings on the pad |
| `x_chorus_kind` | 0 (not in file) | **0.5** | sound | ensemble |
| `x_pump` | 4 | **5** | sound | the pad breathes |
| `x_lift` | 0 (not in file) | **0.4** | sound | new here: faster after the main drop |
| `x_ext9` | 0.82 | **0.9** | riddim | richer |
| `x_voicing` | 0.68 | **0.78** | riddim | richer |
| `feel_melodic` | 0.5 | **0.6** | riddim | more chords |
| `chamber.time` | 7.5 | **8.5** | sound | a bigger hall than `techno`'s |
| `chamber.lpf` | 2600 | **3200** | sound | and brighter |
| `echo.shift_hz` | -3.2 | **2** | sound | the repeats rise, where `techno`'s sink |
| `x_tunnel` | 0.3 | **0.15** | sound | `techno`'s |
| `x_chord_fm` | 0.35 | **0.25** | sound | `techno`'s |
| `x_fold` | 0.15 | **0.05** | sound | `techno`'s |
| `x_drone` | 0.645 | **0.45** | sound | `techno`'s |
| `x_freeze` | 0.85 | **0.6** | sound | `techno`'s |
| `x_phrygian` | 0.25 | **0.15** | riddim | brighter |

### `electro`

**Is:** machine funk: the electro break on a drum machine, cowbell and toms, a plucked square bass, a vocoder. **More of it:** more machine percussion, a gated snare, a robot on one note, stabbed bass, zaps. **Less:** `techno`'s fog: the tunnel, cloud, drone and long room it was made with.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_machine_perc` | 0.6 | **0.7** | riddim | the whole figure |
| `x_gate` | 0 (not in file) | **0.25** | sound | new here: the gated snare |
| `x_mc` | 0.5 | **0.6** | sound | more vocoder |
| `x_news_carrier` | 0 (not in file) | **0.5** | sound | new here: half the lines on one note or as breath: the robot |
| `x_news_formant` | 0 (not in file) | **0.2** | sound | new here: a giant or a child now and then |
| `x_square_art` | 0 (not in file) | **0.35** | sound | new here: the square as funk stabs |
| `x_bass_layer` | 0.45 | **0.55** | sound | more of the square |
| `x_arp` | 0.2 | **0.3** | riddim | the arpeggio a little more often |
| `x_squelch` | 0.12 | **0.2** | sound | zaps |
| `cond_wetness` | 0.22 | **0.1** | sound | drier |
| `chamber.time` | 7.5 | **5** | sound | a shorter room |
| `x_tunnel` | 0.58 | **0.3** | sound | `techno`'s |
| `x_cloud` | 0.55 | **0.3** | sound | `techno`'s |
| `x_drone` | 0.645 | **0.3** | sound | `techno`'s |
| `x_freeze` | 0.85 | **0.5** | sound | `techno`'s |
| `x_rumble` | 0.25 | **0.15** | sound | funk is light on its feet |

## Psytrance

### `darkpsy`

**Is:** fast, alien, frenetic: a laser kick, a rolling bass, zaps, an inharmonic spiralling echo. **More of it:** the laser click on the kick (it has no punch at all), more zaps and clicks, the echo's spiral back to the header's -16 Hz, ring-modulated repeats, alien mouths. **Less:** siren and sigh. The sequence stays off: that is what `forest psy` has.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_kick_punch` | 0 (not in file) | **0.4** | sound | new here: the "laser-click kick" of its header. Takes from the low end, not adds |
| `echo.shift_hz` | -12.1 | **-16** | sound | the header says -16; the file has -12.1 |
| `x_ring` | 0 (not in file) | **0.15** | sound | new here: the repeats turn to metal |
| `x_ring_tune` | 0 (not in file) | **0.4** | sound | a fixed pitch: inharmonic |
| `x_squelch` | 0.46 | **0.55** | sound | more zaps |
| `x_micro` | 0.44 | **0.55** | riddim | more clicks |
| `x_phase_rate` | 0.95 | **1.1** | sound | faster |
| `x_triplets` | 0.38 | **0.45** | riddim | more triplet stretches |
| `x_tunnel` | 0.68 | **0.75** | sound | the alien pipe |
| `x_fold` | 0.82 | **0.88** | sound | more snarl |
| `x_drone` | 0.72 | **0.78** | sound | horror |
| `x_news_formant` | 0 (not in file) | **0.5** | sound | new here: giants and children |
| `x_mic_stretch` | 0 (not in file) | **0.3** | sound | new here: stretched voices |
| `x_siren` | 0.75 | **0.65** | sound | a little less |
| `x_sigh` | 0.45 | **0.35** | sound | a little less |

### `forest psy`

**Is:** the dark forest: a gallop, creatures, a sequence in the trees, wood. **More of it:** the sequence (its header says 0.74; the file has 0.46), wooden taps and hand drums, more cloud and drone, voices in the trees. **Less:** `darkpsy`'s clang and lasers.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_seq` | 0.46 | **0.55** | riddim | toward the header (the arpeggio takes one block in five from it) |
| `x_micro` | 0.49 | **0.58** | riddim | wood taps |
| `x_perc` | 0.2 | **0.35** | sound | hand drums |
| `x_rumble` | 0.38 | **0.45** | sound | the subterranean rumble: low end, so a small step |
| `x_cloud` | 0.52 | **0.6** | sound | the canopy |
| `x_drone` | 0.72 | **0.8** | sound | horror |
| `x_sigh` | 0.42 | **0.5** | sound | voices in the trees |
| `x_reverse` | 0.8 | **0.88** | sound | backwards voices |
| `x_chord_fm` | 0.9 | **0.8** | sound | a little less clang than `darkpsy` |
| `x_siren` | 0.68 | **0.5** | sound | the lasers are `darkpsy`'s |

## Jungle and drum & bass

### `jungle dub`

**Is:** `dub plate` under a funk break at 172, and he likes it. **More of it:** the break chopped and gritty a little more, the rewind, the bass on the echo's rhythm, a longer spring. **Less:** melodica. The roots dials stay `dub plate`'s so the pair still compares.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_break_chop` | 0.3 | **0.38** | riddim | more cuts |
| `x_break_grit` | 0.4 | **0.48** | sound | more old sampler |
| `x_drum_squash` | 0.45 | **0.5** | sound | more glue |
| `x_rewind` | 0 (not in file) | **0.3** | sound | new here: the pull-up into the main drop |
| `x_half_drop` | 0.4 | **0.45** | sound | the half-time peak after nine main drops in ten |
| `x_echo_bass` | 0 (not in file) | **0.3** | sound | new here: `dub plate` has it |
| `x_siren` | 0.55 | **0.62** | sound | jungle |
| `x_octave` | 0.5 | **0.58** | riddim | deeper downbeats |
| `x_tail` | 0.45 | **0.55** | sound | the bass sags |
| `spring.decay` | 3.2 | **3.6** | sound | as `dub plate` |
| `x_mic_stretch` | 0 (not in file) | **0.25** | sound | new here: the stretched voice of the old sampler |
| `room_crackle` | -30 | **-28** | sound | 2 dB more dub plate |
| `x_melodica` | 0.75 | **0.55** | sound | fewer hooks at this pace |

### `ragga jungle`

**Is:** the rewind, the fast chat, the chopped break. **More of it:** all three, harder drops, more chops. **Less:** `black ark`'s wash, which it still carries whole: the wobbling tape and the heavy phasers blur a break at 168.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_rewind` | 0.5 | **0.65** | sound | its signature |
| `x_mc_fast` | 0.8 | **0.88** | sound | faster chat |
| `x_break_chop` | 0.65 | **0.72** | riddim | chopped harder |
| `x_break_grit` | 0.6 | **0.68** | sound | grittier |
| `x_drum_drive` | 0.35 | **0.42** | sound | into the sampler |
| `x_vox` | 0.3 | **0.45** | riddim | ragga chops |
| `x_congas` | 0.45 | **0.55** | riddim | more |
| `x_gate` | 0 (not in file) | **0.2** | sound | new here: a room on the snare |
| `x_drop_impact` | 0.4 | **0.55** | sound | from 50% the first bass note may go an octave down where the sub allows |
| `x_switch` | 0.7 | **0.8** | sound | another bassline and break after lesser drops too |
| `echo.wow` | 0.85 | **0.6** | sound | `black ark`'s tape, steadier |
| `echo.flutter` | 0.75 | **0.5** | sound | `black ark`'s tape, steadier |
| `x_phase_hat` | 0.85 | **0.6** | sound | the break's hats clearer |
| `x_phase_chords` | 0.75 | **0.5** | sound | less wash |

### `atmo dnb`

**Is:** atmosphere: a pad, a cloud, a twelve-second room, stretched voices over an uncut roller. **More of it:** more pad and cloud, a key change led by the held chord, a line with no drums now and then. **Less:** siren, melodica, horn, chop.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_pad` | 0.7 | **0.78** | riddim | the pad is its sound |
| `x_super` | 0.25 | **0.32** | sound | a little more saw in it |
| `x_cloud` | 0.55 | **0.65** | sound | more |
| `x_freeze` | 0.6 | **0.68** | sound | held |
| `x_key` | 0 (not in file) | **0.2** | sound | new here: the main drop comes back higher on two tracks in five |
| `x_hold_key` | 0 (not in file) | **0.6** | sound | new here: and the cloud holds the old chord and slides it there (`zion orbit`'s move) |
| `x_mic_stretch` | 0.6 | **0.7** | sound | stretched voices |
| `x_beatless` | 0 (not in file) | **0.12** | riddim | new here: an interlude now and then |
| `chamber.time` | 12 | **13** | sound | longer |
| `x_break_chop` | 0.15 | **0.1** | riddim | the roller rolls |
| `x_phase_hat` | 0.8 | **0.6** | sound | the ride clearer |
| `x_siren` | 0.4 | **0.15** | sound | out |
| `x_melodica` | 0.45 | **0.3** | sound | out |
| `x_horn` | 0.65 | **0.45** | sound | out |

### `liquid`

**Is:** musical drum and bass: piano, vocal chops, a pad, a clean roller. **More of it:** more piano, chops, ninths and pad, a chorus, a crisper snare, an airier room. **Less:** the melodica and horn it kept from `melodic`: reggae hooks at 174.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_piano` | 0.6 | **0.68** | sound | more piano |
| `x_vox` | 0.25 | **0.38** | riddim | more chops |
| `x_ext9` | 0.5 | **0.62** | riddim | richer |
| `x_pad` | 0.4 | **0.48** | riddim | more pad |
| `x_chorus` | 0 (not in file) | **0.2** | sound | new here (it was left out for the old retrofit budget) |
| `x_sigh` | 0.52 | **0.6** | sound | a soulful voice |
| `x_key` | 0.2 | **0.28** | sound | a little more often |
| `x_drum_snap` | 0.4 | **0.48** | sound | a crisper snare |
| `x_break_chop` | 0.2 | **0.15** | riddim | cleaner |
| `chamber.time` | 4.5 | **5.2** | sound | airier |
| `echo.hi` | 3400 | **3800** | sound | airier |
| `x_melodica` | 0.72 | **0.45** | sound | `melodic`'s |
| `x_horn` | 0.78 | **0.6** | sound | `melodic`'s |

### `techstep`

**Is:** cold: a reese that moves, a gritty two-step, Phrygian, a drone, concrete. **More of it:** more reese movement, fold and grit, a machine's snare, metal on the echo, harder drops. **Less:** sighs.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_reese_move` | 0.6 | **0.7** | sound | the reese opens further |
| `x_fold` | 0.72 | **0.78** | sound | more snarl |
| `x_break_grit` | 0.7 | **0.75** | sound | grittier |
| `x_drum_drive` | 0.4 | **0.45** | sound | into the sampler |
| `x_kit` | 0 (not in file) | **0.3** | sound | new here: a colder snare and hats |
| `x_ring` | 0 (not in file) | **0.15** | sound | new here (its parent has it): metal on the repeats |
| `x_ring_tune` | 0 (not in file) | **0.3** | sound | a fixed pitch, not in key: colder than `tunnel dread`'s |
| `x_console` | 0.75 | **0.8** | sound | in the red |
| `x_drop_impact` | 0.6 | **0.7** | sound | harder |
| `x_switch` | 0.7 | **0.8** | sound | another reese line after lesser drops too |
| `x_phrygian` | 0.9 | **1** | riddim | always |
| `x_sigh` | 0.35 | **0.2** | sound | cold |

### `halftime`

**Is:** `deep night` at 85 under a halftime break: weight and space, an 808 on the downbeats. **More of it:** more 808, rumble and squash, a growl, a darker scale, the kick punching a bigger hole. **Less:** `deep night`'s melodica and horn.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_808` | 0.3 | **0.38** | sound | past every downbeat (25%) and a few more |
| `x_rumble` | 0.35 | **0.42** | sound | more under the kick: low end, so a small step |
| `x_drum_squash` | 0.4 | **0.45** | sound | more glue |
| `x_fold` | 0 | **0.25** | sound | new here: a growl on the bass |
| `x_console` | 0 | **0.25** | sound | new here: weight |
| `x_space_duck` | 3.5 | **5** | sound | a bigger hole |
| `x_break` | 0.55 | **0.6** | riddim | the off-beat hats come in between 50 and 60% |
| `x_phrygian` | 0.33 | **0.5** | riddim | darker |
| `x_tail` | 0.65 | **0.75** | sound | the bass sags |
| `x_octave` | 0.65 | **0.72** | riddim | deeper downbeats |
| `x_melodica` | 0.35 | **0.2** | sound | `deep night`'s |
| `x_horn` | 0.45 | **0.25** | sound | `deep night`'s |

The 808 raises the bass strip's peak (the spec measured +6.1 dB at 30% here) while the sub gets less. Measure before and after.

### `footwork`

**Is:** 160: chopped claps and toms, a sliding 808, vocal chops. **More of it:** all four, triplet stretches, a harder switch. **Less:** `dub plate`, which it still carries: the horn, sigh, piano, long room and receding voices of a roots preset.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_vox` | 0.7 | **0.78** | riddim | the chops are the lead |
| `x_break_chop` | 0.7 | **0.78** | riddim | chopped harder |
| `x_808` | 0.7 | **0.75** | sound | three notes in four |
| `x_kit` | 0.6 | **0.7** | sound | more machine |
| `x_drum_drive` | 0.3 | **0.38** | sound | into the sampler |
| `x_triplets` | 0 (not in file) | **0.2** | riddim | new here: footwork's triplet stretches |
| `x_drop_trip` | 0.2 | **0.4** | sound | the main drop in triplets on eight tracks in ten |
| `x_switch` | 0.7 | **0.8** | sound | another figure after lesser drops too |
| `cond_wetness` | 0.12 | **0** | sound | drier |
| `chamber.time` | 6.2 | **4** | sound | `dub plate`'s room, shorter |
| `spring.decay` | 3.2 | **2.4** | sound | `dub plate`'s spring, shorter |
| `x_horn` | 0.85 | **0.4** | sound | `dub plate`'s |
| `x_sigh` | 0.65 | **0.3** | sound | `dub plate`'s |
| `x_piano` | 0.35 | **0.15** | sound | `dub plate`'s |
| `x_siren` | 0.55 | **0.35** | sound | `dub plate`'s |
| `x_recede` | 0.6 | **0.4** | sound | `dub plate`'s |

## Dubstep and grime

### `dubstep`

**Is:** his own save: the wobble, the halftime break, the big drop. **A light hand:** four rows, all of them sound or drop. **More of it:** more fold on the wobble, a bigger hole for the kick, a longer breath, a little more roll.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_fold` | 0.55 | **0.62** | sound | more snarl on the wobble |
| `x_space_duck` | 6 | **7** | sound | the kick punches the air |
| `x_drop_gap` | 0.6 | **0.7** | sound | a longer breath more often (still one beat: two needs a breakdown) |
| `x_snare_build` | 0.2 | **0.3** | sound | a little more roll |

`dubstep wobble` is a candidate to compare with this file: give it the same four rows and nothing else, so the comparison still holds.

### `deep 140`

**Is:** space, not weight: a bare sub, a sparse halftime break, a long echo. **More of it:** a longer room, more cloud and drone, the band receding, a sagging sub. **Less:** `pressure`, whose desk it still has: the drive, the console, the siren, the brakes.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `chamber.time` | 6 | **7.5** | sound | more space |
| `x_cloud` | 0.25 | **0.35** | sound | more |
| `x_drone` | 0.5 | **0.6** | sound | more |
| `x_recede` | 0.2 | **0.4** | sound | the dry sound drops away |
| `x_tail` | 0.2 | **0.4** | sound | the sub sags |
| `x_octave` | 0.55 | **0.62** | riddim | deeper downbeats |
| `x_phrygian` | 0.33 | **0.45** | riddim | darker |
| `feel_sparse` | 0.75 | **0.8** | riddim | sparser |
| `bus_drive` | 10.5 | **8.5** | sound | `pressure`'s drive, down: less, so nothing for the sub to fear |
| `echo.drive` | 13.5 | **11** | sound | a cleaner echo |
| `x_console` | 0.2 | **0.1** | sound | `pressure`'s |
| `x_siren` | 0.3 | **0.15** | sound | `pressure`'s |
| `x_brake` | 0.65 | **0.5** | sound | `pressure`'s |
| `x_melodica` | 0.22 | **0.12** | sound | out |
| `x_stutter` | 0.15 | **0.05** | riddim | out |

`deep 140 space` is the candidate: the same rows, so the two differ only in the bass.

### `grime`

**Is:** cold and dry at 140: a square bass in eight-bar figures, a machine's drums, low rave stabs. **More of it:** an MC (it has none at all), drier and shorter, a harder switch, the stab as a sampled chord. **Less:** what `pressure` left in it: melodica, horn, hand drums.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_mc` | 0 | **0.5** | sound | new here: grime without an MC |
| `x_mc_fast` | 0 (not in file) | **0.5** | sound | new here: at pace, and from 50% the lines come closer together |
| `x_kit` | 0.7 | **0.78** | sound | more machine |
| `x_chord_fm` | 0 | **0.3** | sound | new here: with Metal chords up the rave stab is a sampled chord (the spec's words) |
| `x_switch` | 0.8 | **0.88** | sound | the eight-bar switch is the genre |
| `cond_wetness` | -0.1 | **-0.18** | sound | drier |
| `chamber.time` | 3.5 | **2.6** | sound | a shorter room |
| `x_recede` | 0.2 | **0.12** | sound | nothing drifts off |
| `x_phaser` | 0.45 | **0.3** | sound | less colour |
| `x_siren` | 0.75 | **0.6** | sound | a little less |
| `x_melodica` | 0.22 | **0.05** | sound | `pressure`'s |
| `x_horn` | 0.32 | **0.15** | sound | `pressure`'s |
| `x_perc` | 0.42 | **0.2** | sound | `pressure`'s |

`grime hook` is the candidate: the same rows.

## Dancehall

### `dancehall`

**Is:** the bright one: major, a machine dembow, a gated backbeat, chops, the horn. **More of it:** more gate, clap, chops and horn, a cowbell, a chorus, the pull-up. **Less:** the dark it came from: tunnel, console, rumble.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_gate` | 0.4 | **0.48** | sound | the backbeat's room |
| `x_clap` | 0.4 | **0.5** | sound | more clap in it |
| `x_vox` | 0.5 | **0.58** | riddim | more chops |
| `x_horn` | 0.5 | **0.6** | sound | the horn answers more |
| `x_machine_perc` | 0 (not in file) | **0.3** | riddim | new here: cowbell and clave, main hits only |
| `x_chorus` | 0 (not in file) | **0.2** | sound | new here: brightness on the chords |
| `x_rewind` | 0 (not in file) | **0.3** | sound | new here: the pull-up into the main drop |
| `x_drive_hat` | 0.4 | **0.48** | riddim | brighter top |
| `x_drop_trip` | 0.3 | **0.4** | sound | the main drop in triplets on eight tracks in ten |
| `x_tunnel` | 0.42 | **0.2** | sound | `dark dancehall`'s |
| `x_console` | 0.5 | **0.4** | sound | `dark dancehall`'s |
| `x_rumble` | 0.1 | **0** | sound | `dark dancehall`'s |

### `dark dancehall`

**Is:** bashment in the dark: a heavy dembow, Phrygian, fold, a pipe, a downward echo. **More of it:** darker in every one of those, a drone, a little gated room. The 808 stays at 25%: he marked this preset thin once, and the 808 measured a little lighter than the kick and note it replaces.

| dial | now | to | kind | why |
|---|---|---|---|---|
| `x_phrygian` | 0.72 | **0.8** | riddim | darker |
| `x_b2_bass` | 0.68 | **0.75** | riddim | darker |
| `x_fold` | 0.55 | **0.62** | sound | more grit |
| `x_chord_fm` | 0.65 | **0.72** | sound | more metal |
| `x_tunnel` | 0.42 | **0.5** | sound | the pipe |
| `echo.shift_hz` | -3.5 | **-5** | sound | the repeats sink faster |
| `x_drone` | 0.25 | **0.35** | sound | more dread |
| `x_seq` | 0.32 | **0.38** | riddim | the dark line a little more |
| `feel_deep` | 0.45 | **0.52** | sound | deeper |
| `x_rumble` | 0.35 | **0.42** | sound | more under the kick: low end, so a small step |
| `x_gate` | 0 (not in file) | **0.15** | sound | new here: a little room on the snare |
| `x_mc_fast` | 0 (not in file) | **0.3** | sound | new here: the "rapid-fire" of its header |

## The three candidates

`dubstep wobble`, `grime hook` and `deep 140 space` exist to be compared
with `dubstep`, `grime` and `deep 140`. Give each the same rows as its
parent, value for value, and nothing more. (`grime hook` and `deep 140
space` have fixtures: 4 and 2.)

## Not in the tables: the next-generation dials

`docs/LISTENING.md` says of Warm grit, Lead instrument and Lead phrasing:
"no preset has any of it yet. That waits for his ear." So these are not
rows. They are where the reading says each would go first, for when he
has heard them. The organic dials (`x_organic_vox`, `x_organic_keys`,
`x_organic_drums`) are in the parameter table but not on the panel yet,
and are not placed.

| preset | Lead instrument | Lead phrasing | Warm grit | why |
|---|---|---|---|---|
| `nyabinghi` | 0.95 (kora) or 0.45 (flute) | 0.7 | 0 (Crunchier is 12%) | the preset with the least use for a reed and the most for a plucked string |
| `phrygian` | 0.45 (flute) | 0.7 | 0.5 | a breathy flute over the flat second |
| `dub plate` | 0.2 (reed) | 0.6 | 0.6 | the nearest thing to the melodica it has always had; Crunchier 40% on held notes as tape |
| `steppers` | 0 (the melodica) | 0.5 | 0.6 | the horn leads; phrasing reaches the horn's answer too |
| `call and answer` | 0.7 (mallet) | 0.7 | 0 | a struck call and a blown answer are more unlike than two blown ones |
| `melodic`, `lovers rock` | 0.2 (reed) | 0.8 | 0.5 on `melodic` | the hooks most want to sound played here |
| `black ark` | 0 | 0.4 | 0.8 | Crunchier 62%: the warm grit is the four-track |
| `chill hip hop` | 0.7 (mallet) | 0.6 | 1.0 | he was pointed at this preset for the grit; a kalimba suits it |
| `zion orbit`, `psydub` | 0.95 (kora) | 0.5 | 0 | plucked, dying away into a long room |
| `trip hop`, `hip hop` | 0 | 0 | 0.7 | Crunchier 60 and 70%: tape on the keys, the sampler kept on the drums |
| `jazz techno` | 0.7 (mallet) | 0.8 | 0 | "a played feel" |
| `piano house` | 0 | 0 | **0** | it takes 68 dB off the piano above 6 kHz; this piano is meant to be hard |

## What Eli answered (2026-12-30)

1. `chill hip hop`'s ring modulator at 57%: "probably accident". It goes
   to 10% (a row).
2. `amapiano`'s pad behind a shut organ strip: "feel free to adjust".
   The strip is opened to -8 dB (two rows and a note).
3. `pressure` with Steppers: "no idea, what should it be?" 50%, and its
   section says why.
4. `berlin chord` with every chord sent to the echo: "i will listen once
   it's live". The rows stand; -18 dB is the next step if it fills up.
5. Hiss and crackle on `berlin chord`, `biokinetics` and `broken pole`:
   "we can change whatever". The rows stand.
6. An MC on `grime`: "yes let's bring that in". The rows stand, and
   `grime hook` gets them too.
7. Presets shedding their parent's leftovers: "use your judgment, happy
   to shed away". The rows stand.

## Left alone, and why

- `e1`, `plain`, `random`: see the rules.
- `dark rumble`'s Kick rumble, `dark dancehall`'s 808, `deep house`'s
  Melodic, every preset's Breakdowns, every fader: each for a reason
  given above or in its section.
- `tech house`'s percussion: the spec trimmed it "for more negative
  space", so nothing was added.
- `deep night`'s notes and script: the station.
- Chorus on `zion orbit` ("its chords are its phaser") and the arpeggio
  on `acid warehouse` and `berlin chord`: the spec weighed these and
  left them, and its reasons still hold.
- Drum squash, Drum drive and Kick rumble as Between-tracks leans: his
  call, already an open question in `docs/LISTENING.md`.
