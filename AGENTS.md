# AGENTS.md

This repo is AI-driven. Agents write the code and the docs. Eli listens,
decides, and turns the physical knobs.

## How to work here

- **Commit and push always.** When a change is complete and checked, commit it
  and push it without being asked. Write messages that say what changed and
  why.
- **No branches.** Work on `main`. No feature branches, no pull requests.
- **Roll forward.** When something is wrong, fix it with a new commit. Don't
  revert, reset, or rewrite history.
- **Push over SSH.** The remote is `git@github.com:elialbert/spacedub.git`.
  HTTPS pushes are refused.
- **Eli runs sudo.** Give him the command to paste. Don't run it.

## Read first

- [`STATE.md`](STATE.md) says where things stand and what is next. Read it at
  the start of every session and overwrite it when the state changes.
- [`spec.md`](spec.md) says what gets built and in what order.
- [`brief.md`](brief.md) says why.
- [`docs/LISTENING.md`](docs/LISTENING.md) says what Eli should listen to
  next and what to ask him. Keep it short (his word, 2026-12-30: "the old
  one is too long"): put new questions for his ear there, not in
  `STATE.md`, and when a section has been heard and answered move it to
  [`docs/LISTENING_ARCHIVE.md`](docs/LISTENING_ARCHIVE.md), which has
  everything he heard before. The plans and reviews of earlier work are
  in `docs/` too.

- [`VISUALIZER_SPEC.md`](VISUALIZER_SPEC.md) is the visualizer (VIZ on
  either page; `panel/static/viz.js` and `panel/static/viz/`, copied
  into the browser version by `web/build-web.sh`). Its section 11 is
  the score both engines give it, and is kept the same in both as the
  music is (`scripts/check-viz-score.py`, on the dev engine); section
  15 says what there is now: one world, the Optical Desk
  ([`VISUALIZER_OPTICAL_DESK_V3_SPEC.md`](VISUALIZER_OPTICAL_DESK_V3_SPEC.md)).
  Its checks are outside `scripts/test.sh`: `node web/test/viz-time.mjs`
  (seconds), `node web/test/viz.mjs` (the real page, two minutes, after
  `web/build-web.sh`), `node web/test/viz-harness.mjs` (eighteen
  minutes in software: for a change to the Desk itself). How it looks
  moving is Eli's to say, as the sound is: an agent judges by stills
  and says so.

- [`ab/THESES.md`](ab/THESES.md) is what is being asked of his ear
  through the A/B page (`/ab` on the panel), and what his answers have
  settled. `scripts/ab.py` (its first lines say how) makes a question
  from two to four offline renders and waits for his answers: `try`
  before `add`, so that no question is about a dial that does nothing
  in the bars chosen. A session of it is a loop: `scripts/ab.py wait`
  in the background, read what comes back, write the result into
  `ab/THESES.md`, add the next questions. Presets change, and the
  commit and push happen, when the session ends, not answer by answer.

Keep `spec.md` current in the same commit as any change that contradicts it.

There are two engines: SuperCollider (`engine/`, `panel/`) and the browser
version (`web/`, see [`web/README.md`](web/README.md)). They play the same
music and are kept the same by hand. A change to one that should reach the
other is made in both, and `scripts/test.sh` says whether the notes still
agree.

**A dial is written once.** [`config/dials.tsv`](config/dials.tsv) has
every dial's range, resting value and kind, and both engines read it.
A new dial is a line there, a `d.dial("name", ...)` in `params.rs`, a
`deskAdd` in the `.scd` file that reads it, and a line in
`panel/static/dials.js`, which is the one file of dials for both pages.
`scripts/test.sh dials::` names whatever is missing, without an engine;
`scripts/check-dials.py` compares the two engines' tables on the dev
engine (`scripts/dev-engine.sh start`, which also prints what the
engine complained of as it loaded).

**Tests are in tiers, and the budget is Eli's** (2026-12-30: "the amount
of time it takes to do tests and safety tests is absurd for a fun toy
project. if the bass is too loud i'll hear it"): one minute of safety
checks, five of tests. `scripts/test.sh safety` (40 s: the limits, on
every saved preset), `scripts/test.sh` (a minute and a half, safety in
it), `scripts/test.sh NAME` for one test. `scripts/test.sh extended`
is the long sweeps (`#[ignore = "extended"]`, four and a half
minutes): run it only when there is a bug to hunt. A test that renders
more than one thing renders them side by side (`par` and `both` in
`tests/suite/main.rs`): the time is the rendering, and one after
another holds the whole run up. A new test that takes more than a few seconds is
marked extended unless it is the only thing standing between a change
and the sub.

## Things that are easy to get wrong

- **You cannot hear the output.** Eli's ears are the only judge of the sound.
  Use renders, spectra and his marks, and don't claim something sounds good.
- **The speakers are also the home theater.** Don't change anything
  system-wide: the default output, PipeWire settings, Easy Effects, or the
  bass boost filter.
- **The subwoofer can be damaged.** It is ported, driven by a bridged amp with
  no limiter. Never lower or remove the subsonic filter or raise the limiter
  ceiling without Eli asking. The engine has no volume of its own: the
  computer's main volume is its volume, so never start audio on the
  speakers yourself. See `spec.md`, "Protecting the sub".
- **Babies sleep in this house.** Don't play anything through the speakers
  unless Eli has asked for it in the current session.
- **A browser is a speaker.** The browser version (`web/`) plays through
  the machine's default output. Never open it in a browser from an agent
  without `--disable-audio-output --mute-audio` (as `web/test/browser.mjs`
  does). `spacedub-cli render` needs no audio device at all: prefer it.
- **Reference recordings stay out of the repo.** They are copyrighted. The
  output of the machine is synthesized.
- **The panel and stream bind to the Tailscale address only**, and the
  panel to localhost for `tailscale serve`. Never the LAN, never `funnel`.
- **This repo is public.** Recordings hold family voices; headlines are
  Eli's reading history; his sources are in `config/local.yaml`. None of
  it goes in a commit, a log line or a committed render. Never print or
  log a headline's text. (One address is public by his word,
  2026-12-27: the daily data file that `web/app/outside.js` reads by
  default.)
