# A/B: theses and results

What the A/B page is for, what is being asked through it and why, and
what Eli's answers have settled. The page is the panel's `/ab`;
[`scripts/ab.py`](../scripts/ab.py) says how a question is made.
`questions.jsonl` is every question asked and `answers.jsonl` every
answer, in his words.

A thesis is a guess about the sound that his ear can confirm or kill. A
question tests one: two to four clips of the same bars, rendered offline
by the Rust engine, that differ only in the dial named. A question need
not be a preset as it stands: it can put a dial anywhere to find where
his ear wants it. Results go into the presets when a session ends, not
answer by answer.

## Next session: start here (written 2026-12-31)

**Where it stands.** Wander is live in both engines and on in 57 presets
(`x_wander` 1, `x_wander_move` 1; not `e1`, `plain`, `bare`). Eli is
listening to it in the living room between sessions, so he arrives with
an opinion: ask for it first, before any clip. Everything his answers
settled went into 22 presets on 2026-12-31 (each preset's header says
what and which question), and the fixtures were posted after. Not
applied: `dub plate`'s shelf (q063 wants the big speakers), and the
melodica is still the lead of the presets he was not asked about.

**Open defect.** With the station on (`e1` by day, `deep night` by
night) the two engines disagree since Wander went into the presets:
parity cases 5 and 6 fail (`scripts/test.sh parity::dumps`; a few
gestures in 5, where the mix is 0.019 and Wander is off, and the two
wander places by 0.001 and 0.004 in 6). The other 64 cases match with
Wander at 100%. Not found in an hour of reading: `riddim_dials`,
`wander_compute`, the station's mix and its skip list are the same in
both. Not tried: posting 5 and 6 with `deep night`'s two Wander dials at
0, which says whether Wander is the cause at all or only the preset
copies that were posted with it. `SD_DUMP_TO=FOLDER` on that test
writes the Rust dumps to diff.

**Tie the movement to the builds** (Eli, 2026-12-31: "we already have
the builds, tying it to them is probably better"). Not built. The
plan: a dial `x_wander_story` (0 = by chance, as now). Up, a moving
dial climbs to its end over the bars before a drop (half its stretch:
8 bars for the filter kind, 16 for the kit and the dirt), is there on
the drop, and comes back over as many bars; the main drop in full, a
lesser one 60%; always toward more unless there is no room. The drops
are the script's breakdowns and its cuts of four bars or more
(`main_at` / `mainAt` says which is the main one); the conductor needs
a `drops_at(riddim)` in both engines, and `wander_tick` / `wandTick`
call it. From practice, to ask him with clips: the filter kind
(Squelch, Reese movement, Metal chords) moving into drops; Machine
drums and Break grit changing in a step at a phrase and not gliding;
the dirt still inside a track.

**What he expects to want** (his words, 2026-12-31: "we'll wanna turn
on / opt in a bunch more wandering, both kinds, but probably opt out
some of the crunch and warm or turn down"):

1. *More dials wandering.* Today a preset wanders only what it has up:
   3 or 4 of the seven in most, Crunchier in all 61, Warm grit in 51,
   Metal chords 25, Squelch 21, Break grit 15, Machine drums 9, Reese
   movement 4. So what he hears now is mostly the dirt moving, which is
   the part he suspects is too much. Two ways to get more:
   - opt a dial in on a preset by raising it from 0 (his idea: 1%). The
     dial then sits between 8% and 26% each track, so it is a change to
     the sound; ask per family which dials (Machine drums on the
     techno, house and dubstep families is the obvious first; Squelch
     and Metal chords where a preset has the voice).
   - put more dials on the list (`WANDER` in `music/lean.rs`,
     `wandKeys` in `engine/desk.scd`). Candidates that are tone and not
     level: Synth, Supersaw, Bass presence, Lead feel, Break pitch,
     Echo tone, Tunnel. Ask him which he would like to hear move.
2. *Less crunch and warm grit.* There is no way yet to opt one dial
   out, or to make one dial's wander narrower: a dial that is up
   wanders, 45% of the range down and 25% up, all of them alike. Before
   the session, build one of these behind its own default (as before =
   today) and have clips ready:
   - a width for each dial on the list (Crunchier and Warm grit at a
     third of the others', say), or
   - take the two off the list and leave them to Between tracks, or
   - a second dial, "Wander: the dirt", that scales those two alone.
   The first is the least to explain. Ask with clips of one track:
   dirt wandering as now / a third as wide / still.

**Questions to have rendered when he sits down**

- The four already waiting that play Wander as built (q099, q100, q102,
  q103), unless what he heard in the room has answered them: then
  retire them and ask what the room left open.
- Dirt width, as above, on a preset where Crunchier is high (`grime`
  72%, `hip hop` 70%) and one where it is low.
- An opt-in pair for each family: the preset as saved / with Machine
  drums (or Squelch, or Metal chords) opted in and wandering, 32 bars,
  two different tracks so he hears two places.
- How often the movement comes: his choices on q099 to q103 include
  "less often" and "more often" (six tracks in ten now, one stretch in
  two on those).
- Ten older ones still wait (q089 to q098) and q063 wants the big
  speakers.

**Rules of thumb from the first session:** put the voice under test
forward (others 5 to 9 dB down); steps of 5 dB or 30% of a dial, he
does not separate less; `try` before `add`; a wander clip needs a track
on which the dial does move (check the dump, q101 had none).

## The mix between tracks: q360 to q396 (asked 2027-01-01, afternoon)

**T16.** Dance genres want the band to keep going from one track into
the next; the wash is right for dub and as a set's end. His words: "song
transitions are perfect for dub tracks but not for dance genres ...
i'm fine with changes in bpm and key ... ideally the beat doesn't
stop"; and on a big tempo change, "can have a stop-jump, i think it's
possible to make it sound good". What was built to ask it is in
spec.md, "Mix between tracks": browser engine only, off everywhere.

Every clip is the end of one track and the start of the next
(`"track"` and `"end_bar"` in a question: `scripts/ab.py` says how),
the conductor on, the set fixed at 12 so the boundary is never a set's
end. Nothing of it was heard before it was asked.

**Result (2027-01-01, headphones not said).** He answered q360 (tech
house: wash, drum bridge, build and drop, echo over the beat) in
words, "A works sometimes. B is great. D is great. C can work
occassionally.", and then: "you can skip the other answers about
transitions, my answer is same for all of them". q361 to q396 were
retired unheard. So T16 holds, and:

- the planner mixes 45% drum bridge, 45% echo over the beat, 10% build
  and drop; the wash is a set's end ("works sometimes");
- it is in SuperCollider too, and `x_mix` is 1 in 34 dance presets
  (spec.md, "Mix between tracks", says which);
- never asked, and at the agent's guesses: the stop and jump on a big
  tempo change (he proposed it, has not heard it), the glide and its 6%
  limit, 8 bars a side, sets of 4 to 7, and whether dancehall and the
  hip hop presets want it (they have the wash).

**Asked 2027-01-01, evening: q397 to q402.** With the mixes
playing he said "some of the new transition styles could still use a
bit of an increase in echo just to help cover up the transition ... or
maybe, most of them". So `x_mix_echo` is built and at 60% in the 34
presets (the amount the agent's), and q397 (drum bridge) and q398
(build and drop) put 0, 60 and 100% side by side on tech house. q399
to q402 ask the tease (`x_mix_tease`, off everywhere: the next
track's hook over the last four bars of a drum bridge) at 0, 50 and
100% on jazz house, deep house, techno and ukg bounce. `try` measures
50% and 100% as differing from none by the same amount: one more note
moves the noise the later hats are made of, so the measure says the
hook is there and not how loud.

**Result (2027-01-01, what he listened on not said).** More echo: B,
60%, on both (q397, q398), so the presets stay as they are. The
tease: C, 100%, on all four (q399 to q402), so `x_mix_tease` is 1 in
the 34 presets that mix, thirty of them extended from the four. On
q400 to q402 he went from none to 100% and did not play 50% (and on
q402 heard 2 s of C), so "100% over 50%" rests on jazz house alone:
if it is too loud in the room, 50% is the next thing to try.

## How to read an answer

- **A, B, C**: that clip, as it is.
- **Between them / Further than A / Further than C**: the next question
  on that dial bisects or goes past the end he named.
- **No difference I can hear**: the dial is not worth a question on that
  preset at that size of step. Ask once more with a wider step, then
  leave it.
- **Neither is right**: the dial is the wrong one. Read his text.
- What he was listening on (the big speakers or headphones) is saved
  with each answer. The clips play in the browser of the device the
  page is open on, never through the engine: on the big speakers means
  the page open on the desktop.

## Open theses

| | Thesis | Where it came from |
|---|---|---|
| T1 | The dark presets (techno, dark rumble, darkpsy, grime, electro) want a drum machine's snare and hats, not the newer played kit they have had at full since the old voices went. | `docs/LISTENING.md`, "Before anything" 1 |
| T2 | A break's snare at 5.6 dB over the written snare is too loud; 3 dB down is about right. | the same, 2 |
| T3 | The pad wants some supersaw under it on the wide presets, and the plain pad should come down the 4 dB it gained. | the same, 3 |
| T5 | With the gated room's dial a tenth as strong, the presets that kept their numbers have too little room on the snare. | the same, 5 |
| T6 | Each family has one right lead: a reed for roots, a mallet for house and the deep presets, and nothing with a reed's breath on the dark ones (the melodica should go from them). | "Say if the melodica should go too" |
| T7 | Phrasing suits a lead that is blown or bowed and is wrong on machine music. | the phrasing dial, on in 50 presets unheard |
| T8 | Warm grit (tape and valves) is better than the sampler's crunch on every held note. | on in 46 presets unheard |
| T9 | Each genre has its own place for the bass between a bare sub and a bass that can be followed: low for roots and deep presets, high for dubstep and grime. | `MORE_BASS.md` |
| T10 | The echo and the rooms are set by habit, not by ear: the echo's tone, its drive and the rooms' lengths each have a best place per family. | never asked |
| T11 | The bus (console, drive, glue) and the drums' compressor are at guesses. | never asked |
| T12 | The kick is the same kick everywhere but for two dials; the four-on-the-floor presets want more punch than they have. | never asked |
| T13 | Tone: crunch, squelch, metal chords, the piano's dirt, the chorus's kind. | `docs/LISTENING.md` 1.2 (the piano) and never asked |
| T14 | The break's grit, pitch and squash per preset. | `docs/LISTENING_ARCHIVE.md` (trip hop) |
| T16 | Dance genres want one track mixed into the next with the beat going (a drum bridge, a build and drop, the echo over the beat, a stop and jump on a big tempo change); the wash stays for dub and for the end of a set. | Eli, 2027-01-01, in chat |

## Results

The first queue went up on 2026-12-30. To apply at session end unless a
later answer says otherwise.

| | Question | Answer | So |
|---|---|---|---|
| T1 | q001 `techno`, Machine drums 0 / 50 / 100% | 50% (headphones): "i like b but i could also see some wandering between all" | `techno` x_kit 0.5. His idea, not built: the dial wandering from track to track (a lean under Between tracks) on the dark presets. |
| T1 | q002 `dark rumble`, Machine drums 0 / 60 / 100% | 60% (headphones) | `dark rumble` x_kit 0.6. Two for two: the dark presets want about half machine, not the played kit alone and not all machine. |
| T1 | q003 `grime`, Machine drums 30 / 78 / 100% | 100% (headphones): "i like 100 or maybe a bit less" | `grime` and `grime hook` x_kit 0.92. |
| T1 | q004 `darkpsy`, 0 / 100% | Neither: "this clip is hard to hear the drums. but i'm guessing 50" | Asked again with the rest of the band pulled down (q055). A lesson for every drum question: the drums must be forward in the clip. |
| T1 | q005 `electro`, 40 / 90% | 90%, as saved | No change. |
| T2 | q006 `jungle dub`, the break's snare as it is / 3 dB down / 5.6 dB down | 3 dB down (headphones) | T2 holds so far. `snare.fader` -3 on `jungle dub`; better, 3 dB off the break's snare in both engines if `ragga jungle` (q007) agrees. |
| T2 | q007 `ragga jungle`, the same three | As it is: "not very different" | Not a fault of the break's snare itself: no engine change. `jungle dub` alone gets `snare.fader` -3. Steps of 3 dB on one drum are near the edge of what he hears in a full mix. |
| T3 | q008 `atmo dnb`, Supersaw 0 / 32 / 70% | 32%, as saved: "b is nice. 50 might work but probably not more" | No change. The supersaw's ceiling on a pad is about 50%. |
| T3 | q009 `melodic techno`, Supersaw 20 / 60 / 100% | 100% (headphones) | `melodic techno` x_super 1.0. Against q008: the supersaw is right at full where it is the chords of a four-on-the-floor track, and no more than half under a break's pad. |
| T3 | q010 `atmo dnb`, the pad 4 dB down | Not heard: "what is the pad i should be listening to" | Retired; q056 asks it with the break down and in steps of 5 dB. The 4 dB the pad gained is not heard in the mix. |
| T5 | q011 `electro`, Gated room 0 / 25 / 100% | 25%, as saved: "b is fine, could also go a touch lower" | `electro` x_gate 0.2. T5 is wrong: the tenth-strength dial left nothing too quiet. |
| T5 | q012 `ragga jungle`, 0 / 20 / 100% | 20%: "could see 10-15" | `ragga jungle` x_gate 0.13. He spent 2 to 3 s on 100% both times: the top of the new dial is still more than anything wants. |
| T6 | q013 `dub plate`, melodica / reed / flute / kora | "my preference is b, d, c, a": reed, kora, flute, melodica | Reed stays. The melodica is last. |
| T6 | q014 `techno`, melodica / reed / mallet | Mallet: "reed is good but couldn't there be something better. or nothing at all sometimes" | `techno` x_lead_voice 0.7 for now. Two things asked for: a lead made for machine music (not built), and fewer hooks. q057 asks with no hook as a choice. |
| T6 | q015 `dubstep`, melodica / reed / mallet / flute | Flute | `dubstep`, `dubstep wobble` x_lead_voice 0.45. |
| T6 | q016 `deep house`, mallet / melodica / flute / kora | Mallet, as saved | No change. |
| T6 | q017 `lovers rock`, reed / melodica / flute / mallet | Reed, as saved | No change. |
| T6 | q018 `hip hop`, melodica / reed / mallet / kora | Kora | `hip hop` x_lead_voice 0.95. |

**The melodica, after six questions:** never chosen, last where he ranked,
and given 2 to 4 seconds where it was the saved lead. It goes from the
presets that have it; what replaces it is by family (q057 to q061), and
the choices he made where the preset already had a newer lead were all
the saved one.

| | Question | Answer | So |
|---|---|---|---|
| T6 | q019 `ambient dub`, the mallet with Mellow 0 / 70 / 100% | 70%, as saved | No change. |
| T7 | q020 `lovers rock`, Lead phrasing 0 / 80% | 80%: "but maybe slightly less" | `lovers rock` x_lead_feel 0.7. |
| T7 | q021 `techno`, 0 / 40 / 100% | 40%, as saved | No change. T7 is half wrong: phrasing is wanted on machine music too, only less of it. |
| T8 | q022 `black ark`, Warm grit 0 / 100% | Neither: "i like 80 but i could see a wide wander for this one" | 80% stays. The second time he has asked for a dial to wander (q001). |
| T8 | q023 `hip hop`, 0 / 100% | 100%: "but a bit less than 100" | `hip hop` x_warm_crunch 0.85. T8 holds: warm grit over the sampler's crunch, near the top and not at it. |
| T9 | q024 `dub plate`, Bass presence 15 / 32 / 60% | 32%, as saved | No change. |
| T9 | q025 `dubstep`, 40 / 71 / 100% | 40%, the lowest offered | Against T9, which had dubstep high. q062 asks 20 / 40 / 55%. |
| T9 | q026 `deep house`, 25 / 50 / 80% | 50%, as saved | No change. |

**Wander** (his word twice, q001 and q022): he likes a dial at a value
and also wants it to move. Between tracks leans a few dials a track;
Machine drums is on its list and Warm grit is not (to add). Whether that is the wander he means, and
how wide, is a question for after the queue (a clip cannot show a
change from track to track).

| | Question | Answer | So |
|---|---|---|---|
| T9 | q027 `techno`, Bass presence 15 / 35 / 60% | 35%, as saved | No change. |
| T9 | q028 `dub plate`, the shelf under 80 Hz at 0 / 2.3 / 4.5 dB | 4.5 dB, on headphones | Not applied yet: it is the sub's question and he was on headphones. q063 asks it again for the big speakers. |
| T9 | q029 `jungle dub`, Deeper 40 / 64 / 90% | 64%, as saved | No change. |
| T9 | q030 `dubstep`, Reese movement 0 / 45 / 85% | 45%: "this is a good wanderer" | `dubstep`, `dubstep wobble` x_reese_move 0.45. The third dial he wants to wander. |
| T9 | q031 `halftime`, 808 at 0 / 38 / 80% | 38%, as saved | No change. |
| T9 | q032 `hip hop`, 808 at 0 / 50 / 100% | 50%: "i could see 25-35" | `hip hop` x_808 0.3. |
| T10 | q033 `dub plate`, the echo's top at 1.5 / 2.6 / 4.5 kHz | 2.6 kHz, as saved | No change. |
| T10 | q034 `black ark`, the echo's drive at 4 / 11 / 16 dB | No choice: "having trouble hearing huge diff" | The echo's drive is not worth tuning by preset. No more questions on it. |

**After 34:** of the 21 questions that offered the saved value against
others, he kept the saved one 13 times. The presets are mostly where his
ear wants them; the misses are the drums of the dark presets (too little
machine), the melodica (everywhere), and dubstep's bass (too much above
the sub, too much movement).

| | Question | Answer | So |
|---|---|---|---|
| T10 | q035 `black ark`, the spring at 2.5 / 4.8 / 7 s | 4.8 s, as saved | No change. |
| T10 | q036 `ambient dub`, the chamber at 5 / 10 / 16 s | No difference (55 s on the shortest) | A room's length is not heard in eight bars of a band that does not stop. Only a clip that ends, or has a drop in it, could ask this. |
| T10 | q037 `tunnel dread`, Tunnel 0 / 85% | 85%, as saved | No change. |
| T11 | q038 `black ark`, Console 0 / 58 / 100% | No difference | With the clips level-matched the console is not heard. Leave it. |
| T11 | q039 `hip hop`, Drum squash 0 / 60 / 100% | 60%, as saved | No change. |
| T11 | q040 `hip hop`, Drum drive 0 / 40 / 90% | 40%: "b or slightly lower" | `hip hop` x_drum_drive 0.35. |
| T11 | q041 `dubstep`, bus drive 6 / 10.5 / 15 dB | Between: "could be a hair less than b" | `dubstep`, `dubstep wobble` bus_drive 9.5. |
| T11 | q042 `techno`, the glue on / off | No difference | Level-matched, the glue is not heard on techno. Leave it. |

**What his ear does not separate** (q007, q010, q034, q036, q038, q042):
3 to 4 dB on one voice in a full mix; the echo's drive; a room's length
under a band that keeps playing; the console and the glue once the
clips are at the same loudness. T10 and T11 are mostly answered by
that: these are not where the presets are won or lost. What he hears
at once: which instrument, how much machine in the drums, the bass's
body, how much a filter moves.

| | Question | Answer | So |
|---|---|---|---|
| T12 | q043 `techno`, Kick punch 0 / 50 / 100% | 0%, as saved | No change. T12 is wrong for techno. |
| T12 | q044 `dark rumble`, Kick rumble 30 / 88 / 100% | 88%, as saved (headphones) | No change. |
| T12 | q045 `club 128`, Kick punch 20 / 62 / 100% | 62%, as saved | No change. The kicks are right. |
| T13 | q046 `dubstep`, Crunchier 30 / 59 / 85% | 59%: "maybe 40-45 would be better" | `dubstep`, `dubstep wobble` feel_crunch 0.45. |
| T13 | q047 `acid warehouse`, Squelch 35 / 72 / 100% | No choice: "great wandering candidate. big wanders" | 72% stays as the centre. Wander. |
| T13 | q048 `techno`, Metal chords 0 / 78% | 0%: "78 is too high maybe 40" | `techno` x_chord_fm 0.4. |
| T13 | q049 `piano house`, clean / Crunchier 70% / that with Warm grit 80% | No choice: "wander between all of these" | Wander. |

**Wander, after five askings** (q001 Machine drums, q022 Warm grit, q030
Reese movement, q047 Squelch "big wanders", q049 Crunchier with Warm
grit): on tone dials he would rather have a range than a value. Between
tracks (`x_between`, `music/lean.rs`) is the machine's one wanderer.
Four of his five are on its list already (x_kit, x_reese_move,
x_squelch, feel_crunch); x_warm_crunch is not. Three things stand
between it and what he asks: a dial at 0 never leans (techno's Machine
drums could not); only 2 to 6 dials lean a track, dealt from a list of
54, so any one of these leans seldom; and how far a lean goes is one
amount for every dial. What to build is his to say: the same dials
leaning every track and further, or a dial moving inside a track.

**His answer on wander** (2026-12-30, in the session): "i want both.
and 2-6 of 54 is way too few. and 'a dial at 0 never leans' so we can
turn a bunch of presets onto 1 instead of 0 for those dials to opt them
in". So: T15, built in two steps. First his ear on the two kinds, from
clips (q064 on): a range as three tracks would have it, and a dial
moving inside a clip (`spacedub-cli render --ramp`, a variant's "ramp"
in `scripts/ab.py`; the renderer's alone, nothing in the engines moves a
dial yet). Then the engines, both, behind dials, with the widths and
the pace his answers give.

| | Question | Answer | So |
|---|---|---|---|
| T13 | q050 `lovers rock`, which chorus | No choice: "it's really low in the mix i can't make it out" | The chorus's kind is not heard at 52% under a band. Not asked again. |
| T14 | q051 `jungle dub`, Break grit 0 / 48 / 90% | 48%, as saved: "wander!" | No change to the centre. The sixth dial he wants to wander. |
| T14 | q052 `jungle dub`, the break 3 semitones down / as saved / up | As saved | No change. |
| T14 | q053 `trip hop`, Break squash 0 / 40 / 90% | 40%, as saved: "subtle" | No change. |
| T10 | q054 `berlin chord`, the chords' echo send -16 / -22 dB / none | -16 dB, as saved: "subtle" | No change: it does not fill up. |
| T1 | q055 `darkpsy`, Machine drums 0 / 50 / 100%, drums forward | 0%: "kinda liking A or near zero but this could wander too" | `darkpsy` x_kit 0.05: near zero, and up so that it can lean. T1 is by preset, not by darkness: techno and dark rumble half, grime nearly all, darkpsy next to none. |
| T3 | q056 `atmo dnb`, the pad as it is / 5 / 10 dB down, break down | As it is (64 s on it) | No change. The 4 dB the pad gained is right. T3's second half is wrong. |
| T6 | q057 `techno`, mallet / kora / flute / no hook | Kora: "b with some more effects on top could work" | `techno` x_lead_voice 0.95, over the mallet of q014. q073 asks how wet. |
| T6 | q058 `black ark`, melodica / reed / kora / flute | "c and d": kora and flute | `black ark` x_lead_voice 0.95 (the kora first). The kora has now won or tied on hip hop, techno and black ark, and was second on dub plate. |
| T6 | q059 `grime`, melodica / flute / mallet / kora | Neither is right (17 s in all) | None of the five leads is grime's. With q014 ("couldn't there be something better"): the hard presets want a lead that is not built, a synth's. Until then `grime` keeps what it has and its Melodica dial could come down. |
| T6 | q060 `trip hop`, melodica / kora / mallet / flute | Kora | `trip hop` x_lead_voice 0.95. |
| T6 | q061 `darkpsy`, melodica / mallet / flute / no hook | Mallet | `darkpsy` x_lead_voice 0.7. |
| T9 | q062 `dubstep`, Bass presence 20 / 40 / 55% | 40% | `dubstep`, `dubstep wobble` bass_presence 0.4. Settled. |
| T15 | q064 `acid warehouse`, Squelch still / 50-95% / 20-100% inside sixteen bars | Moving a lot (74 s on it) | Inside a track: yes, wide, and there and back in sixteen bars is a good pace for a filter's colour. |
| T15 | q065 `acid warehouse`, tracks at Squelch 20 / 72 / 100% | The high end goes too far | Track to track: 20% to about 90%. A whole track at 100% is too much where passing through it is not. |
| T15 | q066 `dubstep`, Reese movement still / 25-65% / 0-90% inside sixteen bars | Moving a lot | As q064. |
| T15 | q067 `dubstep`, tracks at 10 / 45 / 80% | All three are good tracks | Track to track: 10 to 80%. |
| T15 | q068 `techno`, Machine drums still / 30-70% / 0-100% inside sixteen bars | Good, but slower | The kit changing under the listener wants thirty-two bars or more (q075). |
| T15 | q069 `techno`, tracks at 15 / 50 / 85% | The high end goes too far | Track to track: 15% to about 70%. |
| T15 | q070 `piano house`, clean / Crunchier 36-70% / that with Warm grit, inside sixteen bars | Good, but slower | Dirt wants a slower pace too (q076). |
| T13 | q072 `lovers rock`, chorus / ensemble / flanger / none, at full with the chords forward | Chorus: "a is best" | No change of kind. |

**T15 so far.** He wants both kinds and wants them wide. Inside a
track: a filter's colour (squelch, the reese) there and back in sixteen
bars; what an instrument is made of (the kit, the dirt) slower. Track to
track: wide, but the top tenth or so of a dial is for passing through,
not for a whole track: a track's place stops short of the top (squelch
90, the kit 70) while the movement inside it may reach it.

| | Question | Answer | So |
|---|---|---|---|
| T6 | q074 `techno`, the kora as sent / more echo and chamber / with the phaser / with the spring and the ring modulator | No choice: "they're all cool. D goes a bit too far" | `techno` melodica.send_echo -4, melodica.send_chamber -6, x_phase_echo 0.4: between B and C. Not the ring modulator. |
| T15 | q075 `techno`, Machine drums still / 30-70% / 0-85% in thirty-two bars | 0 to 85% | The kit moves well at thirty-two bars, and wide. |
| T15 | q076 `piano house`, clean / Crunchier to 70% / with Warm grit, thirty-two bars | "something in the sound between a and b" | Crunchier 36 to about 55% for piano house; Warm grit not in it. |
| T15 | q077 `jungle dub`, Break grit still / 20-75% / 0-100% | 20 to 75%: "b is probably best. also we have to wander on the wander- something this obvious shouldn't be swinging around all track long, necessarily" | The movement inside a track comes and goes: some stretches still, some moving, and not every dial on every track. |
| T6 | q078 `digital dub`, melodica / reed / kora / none | Reed | `digital dub` x_lead_voice 0.2. Roots: the reed, three for three. |
| T6 | q079 `melodic techno`, melodica / kora / mallet / none | Neither is right | The lead that is not built. |
| T6 | q080 `halftime`, melodica / kora / flute / none | Neither is right | The same. |
| T6 | q081 `deep 140`, melodica / flute / kora / none | Kora | `deep 140`, `deep 140 space` x_lead_voice 0.95. |
| T6 | q082 `footwork`, melodica / mallet / kora / none | Neither is right | The same. |
| T1 | q083 `acid warehouse`, Machine drums 0 / 35 / 80% | 35%, as saved | No change. |

**A lead for the hard presets** (q014, q059, q079, q080, q082): grime,
melodic techno, halftime and footwork refused all five instruments and
no hook; techno took the kora only with effects. To build: a
synthesizer's lead, a sixth choice of Lead instrument, and candidates
of it to put through this page before it goes in a preset.

| | Question | Answer | So |
|---|---|---|---|
| T1 | q084 `footwork`, Machine drums 20 / 70 / 100% | "could wander between b and c" | `footwork` x_kit 0.85, wandering. (So the kit's top is not 75% everywhere: techno's "high end goes too far" at 85 was 35 over its own centre. A track's place is at most 25% over the centre, whatever the centre.) |
| T1 | q085 `digital dub`, 30 / 88 / 100% | 88%, as saved | No change. |
| T1 | q086 `tech house`, 0 / 50 / 100% | 0%: "i think maybe 10-20" | `tech house` x_kit 0.15. |
| T1 | q087 `deep house`, 0 / 40 / 80% | 40% (69 s on 0 first) | `deep house` x_kit 0.4. |
| T13 | q088 `dark rumble`, Metal chords 0 / 35 / 72% | 35%: "wander!" | `dark rumble` x_chord_fm 0.35, wandering. Metal chords were set about twice too high on the techno presets. |

**T15 is built** (2026-12-30, while he answered): `x_wander` and
`x_wander_move`, both engines, off at 0. `music/lean.rs` says what
each number is and which answer it came from. The two engines put the
same seven dials in the same places on five tracks tried; all 211
tests pass with the dials at rest. Not heard by him yet as the engine
does it: the clips he heard were the renderer moving one dial by hand.

## 2026-12-31, morning (q089 to q099, on headphones)

| | Question | Answer | So (proposed, not applied) |
|---|---|---|---|
| T13 | q089 `darkpsy`, Metal chords 30 / 60 / 95% | 60% | `darkpsy` x_chord_fm 0.6. |
| T13 | q090 `club 128`, Metal chords 0 / 35 / 72% | 72%, as saved: "they're quiet in this clip" | No change. |
| | q091 `grime`, Crunchier 35 / 55 / 72% | 55%: "maybe 45" | `grime` feel_crunch 0.45 to 0.55. |
| | q092 `hip hop`, Crunchier 35 / 70 / 95% | 70%, as saved: "could wander between tracks etc" | No change; Crunchier wanders. |
| | q093 `grime`, Bass presence 20 / 42 / 70% | 42%, as saved | No change. |
| | q094 `techstep`, Reese movement 20 / 45 / 70% | 45%: "should also wander between tracks" | `techstep` x_reese_move 0.45. |
| | q095 `psydub`, Supersaw 30 / 50 / 70% | 50% | `psydub` x_super 0.5. |
| | q096 `forest psy`, Squelch 50 / 75 / 92% | 50%: "agreed" | `forest psy` x_squelch 0.5. |
| | q097 `techno`, Synth 50 / 84 / 100% | 84%, as saved | No change. |
| | q098 `deep house`, Synth 15 / 45 / 80% | no difference: "only diff i can hear is hats sound quieter" | No change. Synth does little on this clip. |
| T15 | q099 `acid warehouse`, Wander off / places / places and movement | places and movement (71 s and 61 s on the other two first) | The first answer on Wander as the engine does it: both kinds wanted. |

### The techno mark of 07:25 (`20261231-072517`), in his words in chat

He hears the click in all four clips of q113 and q114, "more like a
machine-y drum", worse on the speakers than on headphones. Measured on
bars 16 to 24 of that track, offline:

- The hit on the last 16th before a 1 is the snare's tail in the chamber
  (snare.send_chamber -18 dB) under Space duck 9 dB: held down by the
  kick it lands with, back up about 10 dB over three 16ths, peak on the
  last 16th before the next kick. About 3 dB with Space duck at 0. On
  every techno track. q115 asks his ear.
- Two bursts in the chamber's return, -6 and -5 dB peak above 1 kHz, up
  in 2 ms and gone in 40, about 0.7 s and 1.3 s after a kick is thrown
  into the chamber; gone with x_kick_throw 0. Why they come late is not
  found. Rumble, Tunnel and chamber size leave them. Looks like a defect.
- Three hits of the percussion voice on half-steps, -11 to -17 dB peak.

**Settled the same morning.** q114: the click was Squelch's bursts on the
percussion strip (techno had 12%, which still plays in a third of
two-bar phrases at half level). q115: only the snare out of the chamber
lost the late hit. Applied to `techno`, `dark rumble`, `electro`,
`broken pole`, `minimal` (Squelch 0) and `techno`, `dark rumble`,
`electro`, `melodic techno`, `darkpsy`, `forest psy` (snare.send_chamber
-60). His rule: dub can take this kind of extra, dance music cannot
have the beat sound clicky or offbeat. The kick thrown into the chamber:
he heard the two late bursts and "at that bar they sound good". Left alone.

**Wander, as the engine does it: an emphatic yes** (2026-12-31, in chat:
"i liked the three i listened to, let's just leave it at emphatic yes for
now"). q099 and q100 (`dubstep`) answered on the page, both places and movement; q102, q103
retired unanswered. Both dials stay at 1 on the 57 presets.

## 2026-12-31, the dancehall saves (q104 to q111, q063, on headphones)

| Question | Answer | So (proposed, not applied) |
|---|---|---|
| q104 `dancehall`, his save / before | his save: "pretty similar" | Keep the save. |
| q105 `dancehall`, Machine drums 0 / 10 / 40 / 70% | 10%, his save: "hard to tell difference" | No change. |
| q106 `dancehall`, Gated room 0 / 48 / 82 / 100% | 0%: "i dont love it all the time but i could see a small amount wandering, for variety" | `dancehall` x_gate 0.82 to about 0.1. Gated room is not a Wander dial: he would like it to be. |
| q107 `dancehall`, drum bus none / his / before / heavy | his save (20 / 10 / 25) | No change. |
| q108 `dancehall`, lead reed / kora / flute / mallet | neither: "maybe some more 80s synth" | No lead fits. A fifth preset asking for a synth lead (grime, melodic techno, halftime, footwork before it). |
| q109 `dark dancehall`, his save / before | before | See the next two: it was the squash. |
| q110 `dark dancehall`, Drum squash 35 / 78 / 100% | 35%, before: "it'll be easier to decide these things with less gate" | `dark dancehall` x_drum_squash 0.35 (his save had 0.78). |
| q111 `dark dancehall`, Machine drums 0 / 17 / 33 / 60% | 17%, his save | No change. |
| q063 `dub plate`, shelf under 80 Hz 2.3 / 4.5 / 6 dB | 4.5 dB, again on headphones | Twice 4.5 on headphones; not yet heard on the sub. |

**Applied 2026-12-31, midday**: the seven changes proposed in the two
tables above, and `grime hook` with `grime` (feel_crunch 0.5). Fixtures
posted; tests pass but the station parity cases 5 and 6. Not applied:
`dub plate`'s shelf (twice 4.5 dB, both on headphones; q126 asks the sub).

**Queued for the next sitting: q116 to q126.** Gated room's places on
`dancehall` (q116: should it go on Wander's list); the dirt moving as far
as today / a third / still (q117 `hip hop`, q118 `dubstep`: his "turn
down the crunch and warm"); new dials for the list, still or moving
(q119 Supersaw, q120 Bass presence, q121 Synth); a dial climbing into
techno's drop, by hand (q122: the plan for tying movement to builds);
the late snare hit on `broken pole` and `dancehall` (q123, q124); Squelch
bursts in dub (q125 `black ark`); the sub shelf (q126, speakers only).
Tunnel and Lead feel moving made no difference in a clip with the
conductor off, so they were not asked.

**Queued 2026-12-31 afternoon, q127 to q140** (Eli: "new lead instruments
for edm genres, other forms of aural variety for same now that we've
reduced it, more wandering configurations, harder hitting dance techno").
All on `techno`, one dial at a time, Wander held still. Harder: drum bus,
kick punch, rumble, pump, mix drive, driving hats, clap, and all of the
middle settings at once (q127 to q134). Variety: acid sequence, vocal
chops, machine percussion, shaker and congas, pad, and more build into
the drop (q135 to q140). Not asked, because the dial changed nothing on
this clip: Kick version, Arpeggio at 40%, Rave stabs. A synth lead is not
built: the four leads are reed, flute, mallet, kora, and the lead only
plays where a preset has lead visits (techno's family has them at 0).

## 2026-12-31, afternoon (q116 to q150, on headphones)

**Wander.** Gated room may land up to 35% on `dancehall` (q116). The
dirt moving as far as today is right, on `hip hop` and `dubstep` (q117,
q118): his fear that crunch and warm grit wander too far is answered,
leave them. Bass presence moving: better (q120). Supersaw moving: "fine",
the clip did not show it (q119). Synth moving and a dial climbing into
techno's drop: no difference heard (q121, q122), so tying movement to
builds is not worth building on this evidence. Not built: Gated room,
Bass presence and Supersaw on Wander's list. Gated room and Bass
presence already lean under Between tracks (`leanKeys`), and Gated room
is a control of the server and not read per note, so they are not a
line each: think before adding.

**The snare in the chamber** (q123, q124, q148 to q150): fine as saved on
`broken pole` and `dancehall`; "snare out of the chamber is a massive
difference- is there a way to keep the effect but turn it down? for many
genres. maybe even techno". Then: `techno` -26 dB, `dark rumble` -24,
`dancehall` -24. Applied, and -24 by analogy on `dark dancehall`,
`electro`, `melodic techno`, `darkpsy`, `forest psy` (not asked one by one).

**Squelch in dub** (q125): `black ark` as saved, 12%. The dub presets keep it.

**Harder techno** (q127 to q134): no to more drum bus, rumble, mix drive
and to all of the middle settings at once; yes to Kick punch 50%, Pump
4 dB, Driving hats 55%. Applied to `techno`. A clap: "maybe a once in a
while thing". Afterwards, in chat: "i dont necessarily want to just push
our dials to the max... i like driving techno that's hypnotic, but i get
bored when it's too repetitive. what really makes it for me is often a
sample of someone singing, that gets used in fun beat-driven ways."

**Variety for techno** (q135 to q140): vocal chops 40% yes (applied);
acid sequence no; machine percussion no, "clave sometimes. rarely tho";
"shaker sometimes. congas no"; a pad "meh"; riser and snare roll "cheesy
for techno". So three things he wants *now and then* and not always
(clap, clave, shaker): there is no dial for an element that is in some
tracks and not others when the preset has it at 0. That is the next
kind of Wander to build.

**Synth leads** (q141 to q147): `techno` the saw ("getting somewhere.
don't like the others"); `melodic techno` and `halftime` the square
(applied: `x_lead_synth` 0.2 and 0.5). `grime`: none, "what if it was
that vocoder as instrument idea". `footwork`, `dancehall`: none. `tech
house`: "could be any and all but i'm interested in looking further none
are perfect". The lead still never plays on `techno` and `melodic
techno` by itself: their lead visits (`x_melodica`) are at 0.

**Sub shelf** (q126): "just set it to 4.5 and let this question go".
`dub plate` bass_shelf_db 4.5, applied without the sub having been asked.

**Now and then, built 2026-12-31** (his "could clap clave shaker be
added to the wander between tracks list for some genres?"). Not on
Wander's list: a dial at 0 cannot wander, and a house preset's clap must
not become a sometimes thing. Three dials of their own, off at 0:
`x_some_clap`, `x_some_shaker`, `x_some_clave`, each the share of tracks
that have it where the preset has none (clap and shaker at 50%; the
clave as the main hits of a machine percussion figure, no cowbell or
toms). Both engines, parity passages 96 and 97. On in `techno` only:
30%, 35%, 15%. Not heard by him. Which other genres: ask.

## What he wants next (2026-12-31, late afternoon, in chat)

In his words, in the order he said them:

1. **The voice as an instrument.** "what really makes it for me is often
   a sample of someone singing, that gets used in fun beat-driven ways";
   "let's use the recorded samples. chop and mix and distort in ways
   that are interesting. play them as an instrument instead of an
   effect." Built as `x_mic_inst` (below).
2. **Stereo.** "another thing we havent played with yet very much is
   stereo separation, right? besides the one acid thinger". Measured (corrected: the
   renderer's "side" is a level in dBFS, not under the middle): a render
   of `techno` has its side 21 to 27 dB under the whole mix. Narrow, not
   mono. `x_spread` built (below).
3. **Uglier synths.** "more options for synth instruments that sound a
   lot weirder... synth, driven, rough, heavy, ugly." The three synth
   leads are clean. Nothing built.
4. **More story.** "extend and expand the story part of the codebase. do
   more with dropping in and out, bringing in this new voice instrument /
   other instruments, more with volume." Nothing built. (q122: he heard
   no difference when a dial climbed into a drop, so the story he means
   is instruments entering and leaving and level, not dials gliding.)

And of harder techno: "i dont necessarily want to just push our dials to
the max... hypnotic, but i get bored when it's too repetitive."

**`x_mic_inst`, built 2026-12-31.** The sequencer plays short slices of
one microphone recording on the sixteenths, on the mic's strip: a figure
in a cycle of 3, 5, 6 or 7 against the bar, four syllables of the
recording, pitched by a fourth, fifth, octave, minor third or seventh,
driven and filtered; a new figure every 16 bars, a new recording every
32. `sdMicPlay` / `MicPlay` take `drive`, `snap` and `gain` (0, 0, 1 = as
before). As loud on every preset (the strip's fader is taken back out).
The offline renderer loads recordings with `--mic FOLDER`, and a
question with `"mic": true` uses them; those clips are family voices and
are not in the repo. Not in the parity fixtures (mic events are not in a
dump). Off in every preset.

**`x_mic_inst`, first try heard** (q161 to q165): "right direction.
volume is fine at 100. doesn't come across as an instrument yet tho...
more melody?" (`techno`); "sounds like a dog barking. too repetitive"
(`dark rumble`); "this could almost be something. thru a moving phaser?"
(`dub plate`); 60% "with effects on top, could be cool" (`tech house`).
And of `grime` as a whole: "i don't like any of grime tbh. it sounds
cheesy and boring."

**Second try, the same day** (q166 to q169): every note is one slice of
one recording at another pitch, a tune of two bars on the riddim's
pentatonic that rises and falls; the fourth bar of four is another and
ends on the root; four-bar phrases are played or left out; a phaser of
four stages in the voice, moved from note to note, once round in eight
bars; and each engine finds where a recording is loudest (`spotsOf`,
`mic_spots`: six places) and the slice starts there, because a place by
chance was in a breath as often as not. Not tuned: the slice has the
pitch it was sung or spoken at.

**Second try heard** (q166 to q169): 50% on `techno`, `dark rumble` and
`dub plate` ("b and c are both fun in different ways. could see c if a
bit quieter"); `tech house`: "the instrument rhythm should be more
complex. still to the beat but like. syncopated?" So the tune now sits
on one of five syncopated figures of a bar (a tresillo, two of the
clave's kind, two all off the beat), the next of the five in the second
bar and another in the fourth (q170 to q172 ask). Not put into a preset
yet: the rhythm he chose 50% on is not the rhythm it has now.

**Three rough synth leads, built the same day** (his "synth, driven,
rough, heavy, ugly"): a hard-synced saw, a folded sine, a ring-modulated
square through a low sample rate. `x_lead_synth` is in sixths now (saw,
square, FM, sync, fold, ring), and the three presets that had it were
moved to the same instruments (`techno` 0.1, `melodic techno` and
`halftime` 0.25). Both engines within 0.6 dB of each other on one note
(scripts/voices/batch5.txt). q173 to q178 ask.

**The syncopated voice heard, and the rough leads** (q170 to q178).
Voice: `tech house` 100%, "i kinda like c. i wouldn't want this on for a
whole track tho. it's a tool that the story can build with"; `techno`
and `dub plate` 50%. Leads: `techno` "b c d are good. keep going too.
rougher. wider. more."; `dancehall` the synced saw; `dubstep` the folded
sine ("D ends up cheesy here"); `dark rumble` the synced saw ("i'd love
to hear other options still idk"); `tech house`, `footwork` none.
Applied: `x_lead_synth` on `dancehall` 0.6, `dubstep` 0.8, `dark rumble`
0.6 (it has no lead visits, so it is not heard there yet).

**The voice is the story's now.** A seventh visitor in the conductor
(`rVoice`, a generator of its own, so no other gesture moved): a reveal
named "voice" for eight or sixteen bars, not in the first sixteen, seldom
in the first third, most in the last, eight bars' rest after; and
sometimes in the space a drop of four bars or more leaves. The dial is
how often, and how many notes. With the conductor off the sequencer's
own phrases stand. Parity cases 67 and 68. On in `techno`, `dub plate`,
`dark rumble` (50%) and `tech house` (100%). q179 to q181 ask whether it
comes and goes as it should.

Still owed from his list: rougher and wider leads; stereo; more story
(other instruments in and out, level).

**Spread and Rough lead, built 2026-12-31** (his "keep building from our
plan"; of the leads, "rougher. wider. more.").
- `x_spread` (0 = as before): each strip that is not the bass, the kick
  or the snare goes to a place of its own between the speakers at equal
  power (hat +0.8, stab -0.7, skank +0.7, organ -0.4, lead +0.5, hand
  drums -0.9, sigh +0.6, siren -0.8, horn -0.6, drone +0.4 at full), and
  its sends go with it. On `tech house` the side comes up 2 dB at full;
  it is the quiet strips that move, so the number is small. q195 to q198.
- `x_lead_rough` (0 = as before), on any synth lead: up to six times the
  drive into a soft clip, the sides' difference up to three times, and
  the middle 11 ms late on one side and off the other. Both engines
  within 0.5 dB on four notes. q186 to q190.
Still owed: more story (other instruments in and out, level).

**Heard, 2026-12-31, 13:14 to 13:18** (q179 to q198).
- The voice in the story: `techno` "B, but shorter or rarer... like 15%"
  (x_mic_inst 0.15); `tech house` rarer (0.5, from 1.0) and "i don't
  actually like this rhythm pattern" (the two figures that were all off
  the beat are gone: four figures now, all beginning on the one); `dub
  plate`: "could we also take out the og melodic instrument" (not done:
  ask whether he means the melodica's hooks on that preset, or only while
  the voice plays).
- Spread (the doubled places): 50% on all four asked; `techno` "be
  interesting to hear 75" (0.6). Applied to `techno`, `dub plate`, `tech
  house`, `dubstep`, and `dark rumble` ("spread is cool"). Not asked of
  the other presets. On `dubstep` with a rough lead, "the full separation
  is too much".
- Rough lead: `techno` synced saw "More than D... i can barely tell";
  `techno` ring and `dark rumble`: rough and spread at full; `dancehall`:
  as built; `dubstep`: "meh still not it". So Rough at 100% is not rough
  enough to hear on the synced saw. `dark rumble` x_lead_rough 1.0.
- Open, asked three times now: `techno` and `dark rumble` have lead
  visits (`x_melodica`) at 0, so none of the leads he chose there plays
  outside an A/B clip.

**Decided in chat, 2026-12-31:** lead hooks on at 15% on `techno` and
`dark rumble` (`x_melodica` 0.15; "make it 15%"), and the melodica off
`dub plate` altogether (`x_melodica` 0, from 0.75; "no remove the
melodica entirely"). The horn only answers the melodica's hooks, so
`dub plate` has no horn either now, though `x_horn` is still 0.85.

**Rough lead rebuilt, and Sitting out, 2026-12-31** ("yep go for it").
- `x_lead_rough` now: twenty-one times the drive (it was six), the wave
  bent to one side, up to seven tenths of it held at a low sample rate
  (9 kHz down to 3), the sides' difference up to five times, the middle
  17 ms late on one side and off the other; and each lead brought down by
  a measured amount so it is about as loud rough as clean. Both engines
  within 1 dB on six notes. `dark rumble` has it at 100% from the first
  version, which he chose: it is a different sound now. q199 to q203.
- `x_sit_out` (0 = as before): a conductor gesture with a generator of its
  own. The hats, the chords, the snare or two of them fade right out over
  the first quarter of 4, 8 or 16 bars and back over the last (a recede 40
  dB deep, so their echo stays). Parity cases 69 and 70. At full, the
  default `techno` track keeps only three of them: the passes that clear
  gestures around drops take the rest. q204 asks. A second clip (hats
  alone, bars 32 to 48) rendered the same with and without, and was not
  asked: not looked into.

**The voice in tune, 2026-12-31.** Each engine measures the pitch of the
slice (80 ms from each loud place, autocorrelation at a quarter of the
rate, 90 to 500 Hz, only where it is half or more of the level) and
plays it within half an octave so that its pitch is the riddim's root;
the tune is on the two notes of the pentatonic under the root, the root
and the two over. 42 of the 48 loud places of his eight recordings have
a pitch (most 350 to 450 Hz), and the two engines find the same to a few
Hz: the dev engine was given the recordings and logs them, which is also
the first time `spotsOf` ran on a real engine. q205 to q208.

**Heard 13:39 to 13:41** (q199 to q204). Rough at 50% on `techno` (both
saws) and `tech house` (the square); "too much: between A and B" on
`dark rumble` and `dubstep` (0.25); Sitting out: "with, like this".
Applied: `techno` the synced saw at Rough 50% and x_sit_out 1.0; `tech
house` the square at Rough 50%; `dark rumble` and `dubstep` Rough 0.25.

**The station's parity failure is found and gone (2026-12-31).** Not
Wander and not an engine difference. The station takes its mix at the
start of the riddim in play; where that riddim starts depends on the
dials the mix has just set; so one switching-on leaves a state that
depends on what the dials were before. The Rust test switched it on
once from the day preset (riddim 216 at 21:00 started at ...144.70, mix
0.4907); the dev engine comes up with the station on, so its fixture
was of a second switching-on (start ...309.57, mix 0.4967). Wander only
made the difference visible, because its places print the mixed dials to
three figures. Both sides now ask three times more and are settled. All
tests pass.

**Heard and decided, 2026-12-31, 14:09 on** (q205 to q208, and in chat).
The voice in tune: `techno` 50% "it's good. maybe a little less on the
effects?"; `dub plate` "I like B, I like C, i want tracks with each";
`tech house` 50% and "could we try some brazillian rhythms"; `dubstep`
50%. In chat: now and then on other genres "try a bunch"; Wander's list
"do it"; leads "idk. maybe yes our new vocoder instrument" (read as the
voice instrument); `dub plate` "maybe just horn?".

Built and applied the same hour:
- The voice: six tenths of the phaser under the plain sound and less
  drive; a track has from half of the dial to all of it (`dub plate` at
  1.0, `dubstep` 0.5); `x_mic_brazil` over a half plays four figures from
  Brazil (q209 to q211). q212 to q214 try it where no lead fitted.
- `x_horn_alone`: where the melodica is at 0 the horn has the hooks to
  itself. `dub plate` 0.75 (q215).
- Wander's list is ten: the gated room (top 50%), the bass's presence,
  the supersaw, after the seven so the seven's numbers did not move. Not
  heard as the engine does it.
- Now and then (clap 25%, shaker 30%, clave 12% of tracks) on 31 presets
  across the genres. Not heard.
- Every fixture posted again; six tests of other dials hold the
  per-track things still. 214 pass.

**Heard 14:27 to 14:29** (q209 to q215). The figures from Brazil on all
three asked (`tech house`, `techno`, `dub plate`: x_mic_brazil 1). The
voice as a lead: `grime` 50% (and "i think the drums could go harder in
grime actually. more machine": x_kit 1.0, and q216 to q219 ask how),
`footwork` 50%, `halftime` 50% "sometimes" (0.3). The horn alone on `dub
plate`: "like this". `grime hook` follows `grime`.

**Claps, 2026-12-31 afternoon.** `grime` harder (q216 to q219): drum bus
85 / 65 / 60, kick punch 60%, gated room 25%, machine percussion 20%;
"but i still don't like the 'clap' like ness of it all. sounds cheesy".
Then, in chat: "none of those work. it's the last 2 drum sounds in the
clip. it's at the end of every phrase. clap clap"; "the hits currently
sound a lot like an actual clap right"; "realistic claps in general
should be used very sparingly"; and of a drum machine's clap: "yeah try
it".
- The two hits are claps written into the second set's grime break
  (voice 7 of the pattern), which had no dial. `x_break_clap` (rests at
  1: as written; 0: not played) and `x_break_clap_snare` (the snare has
  the clap's place). Parity passages 98 and 99.
- `x_clap_machine`: the clap that was the engine's until 2026-12-30
  (three bursts of noise and a tail; out of the history at 692c945^), by
  as much as the dial, in place of the four pairs of hands. As loud as
  the hands. Passages 100 and 101; one note of each compared in
  scripts/voices/batch6.txt.
- Now and then: the clap is on one track in twenty (it was a quarter),
  and is the machine's. Spread at 50% on every preset but `e1`, `plain`
  and `bare` ("add spread to the other presets yes").
- q223 to q228 ask handclap, machine clap or snare on five presets with a
  backbeat clap and on grime's two hits. Thirteen presets still have the
  handclap on the backbeat until he answers.

## MORE_CREATIVE_SOUNDS.md, built 2026-12-31 evening (nothing of it heard yet)

Eli wrote a spec (`MORE_CREATIVE_SOUNDS.md`) and said: "build it all if
so, save test runs to the end, lay out a big ole batch of ab tests for
me"; then "implement the spec as closely as possible unless it's wrong".
All twenty-four dials are built in both engines and rest at 0. **Not one
of them has been heard by anyone.** What is known of each is that it
fires, that the two engines write the same notes and the same script
(parity cases 71 to 80, passages 102 to 108), and its level in a render.

What to listen for is in the spec, feature by feature ("How it could
sound bad"). His rule from it: a thing marked cheesy, annoying or
"neither" on two genres is taken out, not left as a dial; "cool, but not
all track" goes to the relay, a spotlight or the wildcard.

- **The six weird leads** (`x_lead_weird`): chaos horn, bowed metal,
  throat, subharmonium, eski zap, swarm. One note of each is within 1 dB
  between the engines (`scripts/voices/batch7.txt`); the throat's bands
  differ by up to 5 dB (two moving band-passes).
- **Lead styles** (`x_lead_style`): ostinato, fog calls, sparks.
- **Voice**: collage (`x_mic_collage`), choir (`x_mic_choir`), the voice
  as a synth (`x_mic_synth`), the vocoder as an instrument
  (`x_vocode_inst`, `x_vocode_src`: your voice, the drums, stepped vowels).
- **Space**: `echo.pingpong`, `x_stereo_move`, `x_stereo_story`,
  `x_spectral_pan`, `x_space_chop`, `x_resonator`, `x_glitch_catch`,
  `x_fx_listen`, `x_tape_age`.
- **Story**: `x_spotlight`, `x_relay`, `x_volume_story`, `x_plot_twist`
  (fakeout, flip, three acts, false ending), and sit-outs that are placed
  after the drops and so stay (this changes `techno`, the one preset with
  Sitting out up).
- **Rhythm and scale**: `x_world_rhythm` (five palettes), `x_mutate`,
  `x_exotic_scale`. **The wildcard** (`x_wildcard`): one guest a track.
- Eight playground presets, each a parent with several of these on:
  `eski grime v2`, `zion choir`, `iron tunnel`, `acid throat`,
  `berlin ghost`, `gnawa sub`, `glitch box`, `alien drift`.

Where the build is not the spec's letter:
- Three parts were left out the first time and built later the same
  evening, each with a switch of its own that rests at 1 and does nothing
  while its dial is at 0 (so a question can ask about it alone):
  - `echo.pingpong_cross` (3A): with the ping-pong over 0.3, what of the
    send is on the left goes to the second head, so its first repeat is
    on the right. Which side the send is on is read from how loud its two
    sides are, not strip by strip. With Spread at 0 it does nothing.
  - `x_move_side` (3B): what differs between the two sides of the
    organ's strip (the pad plays there; it has no strip of its own) is
    0.6 to 1.4 times itself, once in 19 s, not 11 bars. It is small: the
    two clips of q283 and q284 differ by 34 to 40 dB under the mix.
  - `x_tape_ghost` (4D): half a bar before a scripted throw into the
    echo (on Tape age's share of them), the last half bar the loop
    played is read backwards into the chamber, 12 dB down. Only with the
    conductor on; the dub hand's own throws get none.
  Between the engines: the crossed repeat within 2.5 dB band by band,
  the pad's sides within 0.6, the ghost within 0.3 (peak 1).
- The sub-driven ripple (4D) lifts the chamber's return above 3.5 kHz by
  the bass's level; it does not move the tunnel or the phaser.
- The glitch catch is across the whole desk over 180 Hz (so the kick's
  click is caught too), and the sequencer triggers it, not the conductor.
- The evolving cell acts on the voice and the lead's ostinato, not on the
  acid sequence or the clicks. The voice's own sound is not muted where
  it opens the vocoder. The relay does not pan its two voices.
- The scales change the leads' and the voice's notes only. Hijaz has a
  major third and the riddims' chords are minor: that may clash, and only
  an ear can say.
- A wildcard's "plot twist" is whichever twist the track draws, not
  always the fakeout.
- The desk's new machines are the same sums in both engines but only the
  leads were measured against each other; the rest were heard to load and
  run on the dev engine and measured in the browser engine alone.

The batch for it is q229 on (fifty questions: weird leads, your voice,
the vocoder, space, the story, and the eight playgrounds against their
parents).

## 2026-12-31, evening: the clap answers (q223 to q228, on headphones)

- q223 tech house, q224 club 128, q225 deep house, q227 minimal: the
  machine clap (B) on all four. Saved: `x_clap_machine` 1.
- q226 ukg bounce: no clap, the snare (D). Saved: `x_clap` 0 (was 0.75).
- q228 grime's two hits at the end of the phrase: the machine's claps
  (B), "could wander to C" (the machine snare). Saved: `x_clap_machine` 1.
- q224, "can you make it b but quieter": `x_clap_quiet` built (every clap
  down by up to 12 dB, the drum under it untouched). q285 asks how much,
  on club 128: 3, 6 or 9 dB. Nothing saved until he says.
- q223, "would be cool to wander between tracks", and q228: `x_clap_wander`
  built, the share of tracks whose clap is not the preset's (of a hundred
  of those: 45 half hands and half machine, 45 the snare and no clap, 10
  the hands; a clap written into a break is played by the snare). Saved
  at 0.3 on tech house and grime. It cannot be asked as a clip: it is one
  draw a track. The hands are in it at 3 tracks in a hundred, by his rule
  of the afternoon ("very sparingly").
- Both are in the sequencer of each engine and the notes agree
  (`parity.rs`, passages 109 to 111).

## 2026-12-31, late evening: the creative batch answered (q229 to q285, on headphones)

He went through all of it. Nothing was called cheesy or annoying, so
nothing is taken out. The word that came back most was "wander".

What was built for the answers:
- **Pools** (`x_lead_weird_b`, `_c`, `x_lead_style_b`, `x_world_rhythm_b`,
  `_c`, `x_exotic_scale_b`): a track draws its lead, its way of playing,
  its groove palette and its scale from the preset's choices. The dial's
  own counts twice, so with two others up it has half the tracks. "This
  track:" names what was drawn. (`POOL` in `music/lean.rs`, `poolKeys` in
  `desk.scd`.) A pool is a cross of its dials: grime's "A and D" (eski on
  an ostinato, subharmonium in sparks) also gives eski in sparks.
- **Wander with a range**: four more dials wander, each inside a range of
  its own that the movement inside a track keeps to: `echo.pingpong` 50 to
  80 (q252: "wander 50->80 even within a track"), `x_space_chop` 25 to 50
  (q255), and on one track in two `x_fx_listen` 25 to 40 (q258) and
  `x_resonator` 25 to 60 (q251; off on the other tracks).
- **The fakeout** leaves the three bass strips alone (q262: "the bass
  should not be involved in the fake out"): read as, the bass lands on
  the one and the rest lands late. That reading is the agent's.
- **The wildcard**'s guests are at the levels he chose (the drums talk
  25, spectral pan 50, listening 33, the voice as a synth 40, ping-pong
  65, chop 40, singing drums 40), and it has an eleventh, "an evolving
  cell" (`x_mutate` 0.5; q243: "i wouldn't want this thru the whole track
  but b is nice". A guest is still a whole track of it, one track now and
  then: inside one track it is not built).

What was saved, preset by preset, is in each file's header. In short:
techno (throat, or eski zap or swarm; ostinato or fog calls; rough 50;
collage 50; the voice as a synth 40; the drums talk 25; ping-pong 65;
movement 50; glitch catch, stereo story, spotlights, relay, volume story
on; a plot twist on one track in two), grime, dark rumble, dubstep,
footwork (leads and styles; grime's stepped vowels; footwork's glitch
catch), psydub (Hijaz one track in three, chop 40, movement 50), tech
house (palettes), dub plate (choir 100 with collage 50, ping-pong 65,
spotlights, old tape), halftime (the voice as a synth 90, pad 60),
berlin chord (drums talk 25, chop 40, spectral pan 50, movement 50),
minimal (singing drums), steppers (listening, old tape), club 128 (the
machine clap 9 dB quieter, q285).

Guesses of the agent's in that, to be undone if wrong:
- `x_tape_age` 1 on dub plate and steppers: he chose the ghost over no
  ghost with the tape at 1 in both clips; the tape's age alone was never
  asked.
- `x_stereo_move` 0.5 on psydub and berlin chord: he chose the pad's
  sides breathing, which needs movement; 0.5 is what he chose on techno.
- Tech house's palettes are its own, the bells and Euclid's: "all" was
  four and a pool holds three.
- techno's spotlight, relay, volume story and stereo story are at 1, as
  the clips he chose were.

Left as they are:
- All eight playgrounds: "keep". Of acid throat: "not sure about the
  throat noise tho". Not changed; which lead instead is a question for
  him.
- `echo.pingpong_cross` (q279 "either", q280 "not a big diff"): rests at
  1. `x_tape_ghost` and `x_move_side` (B on both genres each): rest at 1.
- q250, singing drums on techno: none. q237, the double harmonic on
  psydub: "c is off" (once; the rule asks for two genres).
- q254, the chopped space: "a sweet technique and we need a lot more of
  it". It is on berlin chord and psydub and in the wildcard; more presets
  have not been given it unheard.

## 2026-12-31, night: the critique of the creative batch, fixed

`MORE_CREATIVE_SOUNDS.md`, section 13, listed five bugs and a list of
shortcuts in the build; section 14 there says what was done about each
and what was measured between the engines. What it changes in what he
heard:

- `techno`: the throat, the zap and the swarm are heard where there are
  recordings (they were not: the voice as a synth took every lead
  note). The second echo head is heard under the ping-pong. The singing
  drums, the drums that talk and the listening effects stop when the
  conductor cuts the drums. A track that draws the preset's own palette
  has Brazil's figures on the chopper and the ostinato.
- `halftime`: its square lead in one stretch of ten.
- `eski grime v2`: the voice is not heard over the vocoder it plays
  (`x_vocode_mute` 0 brings it back).
- A relay's voices are a side each; the evolving cell reaches the acid
  line and the clicks; the Hijaz reaches the arpeggio and the singing
  drums' tuning. Each has a switch that rests at 1.

To ask him (q286 on): the flare on throws or on every snare
(`x_listen_throws`); the voice heard or not under the vocoder; the
relay's sides; the scale on the arpeggio (the Hijaz's major third
against a minor chord was already a doubt); the fakeout with the bass
on the one (q262, never heard as built); which lead for `acid throat`.

## 2026-12-31, night: the bass's notes (`BASSLINE_VARIETY.md`), built and asked

Seven dials, all at 0 on every preset, none heard. What each writes is
in `spec.md`, "More variety in the bass's notes". The questions, all
under "Bass notes", 16 to 32 bars each:

- **B1, what the old dials can do** (q293 to q296): Restless and
  Melodic at full on techno (and with Subject at 0), dub plate and tech
  house; Switch-up across a drop on techno. If these are enough on a
  preset, it needs none of the rest.
- **B2, unlock** (q297 to q299): techno, tech house, darkpsy, at 35%
  and at 100% with Restless full.
- **B3, more notes** (q300 to q306): dub plate, steppers, techno,
  dubstep, tech house at 40% and 100%; on dub plate and techno each
  kind alone. The spec's rule holds: cheesy or annoying on two genres
  and it comes out.
- **B5, the turnaround bar** (q307, q308, q317, q318): techno, tech
  house, steppers, dubstep. On the last two the track is "in threes",
  so the bar that turns is the sixth, whatever the label says.
- **B6, more chords** (q309 to q312): techno, dub plate, dubstep, deep
  house.
- **B4, a second style** (q313 to q316): which styles a techno, tech
  house, dubstep and steppers track could also have. His answers are
  what goes into `feel_bass_b` and `_c`: nothing is set until then.

And q286 to q292 are the open questions of the critique's fixes (above).
Nothing goes into a preset until he answers.

## 2027-01-01: the chopper on more presets, and the five left over

**q319 to q337, "chopped space, more presets".** He said of q254 "a
sweet technique and we need a lot more of it" and of q255 "would like
25-50 range", and asked for it in wander on more presets. Each question
is a preset with the chopper at 0, 25% and 50%, wander off. A yes is
`x_space_chop` 0.4 in that preset (the wander's range for it is 25 to
50 already, on every preset that has the dial up). Twelve clips are
without the conductor; on dub plate, steppers, dubstep, deep 140,
halftime, jungle dub and digital dub the returns are empty until a
throw, so those have the hands on and sixteen bars. Ambient dub is not
asked: it is beatless and the chopper does not run.

**q338 to q347, "The five left over".** `x_listen_ripple` (q338 iron
tunnel, q339 techno), `x_glitch_spare` (q340 techno, q341 footwork, the
clips of q259 and q260), `x_relay_wide` (q342 acid throat, the acid
line; q343 techno, the vocoder), `x_just` (q344 the swarm at 0, 50 and
100; q345 the sigh), `x_stereo_blooms` (q346 techno's wash, q347 a
bloom on dub plate with the recordings). All five are at 0 everywhere
until he answers. Guesses of the agent's in them: the ripple's amounts
(15% of the tunnel's brightness, 35% of the phaser's place), the just
intervals (five-limit, the minor seventh as 9/5), the bloom's four
sixteenths.

## 2027-01-01, later: extending what he chose

Eli: "i keep asking for wandering but it's still opt in", then "going by
what i've already chosen, you can extend those choices for me? if im
just going to be saying yes to almost all of 62 questions we can
shortcut". He stays with opting in; he does not want to be asked preset
by preset for a thing he has already said yes to.

**Done.** The space chopper at 0.4 in nineteen more presets (q254, q255;
q321 to q337 retired, q319 and q320 kept as a check on dub plate and
steppers).

**His record.** Of 124 answers where A was "as it is": the new thing 103
times, as it is 21. In the creative batch (q229 to q285) the only noes
were the singing drums on techno (q250), the double harmonic on psydub
(q237), the evolving cell for a whole track (q243), one lead on
footwork (q236) and a doubt about the throat (q274).

**Offered, and done at his word the same day ("yes do it")** (each a yes on two genres, so by the standing rule
it may go to the rest of its family; none is outside techno, the
playgrounds and the presets asked):

| What | He said yes on | Would go to |
|---|---|---|
| Ping-pong, wandering 50 to 80 | dub plate, techno | the dub and techno families |
| Glitch catch | techno, footwork | the presets with a drum machine's beat |
| Spotlights | techno, dub plate | every preset with the story on |
| Movement at 50 | techno, psydub, berlin chord | every preset that has Spread |
| The drums talk at 25 | techno, berlin chord | the techno family |
| The collage at 50 | techno, dub plate | every preset (heard only with recordings) |
| The voice as a synth | techno, halftime | not clear: 40 on one, 90 on the other |

Yes once only, so not offered: the stereo story, a relay, creeping in,
effects that listen, the choir. And the wildcard (`x_wildcard`, at 0 on
every preset) would do most of what he is asking for with one dial: a
share of tracks get one of eleven things he has said yes to, at the
level he chose, named in "Now playing".

What went where (55 presets; not `e1`, `plain`, `bare`, `biokinetics`,
`random`, `deep night`, nor the eight playgrounds; only where the dial
was at 0):

- `echo.pingpong` 0.65: the roots dub, deep dub and techno lists (23).
- `x_glitch_catch` 1: techno, house and garage, jungle, dubstep and
  grime, psytrance (27; not a beatless preset).
- `x_spotlight` 1: every preset with the conductor on (54).
- `x_stereo_move` 0.5: every preset with Spread up (53).
- `x_vocode_inst` 0.25 with `x_vocode_src` 0.5: acid warehouse, melodic
  techno, electro.
- `x_mic_collage` 0.5: all (54; heard only with recordings).
- `x_wildcard` 0.5: all (56 with techno): half the tracks get one of
  the eleven guests.

Guesses of the agent's in that, to be undone if wrong: which lists are a
"family" for each (dancehall and downtempo got no ping-pong or glitch
catch); glitch catch at its full odds everywhere, as on techno and
footwork; the wildcard at a half. The wildcard's guests include three
things he has heard once or said no to on one preset (a relay, effects
that listen, the singing drums he turned down on techno): a "not this
one" from him takes a guest out of the list.


## 2027-01-01, morning: q286 to q305 answered (headphones)

Twenty answers in thirteen minutes, while the agent fixed bugs. Nothing
has gone into a preset and nothing was built: most of what he asked for
is a thing that does not exist yet (below).

**The critique's fixes (q286 to q292).**

- q286, the flare on throws only: "No difference I can hear".
  `x_listen_throws` stays at 0.
- q287, `eski grime v2`: the voice heard over the vocoder (B). The
  preset has it unheard now: `x_vocode_mute` 0 there.
- q288 a relay's sides, q289 the Hijaz on the arpeggio and the singing
  drums, q290 the evolving cell on the acid line: all as built (A).
- q291, the fakeout with the bass on the one: "i don't hear a diff
  here. what i meant was, great to have a fakeout section, but there
  was a brief bass hit on the one at the front of that section and it
  sounded weird." So the rebuild went the wrong way: he wants the
  fakeout, without that one bass note at its front. And the two clips
  sounding the same to him is a fault of its own to look at.
- q292, `acid throat`'s lead: "should wander between a b d not c": the
  throat, the chaos horn and the subharmonium from track to track, not
  the eski zap.

**The bass's notes (q293 to q305).** One answer, many times: yes, and
it should wander between tracks, up to a ceiling he named.

| What | Preset | His answer |
|---|---|---|
| Restless and Melodic at full, Subject 0 (q293) | techno | C, "c is cool but this should all also wander between tracks" |
| Restless and Melodic at full (q294, q295) | dub plate, tech house | the fullest, "same answer" |
| Switch-up (q296) | techno | yes (B) |
| Unlock (q297) | techno | 35%, "wander" |
| Unlock (q298) | tech house | "maybe 50 and 50 max and also wander between" |
| Unlock (q299) | darkpsy | "maybe wander to 15 or 20" |
| More notes (q300) | dub plate | 40%, "wander to 40 max" |
| More notes (q301) | steppers | "wander to about 15%" |
| More notes (q302) | techno | "wander to 25%" |
| More notes (q303) | dubstep | "wander to 15" |
| More notes (q304) | tech house | "wander to 20%" |
| More notes, which kinds (q305) | dub plate | no kind chosen, "wander to 15%" |

(Tech house, the same night, where he heard it not said: "can you
reduce the melodicness of the bass in tech house". Free bass went from
100% to 40%, Unlock from 50 to 30, More notes from 20 to 10; the
amounts are the agent's. So q295's "the fullest" and q298's and q304's
ceilings were more than he wants on it.)

**What that asks for, not built.** Wander's between-tracks draw reaches
none of these dials: Restless, Melodic and Subject are generator
inputs (`feel_*`, `x_subject`), and `x_bass_unlock` and `x_bass_notes`
have no range in the wander. To do: a per-preset ceiling for each
(0 to the number he gave), drawn per track like the lead and the
scale; then his numbers into the five presets, and by his standing
rule to their families. q305's "wander to 15%" is read as the kinds
wandering too (the agent's reading: he chose none of the three).
q306 to q320 and q338 to q347 still wait in the queue.

## 2027-01-01, morning, the rest: q306 to q347, and what was built

He answered the whole queue (nothing waits) and said "do the next
buildout". Built, in both engines, none of it heard:

- **Free bass** (`x_bass_free`): a track takes a place between the
  preset's bass and q293's C (Restless and Melodic full, Subject 0).
- **Wander reaches the bass**: Unlock and More notes are ceilings (a
  track has from nothing to the dial), and one track in three has no
  turnaround bar.
- **A fourth bass style** a track may draw (`feel_bass_d`).

**His answers.**

- q306, which kinds of More notes on techno: "all of the above but
  only occasionally". The kinds stay at all; the ceiling is 25.
- Turnaround bar: every fourth bar (C) on techno ("wander"), tech
  house ("i like"), steppers and dubstep (q307, q308, q317, q318).
- More chords: techno "wander between"; dub plate yes, "wander. but
  maybe passing notes when the end of one is the same as the start of
  the next?" (not built); deep house no; dubstep: "dubstep needs more
  work. cheesy regardless. the bass needs an overhaul. more driven and
  dirty without being overdriven to static. more complex. then we can
  add rare chords" (q309 to q312).
- A second style: techno "all! wander!"; tech house "love em. wander
  between and also within. not offbeat pump tho."; dubstep "all";
  steppers walk and pulse, not dancehall (q313 to q316). Within a
  track is not built.
- Chopped space: yes at 50 on techno and tech house, "it should be
  wandering. could even change mid track" (q319, q320). Both have it
  at 0.4 with the wander's 25 to 50 and its movement already.
- The ripple: yes on iron tunnel, "subtle" on techno (q338, q339).
  The catch that spares the kick and bass: no, twice (q340, q341).
  The relay: on acid throat "a and c are fine" (none, or the acid
  line first); on techno the vocoder and the lead (q342, q343). Just
  intonation: "a or b. subtle" on the swarm, no on the sigh (q344,
  q345). The stereo story wider: yes in techno's wash and on dub
  plate's bloom (q346, q347).

**Into the presets as he said**: techno (Free bass 1, Switch-up 1,
Unlock 0.35, More notes 0.25, turnaround 1, More chords 0.5, styles
8, 7 and 9, `x_relay_wide` 1, `x_stereo_blooms` 1); tech house (Free
bass 1, Unlock 0.5, More notes 0.2, turnaround 1, styles 12 and 13);
dub plate (Free bass 1, More notes 0.4, More chords 0.5,
`x_stereo_blooms` 1); darkpsy (Unlock 0.2); steppers (More notes
0.15, turnaround 1, styles 5 and 3); dubstep (More notes 0.15,
turnaround 1, styles 14, 19 and 20); iron tunnel (`x_listen_ripple`
1); acid throat (its lead drawn among the throat, the chaos horn and
the subharmonium); eski grime v2 (`x_vocode_mute` 0).

**Extended to the families, not heard there** (a yes on two genres or
more; only presets with Wander on and the dial at 0; each file's
header says so): Free bass 1 on the roots dub, house and techno lists
(23 presets); the turnaround every fourth bar on those and the
dubstep and grime list (28); More notes to 15, the least he named,
on the same (27); Unlock to 20 on the house, techno and psytrance
presets with a locked bass (12).

**Guesses of the agent's, to undo if wrong.** More chords at a half
for "wander between". One track in three without the turnaround. On
dub plate, 40 for More notes from q300, though q305 said "wander to
15%" of the kinds. Free bass at full everywhere. The extensions'
amounts. Not applied: "a or b" answers (acid throat's relay, just
intonation on the swarm) stay as saved.

**Asked of the extensions (q352 to q356, 2027-01-01).** Free bass
on `black ark` and `deep house`; the turnaround, More notes and
Unlock together on `melodic techno`; the turnaround and More notes
on `lovers rock`; each "as it was" against "as saved now". And the
chopper on techno (q356): steady at 40 against off, in to 50 and
off again. Measured for it: a drift from 25 to 50 and back is 44 dB
under the clip against a steady 40, so the movement inside a track
that is built is next to nothing to hear, and the question is
whether "could even change mid track" means stretches without it.

**The fakeout, rebuilt 2027-01-01 (q348 asks).** Why q291's clips
sounded the same: with the three bass strips left in, the bar of the
fakeout was as loud below 120 Hz as the drop itself (-15 dB either
way) and only the snare was missing. And the hit at its front was the
ride's shape: it came down over a step and through a 60 ms lag, so
whatever fell on the one played. Now the whole band is down, the bass
with it, from one step before the drop (a ride of shape 4): the bar
measures -45 dB below 120 Hz where the drop is -14, the one included,
and the band lands a bar late.

**Dubstep's bass, built 2027-01-01 (q349 to q351 ask).** `x_bass_dirt`
("Dirt", at 0 everywhere): the reese layer's notes become a driven
voice through moving vowel filters, a different gesture on each note
in a riff of four bars (`spec.md`, "Dirt"). Asked on `dubstep` at 50%,
100% and 100% with the layer at full; on `dubstep wobble` at 60% and
100%; and on another day's `dubstep` track at 100%. Found on the way:
on `dubstep` the older character strip (`growl`) is nearly silent
(30 dB off its fader moves the mix by -48 dB), so what he called
cheesy was the body and the reese. If he picks one, it goes into both
presets and the question of the wobble's score under it is next.

**Styles inside a track and the join, built 2027-01-01 (q357 to
q359 ask).** `x_bass_within`: on a share of tracks every chapter
draws another of the preset's styles, chapters of 32 to 48 bars
(q314; asked on tech house and techno, each with the change eight
bars into the clip). `x_bass_join`: a short note into the new bar
where the bass ends a bar on the note the next starts on (q310). His
words could also mean only where the chord changes, which is one bar
line in 45, or something about the chords and not the bass: q359
asks which. Both at 0 on every preset until he answers.

**His answers to q348 to q359 (2027-01-01, 11:20), and what was done.**

- q348, the fakeout: "b sounds good yep". As built.
- q349 to q351, Dirt: "all cool!" of 50 and 100 on dubstep, 60 on
  dubstep wobble, "in between" as saved and 100. Dirt 60% on both.
  Not extended to `techstep` and `amapiano`, which have a reese layer
  too: asked, he said "nah maybe not".
- q352, q354, q355: Free bass on black ark, the three on melodic
  techno, the turnaround on lovers rock: as saved. q353, deep house:
  "for deep house it should be calmer than B. but jazz house would
  fit great". Deep house has Free bass at 0 again, and a new preset,
  `jazz house`, is deep house with it; then, at his word ("maybe add
  it and a lead and a bit more melodic"), the acid sequence at 40%,
  the lead's hooks at 50% and Melodic at 50%. Amounts the agent's.
- q356, the chopper: B, off, in and off again. Built: a stretch of
  its movement that goes down goes to nothing and rests there
  (`spec.md`, "Wander"). Not heard as built.
- q357, q358, styles inside a track: "no i take it back, just the
  change we already have after the drop sometimes." `x_bass_within`
  stays at 0 everywhere; the dial is left in, off.
- q359, the join: B. On at 100% on dub plate, and on techno by the
  agent (it has More chords too).

## 2027-01-02: classic basslines (q403 to q409 ask)

**T17.** A Roots dub track that plays a classic riddim's bass line,
as it is written, under the generated band is known for that riddim
and sits well (`spec.md`, "Classic basslines"; his asking,
`docs/ROOTS_RIDDIM_CATALOG_SPEC.md`). Seven of the thirteen lines are
asked, the seven whose transcriptions had two sources that agree:
Real Rock (q403), Sleng Teng (q404), Stalag 17 (q405), Ba Ba Boom
(q406), Cuss Cuss (q407), Swing Easy (q408), Tempo (q409). Each is
eight bars from the sixteenth with no conductor, on `dub plate` and on
`steppers`: the same track of the same day. What may be against it,
and is the agent's to say: the lines were written from transcriptions
nobody here has heard against the records; the presets play them at
95 to 117 BPM, where the records are at 140 to 180 in this counting;
and the sources' light swing on the eighths is not played. A line he
says is off is corrected or taken out of `config/riddims.tsv`; the
six not asked (Nanny Goat, Rougher Yet, Mr Bassie, Shank I Sheck,
Cherry Oh Baby, Satta Massagana) had one source each and are asked
next, or go with what these say of that source. (2027-01-02, a
check against the web: Tempo's last two notes changed and q409 was
rendered again; Satta moved half a bar; Ba Ba Boom's sources disagree,
which q406 may settle. `STATE.md`.)

**T17, slides.** A few notes of a line slid into (the slides are the
agent's, not the records') are better than every note struck. q412
Real Rock, q413 Cuss Cuss, q414 Swing Easy: the same eight bars with
`x_line_slide` at 0 and at 1. q410 asks Bobby Babylon (one tab behind
it) and q411 Satta Massagana where the check moved it. q415 asks
Boops (54-46); q416 Sleng Teng struck or slid, the slide being his.
