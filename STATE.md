# STATE.md

State of play. Overwrite this file whenever the state changes, and keep it
short. History is in `git log`; what each thing does is in `spec.md`; what
Eli has heard and what to ask him is in
[`docs/LISTENING.md`](docs/LISTENING.md).

## The devex sprint, first day (2026-12-30, afternoon)

Eli's asks: tests inside a budget (one minute of safety, five of
tests, the rest kept as an extended suite for bug hunts, run in
parallel), and "the new living instruments sound better than the old
ones. wherever it makes sense, just remove the old ones".

- **Tests**: `scripts/test.sh safety` is 40 s, `scripts/test.sh` 1:50
  (208 tests, safety in it), `scripts/test.sh extended` the 22 long
  sweeps (about seven minutes), `scripts/test.sh NAME` one test. It was
  17 minutes after a 50 s build; a rebuild is 16 s. How: one test binary
  (`tests/suite/`), a `quick` cargo profile, `#[ignore = "extended"]`.
  `AGENTS.md` has the rule. **The extended tier has not been run since
  the old voices were removed**: some of its bounds may want moving.
- **The safety tier plays every saved preset** (it named 26), so a
  preset he saves from the panel is checked.
- **Parity reads its own copy of the presets**
  (`tests/fixtures/presets`): a preset saved from the panel no longer
  fails it. Whoever posts fixtures again copies `config/presets` there.
  He saved `steppers` from the panel that day; its fixture is still of
  the preset before.
- **The old voices are removed** from both engines, with the dials
  `x_organic_vox`, `x_organic_keys`, `x_organic_drums` (pages, presets).
  `spec.md`, "Next-generation sounds", opens with what went and what
  stayed (the machine's snare and hat, the clicks and taps, the
  melodica, the crunch). Checked: `scripts/test.sh`; all four
  `scripts/voices` batches from both engines; the dev engine loaded it
  and played six presets; `web/test/browser.mjs`. Twelve tests' bounds
  moved; three of those are questions for his ear in
  `docs/LISTENING.md`.
- **The phone's first screen is one height** (216 px, his ask). Not seen
  on his phone.
- **`scripts/check-safety.py`** (the SuperCollider engine's safety bus,
  on the dev engine) is as it was: about three minutes of waiting. Not
  in any tier; run it when `engine/main.scd`'s safety bus changes.

## Handoff: the rest of the devex list (2026-12-30, 14:10)

Eli's word: "prepare to handoff to new context and we'll tackle
everything else from your list". `main` is clean and pushed. The live
engine was restarted at 13:52 with the code in `main` (he was
listening; it came back stopped). No dev engine is running. Budgets
and the test tiers: `AGENTS.md`. **The extended tier has not been run since the old voices were removed** (a run was begun and stopped at his word): some of its bounds may want moving.

The list, in the order I would take it:

1. **One table of dials** (he asked what "seven places" was, and this
   is the answer he was given). A new dial is the same fact in
   `events.rs` (a control slot), `params.rs` (the dial; `KIND_RIDDIM`),
   `controller.rs` (`ST_SNAP`), `engine/desk.scd` (the dial again;
   `kindRiddim`, `stSnap`), and a `ctl()` line in each of
   `panel/static/index.html` and `web/app/index.html`, which are two
   copies of one page. Nothing checks they agree. The sketch: one file
   (name, range, resting value, section, help text, snap and riddim
   flags) that Rust reads or is generated from, a generated `.scd` or a
   YAML that `desk.scd` reads, and one page for both. The two pages
   are the easy half; begin with a test that the lists agree, which
   needs no redesign. Removing three dials that afternoon was the same
   seven places in reverse.
2. **Posting fixtures** (half an hour for 150, all waiting):
   `scripts/dev-post.py` sleeps seven seconds because the engine does
   not say when the day is dealt, and saved stale files under load.
   Wanted: a reply from the engine, a kept post-all script that parses
   `Case` and `Passage` from `tests/suite/parity.rs` (the named lists
   `EVERYTHING`, `STORY`, `STORY_INTRO`; `feel_gap=1 x_between=0`),
   checks what it saved, and copies `config/presets` to
   `tests/fixtures/presets`; and the station given `feel_gap` without
   an edit to `engine/clock.scd`. "Posting fixtures and comparing
   levels", below, is how it is done by hand. `steppers`' fixture is
   of the preset before he saved it.
3. **`spacedub-cli perf`**: a passage's notes without writing a test,
   and "where does this voice play?" (`dump` and `render` exist).
4. **The dev engine by one command**: start (it prints `ENGINE READY`;
   wait for that, not 25 seconds), stop (`pkill -f "main.scd dev";
   pkill -f "H spacedub_dev"`). And `scripts/check-safety.py`: three
   minutes, most of it `time.sleep`; it is in no tier.
5. **Tests that pin presets' numbers**: the safety tier and parity no
   longer do. The rest still read `config/presets`, and a preset he
   saves can fail one; the pins that are the point of a test are not
   told from the incidental ones.
6. **This file**: everything from "Now" down is older than this week.
   Keep "What is running", "How to work without ears", "Posting
   fixtures", "Settled", "Known gotchas"; the rest is in `git log` and
   `spec.md`.
7. **Small ones**: `web/test/browser.mjs`'s key check fails about two
   runs in five (`docs/BUGS.md`; it passed that afternoon);
   `spacedub-cli bands FILE | head` panics on the shut pipe;
   `.claude/worktrees/wander-board` is a leftover worktree (his to
   delete, or ask); `scripts/dev-voices.py` wants a release build of
   the CLI, which is the slow profile.

**Open with Eli** (`docs/LISTENING.md`): the three balance changes from
removing the old voices; whether the melodica goes too; the presets as
changed that morning; the phone's first screen at 216 px.

## Next-generation sounds (2026-12-30, morning; the old voices went that afternoon)

- **How it is made**: a newer instrument is a SynthDef and a voice of
  its own (`engine/band.scd`, "the next-generation voices";
  `web/.../dsp/organic.rs`), chosen as a note starts from the desk's
  dials. The band's own voices are not edited. At 0 the browser engine
  renders byte for byte what the commit before it did.
- **Batch 1 is built**: Warm grit (`x_warm_crunch`, Tone), Lead
  instrument (`x_lead_voice`, Visitors: a reed, a flute, a mallet, a
  kora) and Lead phrasing (`x_lead_feel`, Visitors; the sequencer's).
  In both engines and on both pages.
- **Batch 2 is built**: Living visitors (`x_organic_vox`, Visitors): a
  newer horn, sigh, vocal chop, siren and drone, the dial a fader
  between the old and the new. In both engines and on both pages.
- **Batches 3 and 4 are built**: Living keys (`x_organic_keys`, Chords
  & melody: the piano, the stab, the skank, the organ, the pad, the
  supersaw) and Living drums (`x_organic_drums`, Drums & groove: the
  snare, the hat, the clap, the hand drums, the crash; not the kick).
- **`PRESET_EVOLUTION.md` is applied**, and with it, at his word after
  he had heard them, the six new dials are on in 57 presets. `spec.md`,
  "The presets, more of themselves", has what was done, the one row
  left out and the five tests whose rule moved. 150 fixtures were
  posted again and the two engines agree on all of them.
- **`docs/LISTENING.md` is new and short** (his ask); the old one is
  `docs/LISTENING_ARCHIVE.md`.
- **To compare a voice between the engines**:
  `cd panel && uv run --frozen python ../scripts/dev-voices.py
  ../scripts/voices/batch1.txt OUTDIR` (`batch1` to `batch4`; offline, no engine, no sound;
  OUTDIR outside the repo: `/tmp` has a quota, 27 notes are 100 MB).
- **Fixtures**: `sc_perf_94` and `95` are new (the phrasing). Nothing
  older moved.
- **The live SuperCollider engine was restarted at 12:50** with all of
  this (the builder, on his standing word), and came back with the band
  stopped. `panel/server.py` did not change: the page needs a reload.
- **Renders for him**: `renders/next-gen-sounds/`, a minute each of
  `dub plate`, `piano house`, `hip hop`, `pressure` and `berlin chord`
  as the presets were that morning and as they are.
- **The same morning, on the board** (his asks): the first screen's
  name is one line (fitted to the screen's width), the station has a
  panel and a key of its own, and Calibrate is a line at the bottom of
  Listen.

## The board glossed, and Start and Stop are the power (2026-12-30)

His asks that morning: a gloss over the whole board ("more intuitive and
work better"), standard keys with `?` to list them, and the engine to go
on with Start and off with Stop.

- **The board** (`panel/static/board.js`, rewritten in place): a closer
  look at a module or a strip, find, keys, the wheel, dim for what is
  off, right arcs, a first screen a fact to a line, bays, and more.
  `spec.md`, "The board", "The gloss of 2026-12-30";
  [`docs/BOARD_NEXT.md`](docs/BOARD_NEXT.md) what is left, with his
  question about one view for the phone and the desktop (answered yes,
  not begun: his to decide).
- **Start and Stop turn the engine on and off** on the live panel
  (`ask_show`, `show_with_power` in `panel/server.py`; the page's
  `renderOutside` and `renderPower`). `spec.md`, section 3, "Start and
  Stop are the power too".
- **Checked**: `web/test/browser.mjs` passes with new checks for the
  board; the panel's page against a stand-in panel (on, stopping, off,
  starting; Space with the engine off sends Start); `ask_show` against a
  stand-in engine. **Not run for real: the systemd path of Start and
  Stop.** An agent may not switch the engine on, so the first real Stop
  and Start are his. If Start does not bring it up, the Listen tab's
  button still does.
- **The board is the one view** (his word later that morning: "make it 1
  view only"): up from the load on every screen, a list on a phone that
  opens each module and strip full screen, and the page's Listen,
  Outside and Calibrate in sheets. `?panel` is the old page. `spec.md`,
  "The board", "The one view". Checked in headless Chrome at a phone's
  size; **not tried on his phone**, which is the first thing to ask him.
- Nothing that is heard was touched. No Rust and no `.scd` changed.
- Later the same day, two asks of his: the screens' type is one size
  (9 px) and no longer resized to fit, and resting on a mark of the
  legend lights what it marks. Seen in muted screenshots; at 1280x800
  the first screen's last line can be cut.

## Between tracks is built (2026-12-29, late evening)

One dial, **Between tracks** (`x_between`): each riddim leans a few of
the preset's dials when it starts, and the next leans a different few.
In both engines, on both pages and on the board. `spec.md`, section 9,
"Between tracks", has the rules, the list and what was measured;
[`docs/BETWEEN_TRACKS_PLAN.md`](docs/BETWEEN_TRACKS_PLAN.md) opens with
where the build left the plan; `docs/LISTENING.md` where to start him.
**It is at 50% in 57 presets** (his word that evening: "add 50% to all
besides those two", `plain` and `bare`; `e1` is at 0 too). Not heard.

- **Where it is**: `music/lean.rs` and `tests/between.rs`;
  `engine/desk.scd`, "between tracks" (`leanKeys`, `riddimDials`), and
  `leanFeel` in `engine/clock.scd`'s `layout`. The sequencer calls
  `riddimDials` where it called the station. `cond` carries `lean` (the
  dials) and `track` (the words).
- **The lean is on the desk only while the band plays.** A dump and a
  passage put it on for themselves and take it off (`/sd/dev/dump`,
  `/sd/dev/perf`; `dump` and `perf` in Rust), and a dump ends with "DUMP
  lean" lines.
- **Where the hand left a dial** is `leanMap` (`lean.map`): `tuning`
  reads it, and the clock's `feelNow` reads the seven through
  `deskCentre`. Anything new that saves or compares dials must too.
- **Checked**: `cargo test --release --no-fail-fast`; every older
  fixture as it was; `sc_dump_64` to `66` and `sc_perf_91` to `93` new
  from the dev engine and matched by the browser engine unchanged; the
  dev engine played it (six dials leant, a hand kept the one it took,
  Stop put them back); `web/test/browser.mjs` with a check for it.
- **Fixtures are posted with `x_between=0`** as well as `feel_gap=1`,
  unless the case names the dial: every older fixture is the preset from
  before it had the dial, and `tests/parity.rs` holds it at 0 the same
  way. So does the break's comparison in `tests/safety.rs`. Every other
  test plays the presets as saved, leaning.
- **The engine is on** (his switch, 19:04) and was restarted at 19:40 with
  all of this, the band stopped; the panel too. Where the sections below
  say it is off, that was earlier in the day: everything in `main` is
  loaded.
- **Also that evening**: a key beside each recording in the list that
  plays that one now (his ask), on both pages. `/sd/mic/play` takes a
  second number, the recording's place in the list.

## More of the effects move, the kinds of dial, the board's tempo, recordings kept (in `main` since the evening of 2026-12-29)

Made on the branch `worktree-wander-board` in a worktree, because another
agent had `main`'s working tree, and merged at Eli's word. All in both
engines and both pages; `spec.md` and `docs/LISTENING.md` have each.

- **More wanders under "Effects change colour", and swells**
  (`engine/conductor.scd` `wanderKeys`, `desired`, `makeScript`;
  `conductor.rs` `WANDER`, `GType::Swell`; `tests/wander.rs`).
- **The kinds of dial**: a list in each engine, sent to the page
  (`/sd/kinds`, with the spec, on `/sd/desk/hello`), marked and ordered
  on the page and the board.
- **The board**: the tempo and the pin's keys, and a light for a
  recording or a headline that is sounding.
- **Recordings are kept** until deleted, with a list and a key for each
  (`panel/outside.py`, `DELETE /api/recordings/{name}`,
  `web/app/recorder.js`).

What the branch owed, done at the merge:

- **Run on the dev engine**: `space echo` with the colour at 100% and two
  phasers up. In a hundred seconds the hat's phaser took 24 values
  between 0.3 and 0.5, `/sd/cond` named a swell in 21 of 204 messages
  ("chords phaser swell"), and `/sd/kinds` came with 45 dials of the
  riddim's and 6 of the timetable's. No error in the log.
- **Every dump fixture posted again** (63 of the 64 had swell lines) and
  the filter that left the swells out of `tests/parity.rs` taken out:
  SuperCollider's swells are the browser engine's, line for line.
- The panel was restarted for `/sd/kinds`, the list of recordings and
  the new route.
- `web/test/browser.mjs`'s check that the board lights a recording's
  key while it sounds failed once in three runs after the merge and
  passed twice: it watches for 2.4 s and the recording sits low.

## The board (in `main` since 2026-12-29)

(2026-12-29.) A view of the whole machine for a desktop screen, at
`/board` and behind a BOARD button in the header, in both pages: every
strip, dial and switch as a fader, a knob or a lamp, three meters and two
screens with the text of the bar at the bottom. It follows the engine and
every control answers a hand. `spec.md`, "The board", says what it does;
[`docs/BOARD_NEXT.md`](docs/BOARD_NEXT.md) what comes next, most of which
needs both engines to report more.

- It is `panel/static/board.js` and one script tag in each `index.html`.
- **It changed both engines, to report more and for nothing else.** A
  level for each strip after the six numbers of `meter` (`engine/desk.scd`
  `sdStrip` and the strips' creation, `engine/main.scd` the `/sd/meter`
  reply; `web/.../dsp/engine.rs`, `spacedub-wasm`, `worklet.js`), and the
  names of the controls in the hand as `cond.hands`
  (`engine/conductor.scd` `sendCond`, `panel/server.py` `on_cond`;
  `music/conductor.rs` `send_cond`). Nothing that is heard was touched.
- Checked: the browser version with its engine in headless Chrome with
  the sound off (`web/test/browser.mjs` passes, with a check for the
  board), `cargo test --release`, and the panel's page against a made-up
  socket.
- **The SuperCollider changes have not been run.** The dev engine was in
  use by the other agent, and a second private engine would take the same
  ports. The three files compile in sclang (`compileFile`), no more.
  **Whoever merges this: load it on the dev engine before the live one
  is restarted**, start the band, and see that `/sd/meter` arrives with
  32 numbers and that the levels move. `/board` and `/board.js` are new
  routes in `panel/server.py`, so the panel needs a restart too.
- **Say one now** is a button in the board's Headlines module
  (2026-12-29, his ask): it presses the page's own. Checked on the
  browser version; every dial of batches 1 to 5 was found on the board
  there (the page's parameters against the board's controls, one by one).
- **Eli has looked at it** and asked for the button above.

## Now

**The drum bus, the melodica mellowed, and two fixes** (2026-12-29, late
afternoon; his asks, all four). `spec.md`, "The drum bus, and the
melodica mellowed", has what each does and what was measured;
`docs/LISTENING.md` where to start him; `docs/BUGS.md` 64 and 65 the
fixes. None of it has been heard.

- **The drum bus** (`x_drum_squash`, `x_drum_drive`, `x_drum_snap`, in
  Drums & groove on both pages and on the board): the kick's, the
  snare's, the hat's and the hand drums' strips through one drive and one
  compressor, in both engines. 35 presets have it; the roots dub presets
  and `e1` do not. The sub gets less from the drums
  with it up, not more.
- **The melodica mellowed** (`x_melodica_mellow`, in Visitors): at 70% on
  every preset but `e1`. It is the desk's dial and the
  voice reads it as a note starts, so no note and no fixture moves.
- **The band stopped for a second or two after Off the one or Odd cycles
  was moved** (64, SuperCollider only): the day is dealt behind the band
  now. **The board's strip meters stood at nought** (65, SuperCollider
  only): fixed.
- **Only `e1` is never touched now.** He took `dubstep`, `biokinetics`,
  `plain` and `bare` off that list the same evening ("no reason to keep
  that sacrosanct ... make em good"); `scripts/set-preset.py` and
  `make-preset.py` refuse only `e1`. `dubstep` got the bus and all four
  the mellow melodica. `plain` stays the tests' baseline: nothing that
  is heard on it at rest was moved.
- **He saved `chill hip hop` and `ukg bounce` from the panel while this
  was built**, from an engine that did not know the new dials. Both
  files have them again. A panel save writes every dial and drops the
  file's header, and it moved five fixtures (`sc_dump_43`, `sc_perf_21`,
  `40`, `53` and `73`), posted again from the dev engine.
- **`jazz techno`** is a new preset another session made the same
  afternoon (his ask there), from `minimal`. It has a file and a line in
  each page's list and nothing else yet: no ground test, no parity
  passage, no limits test, no line in `spec.md`.
- **Checked**: `cargo test --release --no-fail-fast`; the dev engine
  loaded all of it, passed `scripts/check-safety.py` with the drums
  crossing the bus, posted `sc_dump_0`, `sc_perf_2` and `sc_perf_19`
  byte for byte the repo's (with `feel_gap=1`, as every fixture is
  posted), and its drums alone agree with the browser engine's within
  1.1 dB at four settings of the bus. `web/test/browser.mjs`.
- **The engine is off** (`state/off`, his switch, some time after
  17:26) and loads all of this when he switches it on. It was not
  restarted for him. `panel/server.py` did not change: the pages are
  read from disk and need only a reload.
- **One limit loosened**: the key changes' test in `tests/safety.rs`
  allows 0.6 dB over the passage at rest where it allowed 0.5 (`deep
  house` from bar 40 is at 0.5 with Drum squash at 20%, and both
  passages have less under 160 Hz than they had).

**A review of the day's work, and its fixes** (2026-12-29, afternoon; his
ask). Six readers, one each for the sequencer, the conductor, the voices,
the desk, the pages and the presets. `docs/BUGS.md`, 54 to 63, has each
bug and what was left for his ear. Nothing found reaches the sub.

- **A Mark's clip was silent from 14:38**: the ring modulator had taken
  the name of the Mark's synth (54). His mark of 15:11 found it; its own
  clip is nothing, so the half second of silence he heard there could
  not be looked at. The script has nothing at those bars that takes the
  band out: the kitchen's stream is the likelier cause.
- **Fixed in both engines**: a dial of time moved under a riddim left
  drums cut (55); a borrowed control kept after a preset load (56); the
  first sixteenth of every riddim never played (57, not heard: every
  riddim now starts on its one); the 808's front under the boom bap
  (58); the slowing with the conductor off (59); a notch at 160 Hz at
  the bottom of three dials (60); `dancehall`'s hook (61, Melodica 45%,
  not heard); Totally random and a switch (62); the meters, the board
  and the tests (63).
- **Checked**: `cargo test --release --no-fail-fast` passes, with a new
  test for 55 that fails without the fix. The dev engine loaded all of
  it, posted `sc_dump_49` and `sc_perf_73` again (the only two that
  moved; `sc_perf_49`, `89`, `90` and `sc_dump_0` came out byte for byte
  the repo's), passed `scripts/check-safety.py` and kept a Mark's clip
  with sound in it. `web/test/browser.mjs` passes. The dev engine was
  stopped afterwards.
- **The engine is off** (`state/off`, his switch at 15:14) and loads
  every fix in `engine/` when he switches it on: Marks keep a clip
  again from then. The panel was restarted at 15:50 and has its own.

**The new-ground plan is built: all nine batches and the wrap-up.**
(2026-12-29.) [`docs/NEW_GROUND_PLAN.md`](docs/NEW_GROUND_PLAN.md) opens
with what each batch built and where it left the plan; `spec.md`, "New
ground", has what was measured and the table of retrofits;
[`docs/LISTENING.md`](docs/LISTENING.md) where to start him. None of the
last three batches has been heard.

- **Batch 6, the desk decides**: the brake decides the key
  (`x_brake_key`), the held chord leads the key (`x_hold_key`) and the
  bass back on the echo's rhythm (`x_echo_bass`), all in Story. On
  `black ark`, `space echo`, `zion orbit`, `psydub`, `dub plate` and
  `on-u live`.
- **Batch 7**: the ring modulator on the echo's return (`x_ring`,
  `x_ring_tune`, Space) and Beatless (`x_beatless`, Drums); `ambient
  dub` (from `ghost room`). 59 presets. The ring on `black ark`, `space
  echo` and `tunnel dread`, Beatless on `zion orbit`.
- **Batch 8, time**: half-time drops (`x_half_drop`, Story), slowing
  into the wash (`x_rit`) and the tempo lift (`x_lift`), both in Form.
  On `jungle dub`, `ragga jungle`, `techstep`, `liquid`, `piano house`
  and `dub plate`. With `x_rit` and `x_lift` at 0 the sequencer's clock
  is the old arithmetic exactly; with either up, the time of a step is
  `timeOf` (`seq.scd`) and nothing else may work it out by hand.
- **The click of his mark of 12:43 is fixed** (plan 4.9): the skank's
  chop goes with the kick on a step where one plays. It moved the chop
  on four-on-the-floor presets too (2 ms), which the plan had not
  counted.
- **Checked**: 205 Rust tests pass (`cargo test --release --no-fail-fast`,
  about twenty minutes; without the flag it stops at the first file
  that fails). The two engines agree on every dump and passage: ten new
  fixtures (`sc_dump_62`, `63`, `sc_perf_83` to `90`) and thirty-three
  older passages posted again from the dev engine, which the skank and
  the retrofits moved. Four older fixtures posted before anything was
  raised were byte for byte the repo's. `scripts/check-safety.py`
  passed its 29 checks on the dev engine with the ring modulator in.
  `web/test/browser.mjs` passes, with a check that the nine new dials
  are on the page and on the board. The dev engine was stopped
  afterwards.
- **The SC engine ran all of this from 14:59 to 15:14**, the board's
  meter changes too, and is off again (above).
- **`bass_panel` is in `main`** (his ask, 2026-12-29; a fast-forward):
  the board's Bass style keys. Its browser check pressed a key before
  the check of the preset's name, which then read "with changes since":
  the check now allows that.
- **A dump's moment**: `scripts/dev-post.py` posts a dump nine seconds
  after it sets the clock. A riddim that ends inside those seconds gives
  the next one's dump (`sc_dump_63` is two minutes before the others
  for that reason).

**The first step of [`MORE_BASS.md`](MORE_BASS.md) is in `main`**
(2026-12-29; built on the branch `more_bass`, merged the same day).

- **Built, in both engines, each at rest at 0**: Wobble phrasing
  (`x_wobble`) and Wobble answer (`x_wobble_fm`) on the reese layer,
  Square articulation (`x_square_art`), Grime in A and B (`x_grime_ab`),
  the Deep space bass (`feel_bass` 20), and three candidate presets
  (`dubstep wobble`, `grime hook`, `deep 140 space`). `spec.md`, "More
  bass", has what was measured; `docs/LISTENING.md` where to start him.
  All of it is in both pages and so on the board. Not heard.
- **The two engines agree by test.** After the merge the dev engine
  posted five older fixtures again, byte for byte the repo's (at rest,
  nothing), and nine new ones: `sc_dump_58` to `61` and `sc_perf_78` to
  `82` (the three candidates as saved, the FM voice in every block, and
  the grime hook under Switch-up with half its phrases articulated).
  The browser engine matched all nine with no change to either engine.
  `scripts/check-safety.py` passed its 29 checks on that engine. The
  dev engine was stopped afterwards.
- **The merge** was made with the branch's first commit as its base
  (that commit is `main`'s working tree of 12:42, which `main` then
  committed as batch 5 in its own commits): clean, no conflict. A plain
  `git merge` sees batch 5 added twice and conflicts in eighteen files.
- **Not built** of the proposal: the square's own duck recovery, the
  deep answer's echo throw, step 2 (the log drum and the 808 as owners
  of the low note) and step 3 (the preset families).

**The earlier batches of the plan**, for what each was:

- **Batch 5**: the 808 (`x_808`, a kick whose tail is the bass note, on
  the bass's strip), the square and the log drum on the bass layer
  (`x_bass_alt`), both in Bass, and three Bass buttons (Grime, Log drum,
  Slides: `feel_bass` 17 to 19), in both engines; `grime` (from
  `pressure`), `amapiano` (from `deep house`), `footwork` (from `jungle
  dub`) and `digital dub` (from `dub plate`); the square on `electro`;
  the retrofit on `halftime` (the 808, 30%) and `dark dancehall` (25%).
  55 presets. Not heard.
- **Hiss and crackle are back in small amounts** on eleven presets (his
  ask while batch 5 was built): the room tone's two sliders on the Desk
  tab, 10 dB or more under where he heard them as faults. `spec.md`,
  "Hiss and crackle, back in small amounts", has who and how much. Not
  heard.
- **The SC engine is off** (`state/off`; he stopped the show and switched
  it off at 12:44 on 2026-12-29). It loads batch 5 when he switches it
  on. Before that it was running code from before the batch, and he
  loaded `grime` on it once: what he heard there was `pressure` at 140
  with a wobble bass, not the preset. If the engine is ever found
  running older code than the dials in a preset, it has to be restarted
  before he saves, or the save loses them.
- **Batch 4**: Machine drums (`x_kit`), Machine percussion
  (`x_machine_perc`) and the gated room on the snare's strip (`x_gate`),
  all in Drums; a second set of breaks behind a switch (`x_break_set`);
  Steppers (`x_steppers`, Form), in both engines; `electro` (from
  `techno`), `dancehall` (from `dark dancehall`, under a new heading) and
  `steppers` (from `dub plate`); the retrofit on `on-u live` and `mc
  session` (room 20%), `dark dancehall` (kit 33%) and `club 128`
  (percussion 30%).
- **He heard one thing of it** (2026-12-29, 10:15 to 10:25): `chill hip
  hop` on the boom bap break's first form. "bass hits and drums aren't
  lining up. it needs more cohesion and more syncopation." The table's
  off hits were written 80 ms late against the bass. Now the boom bap is
  on the grid and its kick plays where the bass's notes begin. He has
  had the fix on the live engine since 10:58 and has said nothing of it
  yet.
- **Batch 3**: the supersaw (`x_super`, a voice on the stab's and the
  organ's strips) and the arpeggiator (`x_arp`, `x_arp_rate`,
  `x_arp_shape`, `x_arp_span`), all in Chords & melody, in both engines;
  `psydub` (from `zion orbit`, under Downtempo and ambient) and `melodic
  techno` (from `techno`); the retrofit on `atmo dnb` (Supersaw 25%) and
  `forest psy` (Arpeggio 20%). 48 presets. Not heard.
- **Batch 2**: the chorus, the ensemble and the flanger on the stab, the
  skank, the organ and the melodica (`x_chorus`, `x_chorus_kind`, Chords
  & melody), in both engines; on in `lovers rock` (chorus 45%) and `dub
  disco` (ensemble 35%); the retrofit on `berlin chord` and `deep house`
  (chorus 20%). Not heard.
- **`hip hop` and `chill hip hop`** (his ask while batch 2 was built:
  "chill beats to relax to"), both from `trip hop`, under Downtempo and
  ambient. Their drums are the boom bap break since batch 4. Not heard
  but for the one thing above.
- **His mark of 2026-12-29, "thin"** (the bass came back off the beat):
  the whole mix's sweep let go on the one and took its front off. It now
  lets go 80 ms before, in both engines (`apply` in `conductor.scd`).
  Not heard.
- **Batch 1**: key change at a drop (`x_key`, `x_key_move`, Story
  group) and major keys (`x_major`, Chords & melody), in both engines;
  `lovers rock` (from `melodic`) and `dub disco` (from `deep house`); and
  Key change at 20% on `piano house`, `club 128` and `liquid`. Not
  heard.
- **Batch 0**: three presets from dials that were there, `trip hop`
  (from `ghost room`), `deep 140` (from `pressure`) and `minimal` (from
  `tech house`). `steppers` waits for batch 4: it needs a dial that
  weights the skeleton's draw.
- **Before it, nine batches** in both engines (the newest: Story, jungle
  and drum and bass, builds and drops), each with a section in
  `spec.md`, section 6. Most of it has not been heard.
- **Three things he asked for on the evening of 2026-12-28**, all in both
  engines: the preset lists by genre with `e1` off them; **Gap between
  tracks** (`feel_gap`, Form group, rests at 40%); **Lighter clap**
  (`x_clap_ease`, Drums group, 70% on the five house presets). Neither
  dial has been heard.
- **"Kitchen only"** (2026-12-28, his ask; the SuperCollider panel only):
  a button in Output that has the kitchen laptop play the phone stream,
  with its own volume. The command is `kitchen_cmd` in
  `config/local.yaml`. He heard it on 2026-12-29: it works, and was too
  quiet with its slider at the top. The stream is the limiter's output,
  near full scale, but mostly sub-bass (three marks: -17 to -20 LUFS, -26
  to -29 above 120 Hz). The kitchen laptop's player now adds 10 dB ahead
  of its own limiters, and no longer starts at a volume the laptop had
  remembered (0.67, another 3.5 dB). Its files are in his vault, not
  here. The slider was left at 60, about the old top. Not heard.
- **The station has a length of turn** (2026-12-28, his ask): 20 minutes
  to a day, under the two presets on both pages. Not heard.
- **The Rust tests hold `feel_gap` at 1** (`Config::with` in every test's
  config): their fixtures were posted with the old gap. Post a fixture
  again with `feel_gap=1` among its settings, except the cases that name
  the dial themselves.
- **He has heard** `e1` (his own, the default), the jungle batch ("i think
  it's awesome"; Break squash at 60% was the answer to his one note), and
  the house builds once on the web version ("too many drops": Breakdowns
  came down). `dubstep` is his own save from the panel: leave the file.

## Next

**Between tracks, after his ear** (the plan's step 5): the amounts, which
leans come off the list, and whether 50% is right on every preset. Drum squash, Drum
drive and Kick rumble wait for his word before they lean.

**Eli listens.** The plan is built and most of it has not been heard:
`docs/LISTENING.md` has where to start him, newest first, and the first
question of the last batches is whether a key the tape brake took down
is right on the roots presets at all. Then, by what he says: raise a
default, change a range, or take a thing out. What is left unbuilt:
[`NEXT_GEN_SOUNDS.md`](NEXT_GEN_SOUNDS.md) (2026-12-30, Eli's ask:
sample-free creative upgrades for the melodica and the rest of the
non-bass voices, in four DSP batches plus offline A/B renders and a
preset retrofit); steps 2 and 3 of [`MORE_BASS.md`](MORE_BASS.md); what
[`docs/BOARD_NEXT.md`](docs/BOARD_NEXT.md) lists; and from the plan's
conversation, only if he asks, a runaway echo that forces the drop,
hands that miss, a gesture that opens the ring modulator for one throw,
and the genres of the plan's section 6. How a batch was laid out, for
whatever comes next:

- Tests go in `tests/groundN.rs`; a new preset goes in `MADE_FROM`
  there, in `GENRES` on both pages, in `parity.rs` (a dump and a
  passage) and in a limits test in `safety.rs`.
- Three commits a batch: the technique, the presets, the retrofit.
- The retrofit budget is in `spec.md`, "Who has what". Full (two
  techniques): `club 128`, `dark dancehall`, `piano house`, `liquid`,
  `black ark`, `space echo`, `zion orbit`, `dub plate`, `on-u live`.
- `scripts/make-preset.py PARENT NAME "what it is" key=value...` writes
  a preset from its parent's dials. `scripts/set-preset.py NAME "a line
  for the header" key=value...` changes dials in one that is there (a
  retrofit).
- **Say what a dial does at the amounts the presets use**, not only at
  100%. Batch 2's chorus was first in a straight line, and a retrofit's
  20% was a copy 16 dB under the dry sound: nothing. And the levels of
  the whole mix do not show an effect on the chords: measure the chord
  strips alone (every other fader at -60).
- **A dial that shares a part between two sounds goes by its root**
  too (batch 3's supersaw): two different sounds at a half each are 3 dB
  less than either. And measure a retrofit before writing it up: that
  is how both of these were found.
- **Nothing in a break table goes off the riddim's grid for feel**
  (batch 4's boom bap had its swing written into the slots; the bass is
  on the grid, and he heard the two apart at once). And **the working
  tree is what he hears**: he switched the engine on in the middle of
  batch 4 and loaded a preset changed ten minutes before.
- **A voice that stands in for another is measured where the other was
  heard** (batch 5's 808): by its level it was the bass's body with a
  tick, and the one landed 3 dB lighter than the kick and the note it
  replaced. `the_sweep_lets_go_before_the_one` found it, on the preset
  he had marked thin. Measure the first sixteenth under 110 Hz against
  what was there. And **a dial that is a share is counted on a preset
  whose notes are few** (`halftime`: most of its bass is downbeats).
- **`scripts/dev-compare.py` plays the riddim of the moment it is run**,
  so two runs are not the same bars: compare the engines within a run,
  not one run with another. A strip whose sound is a burst of noise into
  resonators (the snare's rim) differs by up to 4 dB in a band between
  any two takes.
- **A new voice is compared between the engines over the same bars**:
  its strip alone, the dial at 100%, the dev engine captured and
  `spacedub-cli render` (rebuild the CLI first), band by band.
  `scripts/dev-compare.py` does the whole of it in one go (its top says
  how).
- **A sound effect on a strip is compared between the engines with a
  tone**: `/sd/dev/in strip freq db` on the dev engine and `dev_in` in a
  test (`tones_for_comparing_the_engines` in `tests/ground2.rs` writes
  the Rust side's files), the loudest and the quietest twentieth of a
  second of each.
- **The planner thins the stab** on some riddims from a third of the way
  in (`off [ stab ]` in a dump's plan lines), and a riff on the stab
  goes with it: count a new preset's chords in bars 8 to 24, and look at
  the plan before believing a part is missing.
- To prove "at rest, nothing" on SuperCollider: restart the dev engine,
  post a few existing fixtures to a scratch folder with
  `scripts/dev-post.py` and `cmp` them with the repo's.
- The key change is the pattern for a choice the conductor makes at a
  drop (`keyWalk` beside `storyOf`). The sequencer's riddim inside
  `playStep` already has its root moved to the key now playing.
- **An older test that plays a retrofitted preset holds the new dial at
  rest** (`tests/story.rs` holds the echo's bass and the lift): say so
  in the test, and have the batch's own file play it up.
- **Run the preset-swap test after anything that touches the clock**
  (`tests/swap.rs`): it found the lift's one fault, a map of time that
  changed between two steps of a tick.

Meanwhile Eli listens, one thing at a time (`docs/LISTENING.md` says where to start
him for each batch). Then, by what he says: raise a default, change a
range, or take a thing out. Rules that stand:

- **Every new behaviour has a switch or a fader on the panel, and at its
  default the music is exactly what it was before.** How to add one is at
  the top of [`docs/NEXT_STEPS.md`](docs/NEXT_STEPS.md).
- **Tell him what each control did to the notes or the sound**, in
  numbers or a printed plan. A dial that changes nothing on the riddim
  playing is what made him doubt all of them.
- **`e1` is his.** No change to a default or a preset may move it without
  his word; `plain`, `bare` and `biokinetics` are left alone too.
- **`e1` is off the preset lists** (his word, 2026-12-28) but the file
  stays: it is what a fresh start loads and what the tests play. The
  pages call it "the starting tuning". The lists are by genre: a new
  preset goes in `GENRES` in both pages, or it shows under Yours.
- **Do not restart the engine while the show plays** unless he says so.
  The panel log's last `"show"` command says whether it is playing. A
  fault he reports can often be fixed at once without a restart:
  `/sd/p name value` to port 57141 sets a control on the live engine.
- **A push publishes the browser version** when it touches `web/`,
  `config/` or `panel/static/`: check such a change before pushing it.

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

## Posting fixtures and comparing levels

- **A change that moves the notes moves fixtures.** `cargo test --release
  --test parity` names every dump and passage that differs. Post those
  again from the dev engine with `scripts/dev-post.py` (its top says
  how): `dump OUT preset unix key=value...` and `perf OUT preset unix bar
  bars key=value...`, with the preset, time and dials of the `Case` or
  `Passage` in `tests/parity.rs`. Start the dev engine with its output in
  a file and name it in `SPACEDUB_DEV_LOG`. Sixty fixtures take a quarter
  of an hour. If the Rust engine then matches, the two engines agree.
- **To post every dump at once**: a loop over the `Case`s of
  `tests/parity.rs` doing what `dev-post.py dump` does, each with
  `feel_gap=1`; sixty take seventeen minutes. Take
  `cargo test --release --test parity dumps` first: its last line names
  the ones that differ.
- **The three station fixtures** (`sc_dump_5`, `6`, `7`) mix two preset
  files that do not name `feel_gap`, so the dial cannot give it to them:
  start the dev engine with `feel_gap`'s resting value at 1
  (`engine/clock.scd`, the `deskAdd` line; put it back before anything
  else reads the file), then post as below.
- **A fixture with the station on is posted by hand**: load the preset,
  `/sd/dev/clock unix-minus-now`, `/sd/station/set 1 day night` (a
  fourth argument is the turn in seconds, a day without it), wait
  seven seconds, then `/sd/dev/day` and `/sd/dev/dump`. The clock goes
  before the station, or the station mixes for the wrong hour.
- **Every fixture is posted with `feel_gap=1`** (the tests' `Config` has
  it; the dial rests at 0.4). Without it every riddim is two bars short
  and nothing matches. **And only with the band stopped**: while it
  plays, a new day is dealt behind it and is not there for two seconds.
- **A dev panel gives the dev engine today's lean on the keys**: after
  running one, dumps come out in other keys until `lean_warm` and
  `lean_light` are set back to -1 or the dev engine is restarted.
- **`/sd/dev/goto` goes to a bar at the real time of day and undoes
  `/sd/dev/clock`.** Wait seven seconds after a preset load before
  reading anything: the day is dealt again.
- **Levels between the engines**: solo a strip on both over the same bars
  (`/sd/dev/goto 11.99`; `spacedub-cli render --bar 11.99
  --no-conductor` with the same `--unix`, `lean_on` 0, every other fader
  at -60), capture with `dev-capture.py`, and line the two up on the
  first sound.
- **The older tests of the builds** (`tests/drops.rs`, two in
  `tests/safety.rs`) hold the Story dials at 0, because Story moves the
  drops they measure; `tests/story.rs` has them up.
- **A mark from the web version** comes as `marks.jsonl` and a clip that
  Eli saves from the page (he puts them in `~/Downloads`).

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
- **The sequencer's `hash` goes up by 0.67 from one block to the next**
  (the generator is linear), so `hash.(seed, bar div: 8, salt) < dial`
  repeats every three blocks: one block in three or two, whatever the
  dial says. Most of the older dials that draw by block do this. For a
  share that follows the dial, take it times 29.3 (`arpOn` in
  `seq.scd`); for several numbers, one generator's in a row.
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
  off finds its way back. `state/station.txt` holds the switch, the
  two names and the length of a turn in seconds. If a dial is somewhere odd, look at whether the station is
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
- **Saved for the drop picks one of the voices a preset has up**, and
  can hide the very voice a test or a listener is after until the main
  drop (the piano on `piano house`, the pad on `psydub`, the sequence on
  `techno`). Set `x_saved` to 0 to count a voice's notes.
- **A preset Eli saves from an engine that does not know a new dial
  loses that dial.** After adding one, the live engine has to be
  restarted before he saves (`dubstep` lost Break squash that way once).
- **The same-origin check wants one of this machine's own names**
  (`known_name` in `panel/server.py`, since the review of 2026-12-28). If
  the phone's page cannot connect, look there first.
- **`scripts/check-safety.py` and `render.py` refuse the real engine**:
  set `SPACEDUB_INSTANCE=dev`.
