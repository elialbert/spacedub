# STATE.md

State of play. Overwrite this file whenever the state changes, and keep it
short. History is in `git log`.

## Now

**A review of the whole repo, with its fixes, in both engines** (2026-12-28, late; Eli: "do a big ole review, bugfix, and code cleanup"). Five readers took the conductor, the sequencer and generator, the sound and the sub's protection, the panel, and the browser app; each finding was checked before it was fixed. Nothing was played. **The panel was restarted for it. The live SC engine was off (`state/off`) and loads the new code when he turns it on; the panel page wants a reload.**
- **The sub's protection: nothing found.** Every path to the outputs goes through the master bus in both engines, every feedback loop is bounded, and twelve renders with everything pushed peak at -1.0 dBFS. `scripts/check-safety.py` now also drives the rumble (the Rust check already did) and refuses to run against the real engine: with the real engine on "Phone only" it would have switched the speakers on and played its tones.
- **What changes in the music** (all on presets with these dials up; at 0 nothing moves):
  - **Arc and the main drop agree.** With Arc at half or more and no breakdowns, the script lengthened and cleared the way for the dub drop nearest three fifths of the way, while "the main drop" (the riser, the new bass, "main drop in N bars") was the longest dub drop, often an early sub-out: on `dub plate`, `deep night`, `black ark` a third of the tracks pointed at two places. The main drop is now Arc's (`mainOf` / `main_of`).
  - **No throw into a voice the intro, the outro or Arc's longer drop has cut** (`x_causal`): 25 such throws left the 14 dumps that moved.
  - **A drop that lands in a bar of psytrance triplets** (`forest psy`, `darkpsy`) has its downbeat bass note and its heavy first note: the first beat of that bar is the phrase's (`sc_perf_37` is that passage).
  - The signature move no longer strikes the spring twice on one step; a pad that is the saved voice is not sent at no level (SC); Totally random leaves a one-file tape's strip alone, as the comment said.
- **Browser version**: a page left open about half an hour before Start played on the engine's built-in settings (the controller's signs of life had filled the event queue and pushed the preset's dials out; `tests/timing.rs` has it); the five-minute look for aged recordings sent every recording to the sound thread again and cut one that was playing; the page's saved copy could hold a new page beside an old engine, and broke `/index.html` for a returning visitor; a mark the browser would not keep was reported as kept; a sleeping strip's duck played on its next note; "Save tuning" did not reach Totally random; `spacedub-cli --preset` with a misspelt name rendered the saved tuning without a word (it now stops).
- **Panel**: the same-origin check passed any page whose name agreed with the request's Host (another site can arrange that); it now wants one of this machine's names. **If the phone's page ever cannot connect, look at `known_name` in `panel/server.py` first.** Also: the stream no longer allows any site's page to read it; "Build & drop now" and the build dials doubled on every rebuild of the page (both pages); a mark pressed while disconnected lost its note; held pads let go when the page is hidden; the Calibrate form is read again when its tab opens and saved whole or not at all.
- **Checked**: 119 Rust tests; the 14 dumps and one passage that moved were posted again by the dev SC engine and match line for line (`tests/parity.rs` now names every fixture that moved in one run); `check-safety.py` on the dev engine, all ok; `browser.mjs` and `smoke.mjs`, all ok; the origin check tried on a dev panel.
- **Found and left for Eli, because they change what he has tuned by ear:**
  1. **The sequencer's `hash` and the tone drift are linear along time**, not only across salts (the "Known gotchas" entry is half of it). `x_triplets` stretches fall exactly every 12 bars for a whole riddim; break chops sit on a lattice; a voice's drift is a slow sawtooth that in two riddims of three only falls; the bass persona that leads is "abyssal" 60% of the time. The fix is small (pass the arguments through `seedMix` in both engines and the conductor's copies) but re-deals every hashed choice on every preset, and every fixture.
  2. **Switch-up on a wobble with one held note a bar has no second phrase** (`dubstep`: 12 of 68 chapters say "new bass" and play the same). **The subject's accents on locked styles last one block** (the "passing note grows" rule raises them), and its imprint shortens wobble and reese notes the spec says keep their lengths (`dubstep` bar 2: 6.7 steps for 7.5). All in `riddim.scd` / `riddim.rs`, each a few lines.
  3. **The intro still has throws, visitors and voices in it**; `spec.md` now says so instead of "nothing of the script's own". Say if it should be empty.
  4. Under Switch-up the second bass of a duet block and the mark's record still use the plan's phrase. Drop impact's heavier kick never plays on a one-drop riddim (no kick on the drop's step).
- **Not done**: the browser's big copies on the sound thread at a Mark and a tape load (a dropout is likely, not measured); no timeout on the outside fetches; `STATE.md` itself, which is 700 lines of history under "Now" and was asked to be short.

**Story is built, in both engines: one main drop a track and eight dials around it, on 36 presets** (2026-12-28, night; Eli read [`STORY_PLAN.md`](STORY_PLAN.md), answered its questions and said "all in one go im busy rn"). `spec.md`, "Story: the ninth batch", has the table, every figure and where the build left the plan. Not heard. **The live SC engine needs a restart and the panel page a reload** (the engine was off, `state/off`, the whole session; nothing was played on the speakers).
- **His asks and what answers them**: the rising build once a track is **Once a track** (`x_once`): he said it is the pitched riser, so the Siren visitor and the tape brake are as they were. A new bass pattern or triplet bass at the drop are **Switch-up** and **Triplet drop** (`x_switch`, `x_drop_trip`): the new phrase stays until the plan next changes the bass (his answer), the triplets are four bars after the main drop and two after another. The story is **Intro, Arc, Saved for the drop, Outro, Signature move** (`x_intro`, `x_arc`, `x_saved`, `x_outro`, `x_motif`).
- **Where they are**: a new group on the Dials tab, **Story**, under The conductor, in both pages. All eight rest at 0, where every script and note is what it was. Most need the conductor on and a build dial up.
- **Where to start him**: `tech house`, Start, and read "Now playing": it says "intro", then "main drop in 12 bars" counting down, "triplet drop", "new bass", "after the main drop", "outro", and which voice is saved for the drop. Then `dubstep` (every dial high: the second drop should come back with another wobble), `dub plate` (a short intro, the bass in on bar 8, a signature throw every sixteen bars), `jungle dub` (the bass and the break's kick held back for sixteen bars; after the main drop another break). To hear one dial: Story group, the dial to 0 and to 100% on the same preset. **Build & drop now** is always played as a main drop, so it is the quick way to hear Switch-up and Triplet drop (with either at 50% or more).
- **What to ask him**: (1) Is one pitched riser a track right, and are the small builds too small (half the filter build, a breath of half a beat, no roll ending)? (2) Is the second bass phrase different enough? On a locked bass (`techno`, the house rolls, `techstep`, `dubstep`) it is the same grid with one change: the last beat answers on another note, every fourth note up an octave, or the last beat left empty. (3) Do the broad triplets (six notes to the bar, on the dub and jungle presets) sound like a drop or like a mistake, and is the gallop on the phrase's notes better than on the root? (4) Are the intros too long (16 bars on house, techno, jungle, `dubstep`)? (5) Is the saved voice missed before the drop, or just missing? (6) Does the signature throw read as a signature, or as a loop? (7) The plan's 7.2 (a spoken line moved into the intro and the outro) is not built: does he want it? (8) The tape brake still comes three or four times a track on eight presets: leave it?
- **Checked**: 118 Rust tests (`cargo test --release`; `tests/story.rs` is new: eight; one more in `tests/safety.rs`). The two engines write the same story and play it the same: six new dumps and six new passages from the dev SC engine (`sc_dump_24` to `29`, `sc_perf_31` to `36`, about 2,850 notes), and **every fixture of a preset that got the dials was posted again** (sixty in all, the three with the station among them). At 0 nothing changes: every older dump and passage passed untouched before the presets were given the dials, and the dev engine posted `sc_dump_14` as it was. The limits with the Story dials at their most on eight presets (peak -1.00 dBFS, the sub's loudest second -8.6 dB or less, under 25 Hz -42.9 or less). The browser page in muted headless Chrome (`browser.mjs`, all ok, the Story group and its eight dials among them). **Not checked**: `check-safety.py` on the dev engine (the master bus and the desk's signal path were not touched), a real phone. The panel page against the dev engine and a dev panel in muted headless Chrome shows the Story group with its eight dials; none of them was moved from that page.
- **For the next agent**: the older tests of the builds (`tests/drops.rs`, two in `tests/safety.rs`) hold the Story dials at 0, because they measure a build at a bar of a preset's riddim and Story moves the drops; `tests/story.rs` and `the_story_at_its_most_stays_inside_the_limits` have them up. `tests/swap.rs` leaves out `config/presets/random.yaml` (the page's Totally random button writes it; it is not in the repo). Posting fixtures again after a preset changes: the throwaway script parsed `CASES` and `PASSAGES` out of `tests/parity.rs` and called `scripts/dev-post.py` for each (the station ones by hand: the clock, three seconds, `/sd/station/set 1 day night`, the dials, seven seconds, then the dump; with less than a second after the clock the station mixed for the hour before); sixty fixtures take a quarter of an hour.

**Where things stand** (all committed, pushed and live on the web version):
- **He has heard the jungle batch on the SC engine and likes it** ("i think it's awesome"). His one note so far: the small drums between the big hits were quiet for a dnb break. Answer: **Break squash** (`x_break_squash`, the break's group), at 60% on the eight presets; **ask him whether 60% is enough.** He has not said anything yet about the reese, the pad, the stretch, the rewind, or the questions below.
- **He renamed two presets**: `dub tech` is now `techno`, `atmospheric` is now `atmo dnb`. **He edited `dubstep` on the panel** (more bass presence, deeper, less crunch, the kick's strip high-passed at 260 Hz, a little metal chord and squelch): the file is his, leave it. (His save dropped Break squash, because the engine he saved from did not know the dial; it was put back at 60%. **Any preset he saves before restarting the engine loses the new dials the same way.**)
- **One test margin is lower by his word**: the break's safety test asks 28 dB between the bass and 5 to 25 Hz, not 30 (`spec.md` has the figures). Nothing in the signal path changed.
- **The live SC engine needs a restart for Break squash and the renames** (he was listening on code from before them), and the panel page a reload.
- The dev engine and dev panel of the jungle session are stopped. 109 Rust tests passed then.

**Jungle and drum and bass: the whole plan is built, in both engines: the break, the bass, the atmosphere and the form, with eight presets** (2026-12-28; Eli: "keep going do it all! i'll listen later"). [`JUNGLE_DNB_PLAN.md`](JUNGLE_DNB_PLAN.md) is the plan; `spec.md`, "Jungle and drum and bass: the eighth batch", has what was built, where it left the plan and every figure. Not heard. **The live SC engine needs a restart and the panel page a reload** (the engine was off, `state/off`, the whole session; nothing was played on the speakers).
- **The idea**: jungle is a dub riddim at half time with a break at double time over it. The riddim stays at 80 to 88 BPM and a new layer in the sequencer plays the drums at twice that. The same layer at the riddim's own tempo is two-step, breakbeat and dubstep. No samples: it is the machine's own kick, snare and hat.
- **Built (the plan's four batches)**: Tempo pin (`x_tempo_pin`, Tempo & form) and a new group on the Dials tab, **The break**: Break, Double time, Which break (halftime, two-step, roller, shuffle, funk break, tearout), Chop, Break pitch, Break swing, Break grit, Break squash. A ride (the hat with `ring`) and a crash. The conductor aims its throws at the break's hits; the builds play the break clean on a drop and cut it hard at the end of a build. In the Bass group: **Reese movement** (`x_reese_move`: the reese layer's filter opens, closes, swells or wobbles over each note) and three Bass buttons, **Sub roller, Reese steps, Wobble** (`feel_bass` 14 to 16). In Chords & melody: **Pad** (`x_pad`, a held chord with a slow front on the organ's strip) and a switch, **Rave stabs** (`x_rave`). On the Outside tab: **Stretched** (`x_mic_stretch`, recordings at half speed and their own pitch, in grains) and **Fast chat** (`x_mc_fast`, the MC's ragga pace without the dembow). In the conductor's group: **Rewind** (`x_rewind`: on a share of the builds the tape brakes over the last bar and the breath, and catches up on the drop); and under a double-time break the build's roll is one step faster and tuned with the break.
- **A bug found by measuring, fixed in both engines** (`BUGS.md` 51): the bass layer was in opposition to the bass's own second harmonic and took up to 2.4 dB off 70 to 160 Hz. It is turned over. **So every preset with the layer up (`deep house`, `tech house`, `piano house`, `club 128`, `ukg bounce`) has a little more low-mid bass than he heard**: ask him whether the house presets' bass is better or too thick now.
- **Presets (eight, 39 in all)**: `jungle dub` (from `dub plate`: pin 86, the funk break at double time), `ragga jungle` (from `black ark`: chopped hard, the MC and the siren up), `halftime` (from `deep night`), `techstep` (from `tunnel dread`: a gritty two-step, Reese steps under a moving reese), `dubstep` (from `pressure`: 140, the snare on three, the Wobble bass under a wobbling reese), `atmo dnb` (from `zion orbit`: a roller, the pad, the sub roller, stretched voices), `liquid` (from `melodic`: a roller, piano, chops, a quiet pad), and `ukg bounce` with a real two-step in place of its written drums.
- **Where to start him**: `dub plate` first (its builds are unheard too), then `jungle dub` against it: same bass, same skank, same conductor, the pages say 172 BPM. Then Break between 30%, 60% and 100%; Which break in steps of 20%; Chop at 100% (listen to the fourth and eighth bars); Double time off on `jungle dub` (the same break at half speed); then `ukg bounce`. Then `techstep` with Reese movement at 0 against 100% ("Now playing" says "reese opening" and so on), and `dubstep`. Then `atmo dnb` for the pad, and on any jungle preset Rewind at 100% with **Build & drop now** (about eight seconds to the drop).
- **What to ask him**: (1) **Does a break made of the machine's three drums read as a break at all?** The rest of the plan leans on that answer. (2) Is the kick right a fourth up and short, or thin? (3) Is the ride a ride? (4) Which cuts of the chop are music and which are mistakes? (5) Does the reese's wobble sit in time, and is 60 to 85% too much? (6) Are Reese steps and the Wobble basslines or exercises? (7) Is the pad a pad, or an organ left on (it swells bar by bar where the chords change every bar)? (8) Is the stretch the old sampler's buzz or just broken (try Outside, "Play one now" with Stretched at 100%)? (9) Is the rewind a rewind (the echo sinking, then the band landing), or only an echo going strange? (10) The plan's five questions (its section 9): which jungle first, 172 or 86 on the pages, should the station cross from dub into jungle.
- **Checked**: 109 Rust tests (`tests/jungle.rs` is new: sixteen; one more each in `tests/safety.rs` and `tests/drops.rs`); twenty new fixtures from the dev SC engine (`sc_perf_19` to `30`, `sc_dump_16` to `23`) and a dozen old ones posted unchanged with the dials at 0; each new sound on the two engines within 0.9 dB (the break's three drums and the ride, the layer, the moving reese, the pad), and the stretch and the rewind seen working on the dev SC engine; the limits with the break and the held bass notes at their most, the sub's loudest second no louder than with the written drums, and all eight presets inside the limits; no note cut short by the browser engine's pools; the browser page (`browser.mjs`) and the panel page against the dev engine and a dev panel, both in muted headless Chrome, with every new dial on them; `smoke.mjs` 11.9% of real time with the break at full against 9.8%. **Not checked**: `check-safety.py` on the dev engine (the master bus and the desk's signal path were not touched), a real phone, and the fast chat's cadence on a real spoken line (the dev engine had no lines; the script's count of lines is tested).
- **Left of the plan, on purpose** (its "later, and only if he asks"): footwork, a bus for the break (one drive and one compressor over the three drum strips: the only thing in the plan that touches the signal path), a hoover. Ask him about the bus once he has said whether the break holds together.
- **For the next agent**: fixtures are posted with `scripts/dev-post.py` (new; its top says how): `perf OUT preset unix bar bars key=value...` and `dump OUT preset unix key=value...`, from the dev engine's log. **A dev panel gives the dev engine today's lean on the keys**: after running one, dumps and passages come out in other keys until `lean_warm` and `lean_light` are set back to -1 (`dev-post.py send /sd/p lean_warm -1.0`) or the dev engine is restarted.

**The builds, played the dub way: one new dial in both engines, and eighteen dub presets that use it** (2026-12-28; Eli: "see if they could be adapted to the older dub preset style ... make those presets a little more interesting"). `spec.md`, "The builds on the dub presets" (in the seventh batch), has the table, what each borrowed voice does there and every figure. Not heard. **The live SC engine needs a restart and the panel page a reload** (the engine was off the whole session; nothing was played on the speakers).
- **What was found**: the builds already led out of dub drops (a bass drop, a bass room, drums only, of four bars or more), but no dub preset had a build dial up; and three things a house build does are wrong for dub: the breath chokes the echo, the drop has a crash where a dub drop has the spring, and the roll climbs in pitch.
- **Dub hand on the builds** (`x_dub_build`, the conductor's group on the Dials tab, under Pre-drop breath; 0 is everything as it was): the breath keeps its echo and the last beat before it is thrown in, the crash goes and the spring is struck, the roll stays on its pitch and may end in triplets, and from 50% the sub's own returns get a build too. It needs one of the other build dials up to do anything.
- **Eighteen presets** (not `e1`, `plain`, `bare`; not the club ones): each has a breath, a heavier first bass note and the dub hand, most a filter build, and two or three of: piano on the stab, congas, shaker, vocal chops, a little squelch, kick rumble, kick punch, pump, a noise riser, a quiet snare build, and the vocoder's colours. `pressure` also has Crisp bass returns on.
- **Where to start him**: `dub plate`, Start, and wait for "Now playing" to say "pre-drop breath" (or press Build & drop now, which is a four-bar build of the same kind). Then Dub hand at 0 against 100% on the same preset: at 0 the breath is silence and the drop has a crash, at 100% the breath is the echo of the last beat and the drop is the bass and the spring. Then `nyabinghi` (congas, shaker, piano), `ghost room` (chops, a creature), `space echo` (two-beat breaths), `pressure` (the heaviest returns).
- **What to ask him**: (1) is the echo in the breath a dub move or just a breath that is not one (it is as loud as the band was: -30 dB against -31), and is every return too many (`dub plate`'s riddim at 14:00 has five)? (2) Is the first bass note heavy enough at 30 to 50%, where the house presets have 45 to 80? (3) Piano on the stab: reggae piano or toy? (4) Are the creatures on `black ark`, `ghost room`, `broken pole` and `on-u live` charming or a nuisance (8 to 12%)? (5) Is the kick's rumble heard at all at 25 to 40% under a one-drop (it measures 0.1 dB)? (6) Does he want Breakdowns on any dub preset (left at 0: a breakdown clears the dub gestures from thirty bars around it)?
- **Checked**: 91 Rust tests, three of them new in `tests/drops.rs` and one in `tests/safety.rs`; three new passages from the dev SC engine through dub returns (`sc_perf_16` to `18`) and two fixtures posted again (`sc_dump_8`, `sc_perf_9`); the dev SC engine's sound over a return of `dub plate` against the browser engine's (the breath within 1.5 dB both ways, the bass's landing within 0.3); 150 s of each of the eighteen, new against old, inside the limits. **Not checked**: `check-safety.py` on the dev engine (the master bus and the desk's signal path were not touched), a real phone.
- **For the next agent**: `/sd/dev/goto` goes to a bar of the riddim at the real time of day and undoes `/sd/dev/clock`; to capture a bar of a fixture's riddim, set the clock, read the bar from `/sd/band` (the dev panel's port, 57152) as it changes, and set the clock again by the difference. And wait seven seconds after a preset load before reading it: the day is dealt again.

**Builds and drops: six dials and a button, in both engines, and the four house presets use them** (2026-12-28; Eli: "we'll be building out house music drops support, as specified in the new file BUILDS_AND_DROPS_SPEC.md - go to town"). `spec.md`, "Builds and drops: the seventh batch", has the table, how it is put together and every figure; the spec document has a note at its top of where the build departs from it. Not heard. **The live SC engine needs a restart and the panel page a reload** (the engine was off, `state/off`, the whole session; nothing was played on the speakers).
- **Breakdowns, Filter build, Pre-drop breath** (`x_breakdown`, `x_build_filter`, `x_drop_gap`) and **Build & drop now** are in the conductor's group on the Dials tab; **Snare build** and **Drop impact** (`x_snare_build`, `x_drop_impact`) under Drums & groove; **Pitched riser** (`x_pitch_riser`) under Visitors. **Build & drop** is also on the Dub pads beside Strike. All six rest at 0, where every script, note and sample is as it was.
- **What a breakdown is**: the kick and the three bass strips out for 4 to 16 bars, chords and chops left, the band back on a sixteen-bar line into sixteen bars with nobody sitting out. The other five dials shape the way out of it: the roll, the filters and the room opening, the climbing tone, the silence, the crash and the heavier kick. Each of the five also works alone on a dub preset: there it leads out of the dub drops that took the bass or the drums away.
- **Presets**: `tech house`, `piano house`, `deep house`, `club 128` (the table is in `spec.md`), each with the sigh's fader up 4 to 6 dB for the riser and the crash. The four optional ones in the spec (`techno`, `acid warehouse`, `dark rumble`, `ukg bounce`) were left alone: **ask him**.
- **After he first listened (the web version, the same day)**: "too many drops" on `tech house` and the like, so Breakdowns on the four house presets came down to 40 to 50% (one or two a riddim; they were 55 to 80%). Six more presets got the dials by his word: `techno` and `dark rumble` at 70% (a couple a riddim), `acid warehouse` and `ukg bounce` at 20% (about one; one riddim in six has none and one in six two: the dial has no setting for exactly one), `forest psy` at 50% and `darkpsy` at 45%. And **the first bass note after a drop** is now pushed by Drop impact ("extra attack extra deep and loud"): up to half as loud again, deeper, an octave down from 50% where the sub allows. Fixtures posted again from the dev engine (`sc_dump_14`, `sc_perf_0`, `1`, `5`, `7`, `8`, `13` to `15`); 85 tests pass, the limits among them. **Ask him** whether one-or-two is right now, and whether the first bass note is enough.
- **The outside voices and the breakdowns** (his next ask, the same day; `spec.md` has it): no recording or spoken line in the last two bars before a breakdown's drop; with "Headlines wait for a drop" on (it is, on all ten presets) the nearest spoken line within 24 bars is moved to the breakdown's first bar; and the voice alone in the breath stops at the drop. `sc_dump_13` to `15` posted again; 86 tests. Not heard, and the cut at the drop was not measured in a render (no clips in the tests): **ask him** whether the voice in the breath ends cleanly.
- **His first mark of a drop** (`tech house`, seed 1422092481, bar 53, "thin"; he put `marks.jsonl` and the clip in `~/Downloads`, which is how to get one from the web version): the house roll has no note on the downbeat, so the drop's first bass note was short and a sixteenth late. **Drop impact now gives the drop a bass note on its downbeat** where the phrase has none (two and a half steps, the heavy one), in both engines; `sc_perf_14` posted again, 87 tests, one of them on that riddim. **Ask him** whether the drop lands now, and whether a mark's line plus the preset is how he wants to report these.
- **Where to start him**: `tech house`, Start, press **Build & drop now** (about eight seconds to the drop). Then each of the six dials between 0 and 100% with another press. Then `deep house` against `tech house` against `piano house`, left to play: "Now playing" says breakdown, build, pre-drop breath and drop peak.
- **What to ask him**: (1) **Are there too many breakdowns?** At 80% `tech house`'s riddim at 14:00 (176 bars) has four breakdowns, one of 8 bars and three of 16, each followed by its sixteen-bar peak and then straight by the next, so 56 bars of it are without the kick: the dial's figures are the spec's, and its top may want to be half that. (2) Is the roll's climb in pitch and its thirty-second ending music or cheese, and is `deep house`'s roll at 15% quiet enough (it is the same roll 5.5 dB down, not a sparser one)? (3) Is the pitched riser at the right level against the noise? (4) Is the breath punchy or too abrupt, and is the one sound in it (a clap, a chop, a chord) a good idea? (5) Does the drop land on the sub without booming? (6) **The risers into every sixteenth bar are gone** from these four presets (risers now lead only into drops that have a build): does he miss them? (7) The clap is 3 dB louder in SuperCollider than it was (below).
- **Checked**: 85 Rust tests (`cargo test --release`), `tests/drops.rs` new among them. The two engines post the same scripts for the three house presets and play the same notes through a breakdown, a build, a breath and a drop (`sc_dump_13` to `15`, `sc_perf_13` to `15`, from the dev SC engine), and at 0 the dev engine posts six of the older fixtures unchanged. Levels of the new sounds on the two engines, strip by strip, within 0.7 dB. The limits with everything at its most, in both engines (peak -1.00 dBFS, the sub's loudest second -9.9 dB against a ceiling of -9). "Build & drop now" on the dev SC engine over OSC and in the browser page in muted headless Chrome; the panel page against the dev engine and a dev panel shows the dials and the button. `smoke.mjs`: 9.9% of real time. **Not checked**: `check-safety.py` on the dev engine (the master bus and the desk's signal path were not touched), a real phone.
- **Found on the way** (`BUGS.md` 48 to 50): a strip the conductor had pulled down (`ride`) stayed down when the conductor was switched off, in both engines; the clap was 3 dB quieter in SuperCollider than in the browser (`Balance2` in the middle), so **every preset with a clap now has it 3 dB louder on the SC engine**; and the browser engine had six snare voices and was cutting notes short in five of eight presets rendered (it has ten now, which is the one thing that changes its sound with the new dials at 0).
- **How the levels were compared and the fixtures posted**: as below ("How the levels were compared", "How to post fixtures again"); the scripts were scratch. A dump or a passage is posted with the preset loaded, the clock set, four seconds' wait, then `/sd/dev/dump` or `/sd/dev/perf bar bars`.

**The vocoder's own colours: six dials on the Outside tab, in both engines, and five presets that use them** (2026-12-28; Eli: "what kind of voice effects can we add to give the vocoder voice a little more variety", then "do the first two batches"). `spec.md`, "Outside sound: headlines", has the table and the figures. Not heard. **The live SC engine needs a restart, the panel page a reload, and the panel itself a restart** (`systemctl --user restart spacedub-panel`: until then no line has a second speaker, and Other speakers does nothing).
- **Mouth size, Smear or clip, Monotone or whisper, Held vowels, Ensemble, Other speakers** (`x_news_formant`, `_smear`, `_carrier`, `_freeze`, `_ensemble`, `_voices`). All rest at 0, where a line is as it was (the browser engine takes its old path, sample for sample). All but the ensemble are a share of the lines, so at 50% half the lines have it.
- **Other speakers** is the panel's work: Kokoro says each of the eight lines twice, the second time by one of eight other voices in turn (16 syntheses an hour, not 8), and the engine holds both. Seen on the dev panel: 8 lines, each with its second speaker. In the browser eSpeak says the line again at another pitch and speed (its voice variants are asked for; nobody has checked that the build has them).
- **Presets**: `mc session` (all six), `dark dancehall`, `ghost room`, `on-u live`, `ukg bounce`. **Where to start him**: Outside tab, "Play one now" with one dial at 100% and the rest at 0, several presses each; then `ghost room` against `mc session`.
- **What to ask him**: is the whisper too quiet or too hissy, is the held last chord a nice thing to throw or a drone that outstays, are the slow bands (4 dB louder than plain by the meter) too loud, is the second speaker different enough, and should any of these be folded into Vocoder variety once he likes them.
- **Checked**: `tests/vocoder.rs` (levels of each colour against plain, the held chord, the ensemble's width, the dials' shares, nothing at 0), the dev SC engine with a synthetic line through each dial and with real two-speaker lines through all of them (no errors, lines end when they should), the page in muted headless Chrome (`browser.mjs`).

**Totally random: a button beside A / B on the Listen tab, in both pages** (2026-12-28; Eli: "a super random selection from every single dial ... brand new genre"). `spec.md` section 10 has the rules. **Same restart and reload as above.**
- One press deals every saved dial into a preset called `random` and loads it; again deals again, without asking (it asks only when another preset has unsaved changes). A / B flips between the deal and the preset before it. Save under a name to keep one. `config/presets/random.yaml` is not in the repo.
- **It is not uniform, on purpose**: the trims, the glue and the outside levels stay, faders move a few dB, and each experiment is shut 45 times in 100 so that deals differ from each other. **Ask him** whether deals are wild enough, and whether too many are a mess: both are one number each in `deal_dial` / `dealDial`.
- **Checked**: `tests/random.rs` (a deal is a clean preset, the kept dials are kept, eight deals under the limiter and none silent), the dev SC engine and dev panel over the websocket, the button in headless Chrome.
- **Found on the way**: deleting a preset logged "bad message" in the panel (a call with an argument missing); fixed.
- **`deep house`** is as Eli saved it from the panel (Melodic 0.335, tempo dial 122), committed by his word, and its parity passage (`sc_perf_10`) was posted again from the dev engine.

**The panel laid out again, in both pages** (2026-12-28; Eli: mobile friendly, a floating bar at the bottom with Now playing and Start/Stop, no Lab, lots of well organized dials, Dub/Desk/Cal out of the way). `spec.md` section 10 has it. **Reload the panel page to see it** (the page is served from the working tree; nothing in the engines changed for this).
- **A bar at the bottom of every tab**: Start/Stop, the riddim, the preset, tempo and bar. The arrow unfolds the full Now playing, Hold and Skip.
- **Four tabs**: Listen (presets once, with A/B, changes, save/delete and the station folded under them; output; Mark), Dials, Outside, More (Dub pads / Desk / Calibrate as three panes).
- **Dials**: nine folding groups by subject (Tone, Tempo & form, Bass, Chords & melody, Drums & groove, Visitors, Echo & space, The conductor, Balance), a search box, and each dial as a name with a line under it. The Lab and its batches are gone; no dial was added or removed, and "(was 67%)" and "none of it heard yet" went with them.
- **Checked**: the browser page through `web/test/browser.mjs` (all ok; `--shots FOLDER` now also takes the Dials tab and the opened bar), and the panel page in muted headless Chrome against the dev engine and a dev panel. **Not checked on a real phone**: thumb reach, the bar over the iPhone's home indicator, and whether the opened bar is too tall. **Ask him** whether the groups are the right ones and which should start open (only Tone does).
- The panel page still uses the browser's own `confirm()` boxes.

**Two dials turned over: "Less synth" is now Synth (`feel_synth`) and "Less melodic" is now Melodic (`feel_melodic`)** (2026-12-28; Eli: no dial named for less of a thing, and the presets must come out identically). **The live SC engine needs a restart, and the panel page a reload: until then the two dials are missing from the page.**
- Each is 1 less the old one, in both engines, both pages, all 32 presets and `config/desk.yaml`. Inside the engines the old senses stay (`organic`, `static`): the dial is turned over where it is read (`feelFlip` / `feel_flip`, to four places, so a preset's number comes back exactly).
- A file that still names `feel_organic` or `feel_static` is read as the new dial (SC: `turned` in `desk.scd`, which covers `state/desk-last.yaml`, presets and the station; browser: `parse_tuning`, which covers presets and the last dials kept in the phone).
- **Checked**: the browser engine renders the same samples as before, byte for byte, for all 32 presets at 14:00 and 02:00 (45 s each from bar 40, old build against new). All 68 Rust tests pass against the SC fixtures untouched. The dev SC engine posts the same lines as five dump fixtures (two with the station on) and six perf fixtures.
- Looked at and left: Sparser, Slower and Shorter songs name a thing there is more of as the dial goes up, so they stay. Say if he wants those turned too (Busier, Faster is taken, Longer songs).

**Fixed House, Shared pocket (`x_pocket`), and Bass subject (`x_subject`) bugs in both engines + upgraded House/Club presets (2026-12-28; Eli asked)** (`e1` untouched; **live desktop SC engine needs a restart**).
- **Bugs fixed in both engines**:
  - `engine/clock.scd`: added missing `feel[\houseBpm]` to `cacheKey` so toggling House tempo alone re-deals the day on SC.
  - `sdHouseBass` / `HouseBass` (`x_bass_layer`) + `riddim`: fixed per-note `< 72 Hz` octave collapse (now transposes uniformly by `r.root`, follows `from`/`slide`/`tail`, and `riddim` keeps `top >= 12` for styles 11–13 so octave jumps survive in every key). Also fixed `events.rs` `np::KIND` slot collision (`7 -> 15`).
  - `duck_db` now ducks the `mid` strip alongside `bass` and `growl` so `houseBass` pumps cleanly with the kick.
  - `x_subject`: guarded passing-note sub skip with `!bass_ret` so bass returns never drop the sub; fixed mutation loop `while n < 2` budget waste when a second note dim is skipped; added recurring 2-bar accent/length subject + proportional `dur` edits for locked styles 6–13.
  - `x_pocket`: gated `turn` with `!in_triplet`; wired `x_shaker` to `pk_hat` + bar-8 breath/missed hit, `x_congas` to bar-8 breath, and `x_house_chords`/`x_piano` to `pk_skank`.
- **House DSP, conductor & preset fixes**:
  - `x_house_chords`: diatonic scale-degree chord shifts when `x_piano > 0.4` (no chromatic clashes on piano house) and tonic-anchored (`chords[0]`) parallel planing on synth/deep stabs (no bar-2 double-transposition); `sdPiano` no longer attenuated by `feel_organic` and now works standalone when `x_house_chords == 0`; conductor `stab` throws now target actual house riff hits.
  - `x_riser`: climbs into conductor drop returns (4 bars for long drops, 2 for 2-bar drops) and crashes on the return downbeat, falling back to 16-bar phrase boundaries only when no drop is nearby; `sdSweep` tightened to `rq 0.38`. `x_congas` and `x_vox` sit out when the conductor drops drums/chords.
  - `sdVox`: pitched down into 200–400 Hz vocal register (below F1 for every vowel), softened formant Q (`rq 0.12–0.16`) + subtle F2 diphthong glide. `sdClap`: tighter 8 ms stereo-spread bursts + stereo tail. `sdHouseBass`: hollow percussive M1 organ (strong decaying 3rd harmonic) + wider stereo-spread Reese (`±1.1%`). WASM `Hat` pool bumped `6 -> 10`.
  - Presets updated: `tech house` decluttered for negative space (`x_seq` off, sparser stabs/perc/chops/risers); `piano house` muted clashing `organ.fader` and dead `x_horn`; `club 128` and `ukg bounce` brought onto House dials; `x_subject` enabled across all 10 locked-style presets too (28 presets total with `x_subject`, 26 with `x_pocket`; `e1`, `plain`, `bare`, `biokinetics` untouched).
- **Verified**: regenerated affected SC parity fixtures from the isolated dev engine (`e1`/`plain`/off-by-default fixtures untouched and still bit-for-bit identical), passed all 67 Rust tests (`cargo test --release`), rebuilt `web/dist`, and passed `smoke.mjs` + muted `browser.mjs`. Not heard.

**Enabled Shared pocket (`x_pocket`) and Bass subject (`x_subject`) across presets (2026-12-28; Eli asked)** (`e1`, `plain`, `bare`, `biokinetics` untouched; `darkpsy` and `forest psy` left at 0 for both).
- **`x_pocket` turned on in 26 presets**: 18 dub-pocket presets (`0.45–0.85`: `nyabinghi`, `dub plate`, `mc session`, `pressure`, `ukg bounce`, `melodic`, `call and answer`, `on-u live`, `black ark`, `odd time`, `phrygian`, `berlin chord`, `space echo`, `deep night`, `ghost room`, `broken pole`, `tunnel dread`, `zion orbit`) and 8 club-pocket presets (`0.65–0.85`: `tech house`, `club 128`, `techno`, `deep house`, `dark rumble`, `piano house`, `acid warehouse`, `dark dancehall`). Kept at 0 on `darkpsy` and `forest psy` (machine-tight psytrance + triplets, where `x_pocket`'s bar-8 rim pickup isn't gated by `!in_triplet`).
- **`x_subject` turned on in 18 presets**: all 18 non-drone, non-baseline presets with `feel_bass` 0–5 (`0.45–0.85`: `melodic`, `call and answer`, `mc session`, `ukg bounce`, `nyabinghi`, `dub plate`, `phrygian`, `odd time`, `pressure`, `berlin chord`, `tunnel dread`, `black ark`, `deep night`, `ghost room`, `on-u live`, `space echo`, `zion orbit`, `broken pole`). Left at 0 on all 10 locked-style presets (`feel_bass >= 6`), where `x_subject` is currently a no-op.
- **Verified**: regenerated 15 affected SuperCollider parity fixtures (`sc_dump_{2,3,5,6,7,8,9,10}`, `sc_perf_{0,2,5,9,10,11,12}`) from the isolated dev engine (`SPACEDUB_INSTANCE=dev`), passed all 65 Rust tests (`cargo test --release`), rebuilt `web/dist` (32 presets), and passed `node web/test/smoke.mjs`. Not heard.

**House: a new Lab section, three Bass buttons and three presets (`deep house`, `tech house`, `piano house`; 32 presets, `e1` untouched)** (2026-12-27, night; Eli: "go to town on house music ... especially tech house since we don't have any real samples"). `spec.md` section 6, "House: the sixth batch", has every control, what each sound is made of and what was measured. Not heard. **The live engine needs a restart (Listen tab off/on) for all of it**, and the panel page a reload.
- **Five synthesized stand-ins for samples**, each on another voice's strip: a clap (snare), a keyboard layer over the bass that is an organ, a pluck or a reese (mid), a 1990 house piano (stab), vocal chops (melodica) and noise risers with a crash (sigh). Plus a punch for the kick, a shuffle, a shaker, a conga and tom loop, two-bar chord riffs with whole chords moved up and down, a pump on the chords, House tempo (120 to 128), and bass styles House roll, Organ house, Deep sub.
- **Where to start him**: load `tech house`, then take one dial to 0 and back: Clap, Kick punch, Congas, Bass layer (and "Bass layer is" for organ / pluck / reese), Vocal chops, Riser. The riser only comes in bars 13 to 16 of every sixteen and "Now playing" says "riser"; the chops say "vocal chops"; the riff is named ("chords: piano riff"). The riser's level is the Sigh's fader and the chops' is the Melodica's: both are also in the House section.
- **What to ask him**, since every level is a measurement and a guess: is the clap a clap, is the piano a piano or a toy, which bass layer he likes, are the chops charming or silly, is the shuffle too much at 60%, do the chords pump too hard, and is 120 to 128 the right tempo range for each.
- **Measured**: the two engines play the same 3,900 notes over sixteen bars of each preset and deal the same day; each new voice is within 0.6 dB between them (the chops 2.5); the limits hold with every dial at its most. `tests/house.rs` prints the figures.
- **A bug found and fixed before anyone heard it**: the pluck layer's filter rang at the start of each note in the browser engine (15 dB over the other layers).
- **Not touched**: `club 128` and `ukg bounce` (neither uses the House section; `club 128` would take the clap, the shuffle and House tempo well if he likes them). `x_pocket` is 0 in the three presets: he has not judged it yet. The riff obeys the plan, so the chords sit out for eight bars now and then: if he hears that as a fault and not as arrangement, it is one line in `playStep` (as was done for `x_seq`).
- **How the levels were compared** (the dev engine running): the scripts were scratch, but the method is: solo a strip on both engines over the same bars (`/sd/dev/goto 11.99`, `spacedub-cli render --bar 11.99 --no-conductor` with the same `--unix`, `lean_on` 0, every other fader at -60), capture with `dev-capture.py`, and line the two up on the first sound.

**Two experiments from the review, both off: Shared pocket and Bass subject** (2026-12-27, evening). In the Lab, Contemporary dub, Micro-rhythm & Form. `spec.md` section 6, "Played together: the fifth batch", has what each does and what was measured. Not heard. The live engine needs a restart for them.
- **Shared pocket** (`x_pocket`): try it at 100% on `e1` and on `techno`, same passage with it at 0. The review's test: do the hat, skank and rim suggest the same beat, and is the bass as easy to lock onto. If the groove feels less solid, the review says to bring it back to the hats and rim alone (it would need a second dial).
- **Bass subject** (`x_subject`): it re-writes the riddim, so the music changes at once. Try 100% with Restless up. The test: can the figure be hummed after a few laps.
- **Tell him the numbers** (spec): 89 of 185 notes moved in eight bars of `e1`; a chapter's first and last notes still there in 98% of early blocks against 47%.

**The review of 2026-12-27 (`MUSICALITY_AND_PARITY_REVIEW.md`): its bugs fixed in both engines, songs 3 to 6 minutes, `club 128` put right** (2026-12-27, late afternoon). Nothing of it heard. **The live engine needs a restart (Listen tab off/on) for all of it.**
- **Songs are 3 to 6 minutes** (Eli: "why are these songs so long?"). New dial `feel_short`, "Shorter songs", under Slower on the Sound tab: 1 where it rests, 0 is the old 10 to 20 minutes. A preset that does not name it gets 1, so every preset is short. It re-deals the day (about 300 riddims, not 90).
- **Bass returns** (Eli, on `techno`: "spots after a bass silence where the bass doesn't come back in with a strong attack"). Three causes found. (1) The locked bass styles (6 to 10) were being given Four-bar phrases, five-beat cycles and Off the one: `techno` has Four-bar phrases at 7%, so now and then the fourth bar was empty with no drop, and the note after it was an ordinary one, sometimes with a slow attack. They now keep every onset. (2) The crisp return was "any note in the first beat after a cut ends"; it is now the first bass note that sounds after half a bar or more of the bass being out, whatever took it out (the conductor, a hand, the airlock, an empty bar). (3) On SuperCollider the cut was opened by a message with no time on it, a few ms after the note it was opening for, behind an 8 ms fade. Cuts on the bass, growl, mid and kick now open 20 ms before the step. **Ask him whether the returns land now.**
- **Preset swaps no longer smear** on SuperCollider: a swap deals a day, which holds the language up for half a second, and every step missed was then sent at once (his log: 52 late notes over two swaps, which is some of what "club 128 is all wrong" was). Steps whose moment has passed are left out. Measured on the dev engine: 183 late notes over six swaps before, none over 10 ms after. The browser engine leaves out notes that reach it over 60 ms late.
- **`club 128`** never had Four on the floor (it was written before the switch): it drew a one-drop half the time. Now `x_four_floor` 1 and the offbeat pump bass. **`ukg bounce` is the same age and has no two-step kick to switch to: not touched.**
- Also: throws aimed at notes that really play; a clock put back plays on; Stop brings the echo's feedback down (stopped in an airlock it rang for minutes); the kick's versions keep four kicks under Four on the floor; the tunnel no longer wakes with an old tail (SuperCollider); a recording's stutter cannot run past its end. `spec.md` sections 6 to 9 say what each is.
- **New test of the two engines: the notes as played.** `/sd/dev/perf bar bars` posts every note the SuperCollider sequencer would play over a passage, with its time and arguments, and `played_notes_match_supercollider` holds the browser engine to six such passages (2,000 notes, each with a bass return). The eleven dumps were posted again (every day is dealt differently with short songs). `tests/timing.rs` holds the late tick and the moved clock.
- **How to post fixtures again** (the dev engine running): load the preset, `/sd/dev/clock unix-minus-now`, then the station if any, then the dials, wait 4 s, `/sd/dev/day` and `/sd/dev/dump`. The clock goes before the station, or the station mixes for the wrong hour.
- **Not done from the review, and why**: the note-generation tag in the worklet (0.2 s of old notes after a swap; SuperCollider cannot do the same), the recordings' bank identifier, 23- and 25-hour days (the spec now says they are not built), and the `x_ghosts` timing hash's three-hit contour (changing it changes `e1` as he approved it).

**A fuller "Now playing", the hypnotic sequence freed from the stab's rests, and three presets from Eli's lists** (2026-12-27, afternoon).
- **Now playing** has more under it in both pages (`renderNow`): time in and to go, the bar of the eight, what the conductor is at and its three variables, which strips are cut or thrown, the echo's time and feedback, the sweep, a frozen cloud. One line is the engine's own, new: what the bar in play is doing (`/sd/now`, `{"t":"now"}`): who sits out, triplet bars, a ninth or eleventh, the acid sequence's length, a squelch burst, the bass returning, the airlock. The desktop needs the engine and the panel restarted for that line; the rest works without.
- **`x_seq` no longer stops when the plan rests the chord stab** (both engines). Eli had it at 100% and heard nothing: under the locked bass styles the plan varies the upper layers, and the sequence went with the stab for eight bars at a time. It still stops for the airlock and when the conductor cuts the stab strip.
- `acid warehouse`, `forest psy` and (earlier) `techno`, `darkpsy` written from the changes list he pasted, to the percent.

**The repeating beat came back after the conductor fix (2026-12-27, afternoon): second suspect removed, not confirmed.** Eli hit "the engine glitches stuck repeating" again on a preset swap. Nothing reproduces it off the phone: 88,000 riddims dealt under every preset without a crash, and 40 swaps in headless Chrome slowed sixfold played on. What the phone has that those do not: a preset tapped with unsaved changes raised the browser's own `confirm()` box, which stops the page, and the sound goes out through the media player ("keep playing with the screen locked", which he had switched on before the first time). The browser version now asks in the page instead (`ask()` in `web/app/index.html`), and switching the keep-playing button off and on makes a new way out for the sound without a reload. **Ask him:** was the "changes are not saved" box up when it happened, did the Listen tab show an error line, and does it still happen. If it does with no box, try the keep-playing switch off as the next test. The panel page still uses `confirm()`.
- `darkpsy` updated from his changes list (shifter -12.1 Hz, phaser feedback 74%, hands 16%, tails 24%, clicks 44%, rolls 79%, ninths 47%, squelch 46%, catch 63%); the list shows rounded values, so these are to the percent.

**Stuck dials after a preset swap fixed in both engines; changes list, default spoken lines, lock-screen playing on by default** (2026-12-27; Eli heard "a single beat repeating super fast" on the phone after swapping presets and had to reload).
- **The bug.** When another riddim takes over in the middle of things (a preset load re-deals the day), steps of the old riddim are already scheduled up to the lookahead. A conductor's move among them could land *after* the first moves of the new riddim. The conductor then believed the control was at rest (`applied`) while the desk had it mid-gesture: `bus_sweep` at 1.8 kHz, `cloud.freeze`, a runaway, a ride, sends. Nothing put it back until Stop or a reload. Same code shape in SuperCollider. Fix: `\jump` hook / `cond_jump()` on every fresh riddim cancels the scheduled moves (epoch), lands anything on its way back, and clears `applied` so the first step sets everything. `web/crates/spacedub-core/tests/swap.rs` swaps 116 preset pairs and compares the desk, 10 s on, with a machine started on the new preset (it fails without the fix).
- **Also found by that test:** loading a preset put the tempo dial (`tape_bpm`) on the tempo the preset was saved under, while the riddim played at another: the vocoder's pulse and the recordings' stutter go by that dial. Now it stays on the riddim's while the band plays (both engines).
- **SuperCollider only:** `sdRumble` paused itself with its delay tank full and replayed it when `x_rumble` next came up (Rust clears its tank). It now closes its input and pauses 1.5 s later, empty. Not heard.
- **New: "What has changed since it was saved"**, a folded list under the save buttons on the Sound tab (both pages): each dial a save would write differently, saved value → present value. The engine works it out (`/sd/preset/changes`, `preset_changes`); needs the panel and the live engine restarted to show on the desktop.
- **New: the browser version speaks without being set up.** It reads Eli's public daily file by default (his word; `DEFAULT_DATA` in `web/app/outside.js`) for the lean and for lines to speak, and the address field also takes a feed, any JSON, or `@name` for Bluesky posts. Typed lines and fetched lines are both used. `mc session` was silent on a fresh home-screen install only because it had no lines.
- **"Keep playing with the screen locked" is on by default** in the browser version: Eli confirmed it keeps the music going on his iPhone from the home screen.
- Checked: all Rust tests, the muted browser test, and the dev SC engine through all 29 presets and the new dials at their extremes with no errors. **Not heard:** any of it. The live SC engine needs a restart (Listen tab off/on) for the fixes, and the panel (`scripts/run-panel.sh` / its service) for the changes list.
- **Seen, not changed:** on SuperCollider a dial that re-deals the day blocks the language for up to a second or two, and the steps missed in that time then arrive together ("late" in scsynth's log); the sequencer only starts again from now when it is more than a second behind. The tunnel pauses the way the rumble did (its combs may hold a tail).

**Fixed SuperCollider sequencer crash on `x_triplets > 0` (`forest psy`, `darkpsy`) and missing `dancehall` clock cache key** (2026-12-27; Eli switched to `forest psy` on SC and hit a crash).
- In `engine/seq.scd`, `var inTriplet` evaluated `inLock.not` before `var inLock` was initialized (`nil.not` → `DoesNotUnderstandError`, which aborted the `SystemClock` `tick` loop until engine restart), and `var bassRet` ran before `hooks.do` refreshed the conductor script. Both are now computed in order after `inLock` / `hooks.do`.
- In `engine/clock.scd`, added `feel[\dancehall]` to the day-layout `cacheKey` so toggling `x_dancehall` alone re-deals the timetable.
- Verified on the private dev SC engine (`SPACEDUB_INSTANCE=dev`) across all 7 new/updated presets (`forest psy`, `darkpsy`, `dark rumble`, `dark dancehall`, `acid warehouse`, `techno`, `mc session`) with zero errors, plus all 48 Rust tests (`cargo test --release`). The live SC engine needs a restart (Listen tab off/on) to pick up the fix.

**Added driving dark techno, forest darkpsy & dancehall effects/styles, crisp bass returns, psytrance triplets, and three new presets (`dark rumble`, `forest psy`, `dark dancehall`) + upgraded `acid warehouse` (29 presets total, `e1` untouched)** (2026-12-27; Eli asked to research and add missing techno/darkpsy effects & styles, crisp on-the-beat bass drop returns, psytrance triplets inside 4/4, dancehall with faster MC, and on-the-beat `acid warehouse`).
- **Seven new Lab dials/switches + three new Bass styles (`feel_bass` 8–10)** in both SuperCollider and Rust/WASM plus both UIs (all off at 0 so all 11 SC parity fixtures stay untouched):
  - `x_rumble` (Kick rumble): cavernous sidechained 52–250 Hz diffused delay rumble in place on the kick strip (pauses at 0, ducks 92% on every kick hit, respects `kick.mute`/`kick.hpf`).
  - `x_drive_hat` (Driving hats): offbeat open hi-hat (`2, 6, 10, 14`) + rolling 16th-note top-loop.
  - `x_seq` (Hypnotic seq): 7/9/11/13-step polymetric dark resonant acid/modular sequence on `stab` with unsynced 23- & 13-bar filter drift.
  - `x_squelch` (FM / formant squelch): audio-rate FM pitch chirps, vowel formant morphs, and gated stereo-duelling darkpsy creature squelches on `perc` (also morphs `x_seq`).
  - `x_triplets` (Psytrance triplets): 4-bar K-T-T 8th-note triplet sections (`1/3` and `2/3` of each beat inside 4/4) with matched triplet hi-hats.
  - `x_dancehall` (Dancehall dembow): 4/4 kick + 3-3-2 dembow snare (`3, 6, 11, 14`), bouncy hats, tight pocket, and rapid-fire dancehall MC toasting (`1.32×–1.72×`, tighter MC bar gaps).
  - `x_tight_drops` (Crisp bass returns, auto-engaged in `x_four_floor` & `x_dancehall`): quantizes `subout` drops to 4/8-bar phrase boundaries and skips 2-bar `clearsub` growl mute; plus all styles now use fast `8 ms` strip unmute lag and crisp `4 ms` full-velocity bass returns after any bass drop.
  - Bass styles `8` (**Offbeat pump**, K-B-K-B `2, 6, 10, 14`), `9` (**Dark gallop**, K-.-B-B `2, 3, 6, 7, 10, 11, 14, 15`), and `10` (**Dancehall**, dembow 3-3-2 syncopated bounce); `Changing` still cycles styles 1–5 only.
- **Three new presets**: `dark rumble` (hypnotic Berlin dark techno), `forest psy` (deep dark forest psytrance with gallop + triplets + FM/formant squelches), and `dark dancehall` (dark bashment dub with dembow + rapid-fire MC toasting); **`acid warehouse` upgraded** to locked 4/4 + on-the-beat bass (`feel_bass: 6`) + kick rumble + driving hats + polymetric acid seq; Eli's panel-saved **`techno`** tuning committed (`feel_restless: 0.735`, higher phaser/drift/drone/sigh/siren/varispeed); `x_tight_drops: 1.0` added to all dance presets (`darkpsy`, `club 128`, `ukg bounce`, plus triplets in `darkpsy`; `techno` auto-enables crisp returns via `x_four_floor: 1.0`). No sub-driving dial raised above `e1`.

**Added MC mode (`x_mc`), vocoder/recording variety (`x_news_vary`, `x_mic_vary`), more recordings (`x_mic_more`), new `mc session` preset + 18 presets updated (26 presets total, `e1` untouched)** (2026-12-27; Eli asked for an MC mode dial, more varied voices/recordings, and mixing them into more presets).
- **Four new dials on the Outside tab** (both SuperCollider and Rust/WASM, all off at 0 so existing scripts/playback are untouched):
  - `x_mc` (MC mode): frequent rhythmic vocoded headlines (down to every 4 bars), call-and-response doubles, and `news.throw_echo` tail throws.
  - `x_news_vary` (Vocoder variety): phrase slicing, cadence (`0.75×–1.32×` + occasional reverse), carrier octave shifts (baritone/choir) & breathiness, pulse subdivisions, stereo pan.
  - `x_mic_more` (More of your voice): weaves recorded voice slices down to every 4 bars with echo/spring throws.
  - `x_mic_vary` (Voice variety): wide pitch palette (`0.5×` to `2.0×`), short chops, tempo-synced 2–4 hit rhythmic stutters, megaphone/radio or dark low-pass tone, stereo pan.
- **New `config/presets/mc session.yaml`** (heavy MC & dubbed voices showcase) and **18 existing presets updated** with fitting MC/recording frequency, variety, and lifted `news`/`mic` faders/sends (`on-u live`, `black ark`, `ukg bounce`, `acid warehouse`, `tunnel dread`, `darkpsy`, `zion orbit`, `dub plate`, `ghost room`, `call and answer`, `space echo`, `club 128`, `techno`, `broken pole`; plus playback variety/levels on `pressure`, `odd time`, `deep night`, `phrygian` without altering parity-fixture scripts). `e1`, `plain`, `bare`, `berlin chord`, `biokinetics`, `nyabinghi`, `melodic` stay clean/untouched. No sub-driving dial raised above `e1`.

**Added `darkpsy` preset + rolling 16ths (`feel_bass: 7`) and tempo boost (`x_fast`) in both engines (25 presets, `e1` untouched)** (2026-12-27; Eli asked).
- **`feel_bass: 7` ("Rolling 16ths")** on the Sound tab (both SuperCollider and Rust/WASM): psytrance K-B-B-B rolling sixteenth-note bass (`1, 2, 3, 5, 6, 7, 9, 10, 11, 13, 14, 15`) with snappy 4 ms attacks and locked 16th grid (`Changing` still cycles styles 1–5 only).
- **`x_fast` ("Faster")** fader in Lab → Contemporary dub → Micro-rhythm & Form (both engines, off at 0): boosts tempo up to +25% (145–180 BPM at Slower 0; `0.72` gives ~137–170 BPM for darkpsy/forest).
- **`config/presets/darkpsy.yaml`**: fast 4/4 darkpsy (`x_fast: 0.72`, `x_four_floor: 1.0`, `feel_bass: 7.0`, `feel_deep: 0.22` for a tight laser-click kick, `bass_presence: 0.58`, `x_phrygian: 1.0`, `x_b2_bass: 0.85`, `x_fold: 0.82`, `x_chord_fm: 0.95`, `x_micro: 0.92`, `echo.shift_hz: -16.0`, high metallic alien tunnel `x_tunnel: 0.68`/`0.85`, crystalline cloud + freezes, fast high-feedback phasers, laser sirens, horror drones, 32nd-note buildup rolls, aux catch, reggae organ muted). No sub-driving dial raised above `e1`.

**Added four-on-the-floor (`x_four_floor`) and on-the-beat bass (`feel_bass: 6`) in both engines, tuned `techno` (24 presets, `e1` untouched)** (2026-12-27; Eli asked for actual dark four-on-the-floor driving techno with the bass on the beat).
- **`feel_bass: 6` ("On the beat")** on the Sound tab (both SuperCollider and Rust/WASM): straight 4/4 driving bass on beats `0, 4, 8, 12` every bar; the planner never moves, merges, drops, or duets beats away from 1–4, evolving note length (`2.0–3.6` steps), timbre (`lean`), dynamics, and upper layers instead. `Changing` (`feel_bass: 0`) still cycles styles 1–5 only.
- **`x_four_floor`** switch in Lab → Contemporary dub → Micro-rhythm & Form (both engines, off by default): forces every riddim to `steppers` four-on-the-floor kick (`0, 4, 8, 12`), snare/clap on beats 2 & 4 (`4, 12`), and zero swing/lag.
- **`config/presets/techno.yaml`** (then `dub tech.yaml`) tuned for dark driving 4/4 club dub-techno: `x_four_floor: 1.0`, `feel_bass: 6.0`, `x_kick_ver: 0.0`, `feel_slow: 0.0` (116–144 BPM), `feel_sparse: 0.0`, `feel_static: 0.88`, `feel_deep: 0.6`, `bass_presence: 0.45`, `duck_db: 4.5`, `x_space_duck: 8.5`, reggae organ muted (`-60 dB`), skank pulled back (`-10 dB` feeding chamber), dark FM m9/11 stabs (`stab.fader: 1.0`), `-3.2 Hz` downward-shifted 2:3 stereo echo, key-tracked concrete tunnel, dark granular cloud (`x_cloud_pitch: 0.36`) + freezes, resonant strip phasers, 5/7 micro-clicks, turnaround rolls, aux catch, Phrygian `b2` slides, and dark bowed-glass drone. No sub-driving dial raised above `e1`.
- Note: the live desktop SC engine needs a restart by Eli (Listen tab off/on) to pick up `x_four_floor`, `feel_bass: 6`, and the earlier contemporary-batch fixes.

**Contemporary batch reviewed, four bugs fixed, presets rebuilt + three dance presets added (23 total, `e1` untouched)** (2026-12-27; Eli asked).
Code review of the builder's contemporary dub implementation found and
fixed four bugs in both SuperCollider and Rust/WASM:

- **`sdCloud` / `Cloud` missed `fbBus[2]` / `fx_in[2]`**: return-strip
  sends to chamber (`echo.send_chamber`, including airlocks) were never
  reaching the granular cloud.
- **Stale cloud buffer**: when `x_cloud` went to `0`, the 2 s buffer kept
  audio from an earlier riddim/key and replayed it when `x_cloud` came
  back up. Both engines now clear it on sleep/wake.
- **Sticky freeze across preset loads / Reset**: `onReset` / `cond_on_reset`
  did not clear `cloud.freeze` or `cloud_freeze_now`.
- **`x_causal` missed `roll to echo` on muted snare**: `roll to echo` was
  added after `x_causal` filtered throws, so muted snares could still be
  named and thrown in drops.

All non-`e1` presets were refined to use all four Lab batches cleanly
(the five contemporary presets `berlin chord`, `tunnel dread`, `broken
pole`, `biokinetics`, and `on-u live` were rebuilt from a clean base
instead of carrying `e1`'s leftover settings, and nine older presets
gained fitting 4th-batch touches). Three club/dance presets were added:
`club 128` (deep house / dub-techno), `acid warehouse` (fast wavefolded
acid techno), and `ukg bounce` (skippy 2-step garage). None raises
sub-driving dials above `e1`. All 39 Rust tests (including all 3 dance
presets in `safety.rs` and regenerated SC parity fixtures), SC↔Rust
line-for-line checks on all 8 contemporary/dance presets, `smoke.mjs`
(8.7% audio thread), and silent `browser.mjs` (23 presets bundled) pass.
Note: the live desktop SC engine still needs a restart by Eli to pick up
the new code and presets (Listen tab off/on).

**The contemporary batch is built, all of it, in both engines, and nobody
has heard it** (2026-12-27; Eli: "implement all three batches").
[`CONTEMPORARY_SOUNDS.md`](CONTEMPORARY_SOUNDS.md) was the plan; what was
built, what each control was measured to do, and where the build left the
plan is in `spec.md`, section 6, "Contemporary dub: the fourth batch".

- **Sixteen new dials and two buttons**, in a new section at the bottom of
  the Lab tab, **Contemporary dub**, in three groups that open: *Space &
  Echo* (echo shifter, the kick ducks the space, tunnel and its size,
  cloud and its pitch, freeze, "Freeze the cloud"), *Timbre & Grit* (metal
  chords, fold, console, drone and its level, "Drone now"), *Micro-rhythm
  & Form* (clicks and taps, rolls, ninths and elevenths, flat second,
  catch and hold).
- **All of them rest at nothing.** With every one at 0 the browser
  engine renders the same file, bit for bit, as before any of this (five
  renders compared), and both engines' dumps are the same lines. The
  eleven parity fixtures were not touched.
- **Five new presets**, each a few of these over `e1`: `berlin chord`,
  `tunnel dread`, `broken pole`, `biokinetics`, `on-u live`. Twenty in
  all. `e1` is untouched; the other fourteen gained the new dials at rest.
- **A sixth visitor, the drone**, so the desk has a strip more (26 with
  the five tape strips the browser always has; 25 on the desktop with
  the stems).
- **Checked without ears**: `cargo test --release` (18 measurements in
  `tests/contemporary.rs`, 15 safety tests with every new dial at its
  most and all five presets, the 11 parity dumps); the private
  SuperCollider engine dumped against the browser engine with every
  scripted dial up and for each new preset, line for line, and measured
  on the same passages (levels within a dB or two); `check-safety.py` on
  the private engine; `smoke.mjs` and `browser.mjs`.
- **Eli was listening to the live engine while this was built** (he
  switched it on at 07:38 and went through the older presets). That
  engine was started on the first batch's code, so it has the *Space &
  Echo* group and not the rest, nor the new presets' other dials: **it
  needs a restart to get all of it**, and that is his to do (the Listen
  tab's off and on).

What to tell him to try first, since a dial that changes nothing audible
is what made him doubt dials before: `e1` sends the chamber little, so on
`e1` the cloud is faint; load `broken pole` or `biokinetics` for it. The
drone has a "now" button. The flat second only does anything on a riddim
"Now playing" calls phrygian. Catch and hold, the freeze and the rolls'
throws need the conductor and show in "Now playing" as "aux catch",
"cloud freeze" and "roll to echo".

**The presets now showcase all Lab and Desk dials (15 total, `e1` untouched)** (2026-12-27,
morning; Eli asked). Both SuperCollider and the browser version share
`config/presets/`. Previously all nine non-`e1` presets only varied the
first batch of dials and copied `e1`'s small values for the second and
third batches and identical FX. Now `e1` is untouched; the nine other
presets (`bare`, `call and answer`, `deep night`, `ghost room`, `melodic`,
`odd time`, `phrygian`, `plain`, `pressure`) are tuned to make full use of
the visitors, two-head echo, resonant strip phasers, voicings, ghost
notes, octave drops, pitch tails, versions, kick-by-version, tape brake,
reversed slices, pulsing headlines, and desk FX (`plain` is back to a
clean baseline for A/B); and five new presets are added: `black ark`,
`dub plate`, `nyabinghi`, `space echo`, and `zion orbit`. None raises
`bass_shelf_db`, `bus_makeup`, `bass.fader`, `glue_makeup`, or `band_trim`
above `e1`. All 15 were rendered (45 s each via `spacedub-cli`) and
checked for loudness, stereo spread, peak <= -1 dBFS, and clean <25 Hz
floor. Parity fixtures were regenerated from the private SuperCollider
dev engine (plus a deterministic `to` tie-breaker in `dump` on both
engines for coincident gestures): all 11 parity dumps, all 5 new presets,
all 14 safety tests, `smoke.mjs`, and `browser.mjs` (15 presets bundled)
pass. None has been heard yet.

**There is a browser version, and nobody has heard it** (2026-12-26,
evening). `web/` is the whole machine as a web page: the same clock, the
same riddims, the same conductor, the same desk and safety bus, compiled
to WebAssembly. It needs no server and plays on the device it is opened
on, with no delay. The SuperCollider engine and the panel are as they
were. What it is and how it differs: `spec.md` section 17. How to build,
serve and test it: `web/README.md`. The plan it came from: `WASM_PLAN.md`.

**It is on the web at https://spacedub.elialbert.com** (Eli asked,
2026-12-26), public, and a push to `main` deploys it: `web/README.md`,
"On the web". **So a push now publishes**: check a change to `web/` or
`config/` before pushing it.

To hear it on this computer: `web/build-web.sh --serve`, then
`http://127.0.0.1:8480/` (**it plays through the speakers: that is Eli's
to open, never an agent's**). For the phone: `web/serve-https.sh`, which
puts `web/dist` on the Tailscale name at port 8449. Neither has been run
for him.

What was measured, since it could not be heard:

- **The notes are the same.** Eleven dumps of the SuperCollider engine
  (every riddim of a day, every plan block and bass phrase, every
  gesture: about 4,800 lines) match the port's line for line.
  `cd web && cargo test --release`.
- **The levels are the same.** Against captures of the private
  SuperCollider engine: each voice alone within 1 dB at clean settings;
  the band within 0.8 dB in each of five bands; the conducted mix within
  1.5 dB; the visitors with their effects within 0.1 dB.
- **The limits hold.** `check-safety.py`'s cases, offline, at 44.1, 48
  and 96 kHz: 14 tests. The limiter there lets no peak through at all
  (it holds the signal 10 ms, not 5).
- **The page works in Chrome** (`node web/test/browser.mjs`, sound
  switched off): Start, presets, the station, a hold, a Mark with its
  clip, a recording, a tape, a spoken line, and a reload with the network
  down. The engine takes 8% of the audio thread on this desktop.

**A bug in the conductor is fixed, on both engines** (BUGS 47; Eli asked,
2026-12-26). With "Gestures cause each other" on, as `e1` has it, long
scripts lost whatever was added last: at his settings 7 of the day's 91
riddims had no wash-out or no airlock, and with the visitors at 50% a
fifth of their reveals never happened. **So anything he concluded about
how often the visitors come in was on a broken count.** The live engine
was restarted on the fix at about 17:00 (the show was stopped; it came
back silent).

**The third batch, from the late afternoon** (2026-12-26, late afternoon): the
four things the second batch left. Each is behind a control in a new
section at the bottom of the Lab tab, **Newest ideas**, all off, and off
is the music as it was (four riddims dumped before and after, matched
line for line). None of it has been heard. What each is and what was
measured is in `spec.md`: section 6, "Newest ideas: the third batch", and
section 9, "The station".

**The live engine and panel run it** since 15:20 (Eli: "you restart it
whenever"; nobody had touched the panel since 14:26). The engine came
back silent, as it always does. Idle, `scsynth` takes about 30% of a core
where it took 25: the phaser's loop filter is on every strip.

- **The horn** (`x_horn`, voice 12): answers the melodica's hook an
  octave under it. It needs the Melodica fader up. "Hook and answer now"
  plays both for four bars.
- **Phaser feedback** (`x_phase_fb`): for the strip phaser of the second
  batch, which has to be up on something. Peaks of +7.8 dB at full
  against +3.0 with none.
- **The kick by version** (`x_kick_ver`): the kick is played another way
  in a riddim's second and last thirds. Nothing changes in the first
  third, so tell him to look for "Version 2 of 3".
- **The station**: a switch and two preset pickers. Every dial sits
  between the day preset and the night one by the clock, and moves only
  when a riddim starts. Turning it on or off makes the music jump to
  another riddim where the two presets differ in Slower. It starts with
  `e1` by day and `deep night` by night picked, and off.

**The second batch, from the early afternoon**, is in the Lab's "New
ideas" and came from `REVIEW.md` (`spec.md`, section 6, "New ideas: the
second batch"): four visitors (melodica, hand drums, sigh, siren) with
"now" buttons, a second head on the echo, a phaser on whole strips, a
tape brake, chord voicings, the drummer's ghost notes, octave drops and
tails on the bass, stronger versions, an A/B button for presets, his
voice backwards, headlines that pulse. All off, none heard. Its bug fixes
changed which riddims are Phrygian, and "Now playing" says "phrygian".

Not fixed from the review: the duck is a step behind a mute, and
`echo.width` at 50% has a slight comb.

Milestones 1 to 4 and the bonus list are built (`spec.md`). Of milestone
5, voices 9 to 13, the reveal, versions, recuts and the time of day all
exist; what is left of it is Eli leaving it on all day, by choice.

**The first batch, from the morning**, is in the Lab's Experiments
section and in Eli's `e1` preset. What was measured for each on the
private engine, on the riddim at 14:00 on 2026-12-26 (a steppers in D,
483 bars as the dials then stood) unless said:

- **Off the one** at 100%: all 61 blocks of the plan changed; the first
  phrase's downbeat note moved from step 0 to step 2.
- **Four-bar phrases** at 100%: every block a four-bar phrase, fourth bar
  empty. **Odd cycles** at 100%: 29 blocks in threes, 32 in five beats.
- **Phrygian** at 100% changed nothing on that riddim but its name: it has
  one chord. The flat second is only in a second chord on the fifth or
  seventh degree. Eli's Less melodic is low, so most of his riddims have
  two chords.
- **Bass personalities**: the one ahead has 45% of the bass on average at
  0, 57% at the default, 71% at 85%, 82% at 100%.
- **Throws of the bass's character**: 21 of 78 throws at the default, none
  at 0, 49 at 50%. **Thinned kick** at 100%: 96 kick throws and 6 of the
  second bass. **Strip sweeps** at 100%: 45. **Receding** at 100%: 34.
  **Gestures cause each other**: 15 ghost throws, 3 sweeps added, 5 throws
  onto cut voices dropped. **Headlines wait for a drop**: 8 moved.
- **Effects change colour** at 100%, over 75 seconds at three places:
  `echo.hi` went from a hand's 3000 to 3800 and above (twenty values),
  `spring.decay` from 2.5 to 1.7 to 2.5. All six came back to the hand's
  values when the dial went to 0.
- **The kick ducks the bass** at 6 dB: a steady tone through the bass
  strip dipped 5.5 dB at each kick. The first shape was 20 ms long and
  could not have been heard.
- **Low shelf** at 6 dB: 35 to 100 Hz up 3.0 dB. **Makeup** at 6 dB: the
  mix up 4.7 dB (the glue and the limiter take the rest).
- **The glue ignores the bass**: 0.2 dB more bass on that stretch. The
  glue was hardly working there. It may do more on a louder riddim.
- **Phaser** at 100%: 0.8 dB less above 6 kHz. **One bass note at a
  time**: peak 0.6 dB lower, the level the same.

Sparser and Restless were checked as the handoff asked, at three settings
on two riddims. Both work over their whole range: Sparser from 10% to 100%
took the bass from 5.9 to 4.2 notes a phrase; Restless at 0, 50% and 100%
changed the bass phrase at 16, 39 and 39 of 60 block joins (11, 25, 34 of
40 on the other riddim) and made 12, 24 and 30 different phrases.

What Eli has said, newest first:

- "Honestly this is all so good. Save as new default." (2026-12-26,
  about 14:10.) He then asked for the first tab to be split up, named
  presets with some made up for him to try, and a spinner while the
  phone's stream catches up. All built: `spec.md`, section 10. His
  settings are the preset `e1` and `config/desk.yaml`. The nine other
  presets in `config/presets/` are an agent's guesses made from e1 and
  have not been heard; none raises the low shelf or the makeup above his.
- He reported having to press Stop twice on the phone, and the music not
  coming back after a recording. The first was the stream's delay: he
  pressed again before hearing the first press, which started it (the
  panel log shows stop, start, stop). The second is iOS keeping the sound
  after the microphone. Both fixes are **untried on the phone**: ask him.

- "I'm pretty happy with the settings as they are", after an hour with
  the experiments (2026-12-26, about 14:00): nearly all of them on, most
  low. They are saved as the tuning in `config/desk.yaml`, which the
  engine reads at start and Reset goes back to. The built-in defaults in
  the code are still "the music as it was".

- "We'll build all the others with on/off or faders so I can properly
  experiment." Done: see above.
- The dials "sound largely the same". He was right about Less melodic
  (fixed below its default).
- Hiss, then crackle: both were the room tone, both heard as faults. The
  hiss is at -70 dB and the crackle is off.
- "Definitely plenty loud now", after the speaker volume was taken out.
  The computer's main volume is the engine's volume.
- He could hardly hear the bass: it was a bare sine at 37 to 70 Hz. The
  Bass presence dial gives it harmonics. He has it at 11%.
- Earlier: "crunchier, sparser, a lot slower, deeper, less synth, less
  melodic" (the Character dials), liked all five bass styles, wants slow
  constant variety and no silence between riddims.

## Next

Eli listens to the second and third batches, one thing at a time. The
"now" buttons are the quickest way in. Then, by what he says:
raise a default, change a range, or take a thing out. Rules that stand:

- **Every new behaviour has a switch or a fader on the panel, and at its
  default the music is exactly what it was before.** How to add one is at
  the top of [`NEXT_STEPS.md`](NEXT_STEPS.md).
- **Tell him what each control did to the notes or the sound**, in
  numbers or a printed plan. A dial that changes nothing on the riddim
  playing is what made him doubt all of them.
- **Do not restart the engine while the show plays** unless he says so.
  The panel log's last `"show"` command says whether it is playing. A
  fault he reports can often be fixed at once without a restart:
  `/sd/p name value` to port 57141 sets a control on the live engine.

Not done, and not behind a control: the thump when a high-pass crosses
21 Hz (BUGS 9; the new sweeps are on voices with nothing down there, and
the kick's is timed around the hit), and the spring's chirp path
(BUGS 15).

## Waiting on Eli

0. **The browser version, by ear, against the speakers**: the bass's
   weight, the spring's drip, an echo runaway, the visitors, the hold
   pads. Then on the phone: does it start, does it glitch, do holds work,
   **does it keep playing with the screen locked** (try the switch under
   Listen, Sound, More), and does the sound come back after a recording.
   If the phone cannot keep playing when locked, the MP3 stream stays.
1. What each new idea sounds like. Start with the visitors (press "now"
   with the band playing, and "Hook and answer now" for the horn), the
   second echo head on headphones, and Versions. The visitors' levels
   are a measurement and a guess: each has a fader. Then the station,
   left on for an evening: does the drift suit him, and are `e1` and
   `deep night` the right pair?
2. **Before the low shelf or the makeup goes up: both put more into the
   sub.** The limiter and the sub ceiling hold (checked with both at their
   most), but he should come up slowly.
3. Do the hold buttons work on the phone now, and does the panel load
   over HTTPS? The panel checks who is asking (`same_origin` in
   `panel/server.py`): if the phone's page cannot connect, look there
   first.
4. Is the sub amp's 150 Hz low-pass switched in? It would take the top
   off the bass's harmonics. (`spec.md` section 15.)

Choices made for him that he may want otherwise:

- **The first batch's controls start at the amounts they were built
  with**, not at off, so that nothing changed when the controls arrived.
- **Recordings last 24 hours**, twelve at most.
- **Headlines are titles of today's articles and podcast episodes**, in a
  British male Kokoro voice (`news_voice` in `config/local.yaml`).
- **`ANSWERS.md` is committed**, and this repo is public.

## What is running

**The engine may be off on purpose.** The Listen tab has an on/off button
(2026-12-26, Eli's asking) that stops the engine and stream services to
free the memory. While `state/off` exists `systemctl --user start` skips
those two without an error: use the button, or delete the file first. Do
not turn it back on for him; use the dev engine.

Three systemd user services: `spacedub-engine`, `spacedub-stream`,
`spacedub-panel`. The speakers are linked. The engine starts silent: band
stopped, tape stopped, room tone off.

- Panel: `https://<machine name>:8448/` (`tailscale serve`, set up once
  with `scripts/serve-https.sh`, survives reboots) and
  `http://<tailscale address>:8460/` (`tailscale ip -4`). Tabs at `/#listen`, `/#dials`, `/#outside`, and under More `/#dub`,
  `/#desk`, `/#cal` (`/#sound` and `/#lab` open Dials). The HTTPS name needs Tailscale's DNS on the phone;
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
SPACEDUB_INSTANCE=dev uv run python ../scripts/check-safety.py   # 29 checks, about 4 min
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
  day's riddims to the log), `/sd/dev/gen n`, `/sd/dev/in strip freq db`,
  `/sd/dev/plan`, `/sd/dev/persona`.
- **`/sd/dev/dump` posts every note and gesture of the riddim at the
  clock's moment.** Set the clock to a fixed time, dump before and after a
  change, and compare the `DUMP` lines: that is the test that a control at
  its default changes nothing.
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

- **The tunnel and the cloud are synths that pause themselves at 0**
  (`sdTunnel`, `sdCloud` in `desk.scd`) and are started again by their
  dials. That is why they cost nothing at rest. If one is ever silent
  with its dial up, look at whether it is running (`s.queryAllNodes`).
- **`cloud.freeze` is the conductor's and `cloud_freeze_now` the hand's**;
  the cloud is frozen while either is 1. Stop lets go of the hand's.
- **`Ringz` fed `Impulse.ar(0)` came out twice as loud in scsynth as the
  same sum in the browser engine** (2026-12-27; not run to ground). The
  clicks avoid it. The snare's rim and the hand drums feed `Ringz` noise
  and were matched by measurement.
- **Two numbers from the sequencer's `hash` with salts a fixed step apart
  move together** (the generator is linear). For choices that go
  together, take one number and make the others out of it
  (`(h * 61.7) % 1`), as the rolls do.
- **The levels of the whole mix hardly show an effect** (the mix is nine
  tenths bass). `spacedub-cli diff A.wav B.wav` is the render with a dial
  up less the render without.

- **There are two engines now, kept the same by hand.** A change to
  `engine/*.scd` that should reach the browser is made again in
  `web/crates/spacedub-core/src/` (same file names), and a new control
  goes in `params.rs` in the order SuperCollider adds it. The parity test
  fails when the notes part ways: post new dumps with the dev engine if
  that was the point.
- **The browser version's speech is eSpeak, fetched by the build** into
  `web/app/vendor/` (ignored). Its dials, presets, marks and recordings
  live in the browser, not in the repo.
- **sclang's `List.reject` answers an Array**, and `add` on a full Array
  without keeping the answer adds nothing. That was BUGS 47.
- **A SuperCollider `Saw` falls and peaks at a half; oscillators start in
  phase.** Both matter where waves at one pitch are mixed.
- **The desk has 25 strips** since the visitors and the drone: `melodica`,
  `perc`, `sigh`, `siren`, `horn`, `drone` after `organ`. They are in the conductor's `voices`, so
  a wash and the airlock cut them with the band.
- **A visitor's notes come from the sequencer, asked for by the
  conductor's script** (`ctx[\revealsAt]`): with the conductor off only
  the "now" buttons bring one in, and with the band stopped nothing does.
- **A control on its way back from the conductor is in `restoring`**
  (`conductor.scd`) until it lands. `lend` takes the value from there.
- **The station sets dials without a hand** (`stSetAll` in `desk.scd`):
  nothing it sets is remembered in `state/desk-last.yaml`, which is how
  off finds its way back. `state/station.txt` holds the switch and the
  two names. If a dial is somewhere odd, look at whether the station is
  on before anything else.
- **`/sd/dev/goto` to an earlier bar while the band plays is silent**
  until the clock catches up: stop, go, play.
- **sclang's output to a file comes in blocks.** A short line (an error,
  say) may not be in the log until more is posted: `/sd/dev/dump` pushes
  it out.
- **A dump posts "DUMP kick in third" lines only with `x_kick_ver` up**,
  so older dumps still compare.
- **`recede` gestures have `depth`, the tape brake has `bend`**: the dump
  prints `bend` and not `depth`, so old dumps still compare.

- **The engine remembers the speakers switch** (`state/speakers.txt`)
  since 2026-12-26. Before, a restart brought the speakers back on after
  "Phone only", and the next Start would have played into the house.

- **`check-safety.py` measures the two "desk driven hard, 60 Hz" checks
  under 160 Hz** since 2026-12-26. Driven that hard the output is mostly
  echo and harmonics above the sub band, and with the makeup at 6 dB the
  full-band figure went over the sub ceiling while the band under 160 Hz
  was 12 dB under it. The limits themselves were not touched.
- **A SynthDef argument `t_x` and another named `x` clash** ("already
  declared"): the strip's duck depth is `duckAmt` for that reason.
- **The conductor borrows hand controls** (`base` in `conductor.scd`) for
  the effects' colour, strip sweeps and the thinned kick, and gives them
  back. If one is ever left moved, look at `giveBack`.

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
