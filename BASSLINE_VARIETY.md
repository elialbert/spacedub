# BASSLINE_VARIETY.md

More variety in the bass's notes. Written 2026-12-31 from Eli's question
("what would it take to get a little more bassline variety (like, the
notes)"). Not started. Four steps, cheapest first; each can be done and
asked about by itself.

## How the bass is written today

`engine/riddim.scd` (and the same in the browser engine's riddim writer):

- A bass **style** (`feel_bass`: 0 is the seed's choice, 1 to 17 hold one)
  writes a **phrase of two bars**: `[step, chord tone 0 to 4, length,
  level, glide]`. `render` turns chord tones into semitones from the
  key's root for each bar of the chord cycle.
- So the bass only ever plays **the five tones of the chord it is over**.
  No passing notes, no approach notes, no octave drops but where a style
  writes one (house roll, organ house).
- The riddim is planned in blocks of eight bars. Inside a chapter the
  phrase is never written afresh: one note moves, splits, merges, is
  dropped, or a quiet passing note grows in. Restless sets how often.
- The **locked styles** (`feel_bass` 6 to 13: on the beat, rolling 16ths,
  offbeat pump, gallop, dancehall, the three house ones) never move,
  merge, drop or duet. Their notes are the same all track.
- Most presets hold one style (techno 6, tech house 11, dubstep 16), so
  "the style changes every few minutes" only happens at `feel_bass` 0.
- Dials that already touch the notes: Restless (`feel_restless`),
  Switch-up (`x_switch`, a second phrase after a drop), Subject
  (`x_subject`), Melodic / `feel_static` (how far a style leaves the
  root), `feel_offbeat`, `feel_phrase4`, `feel_poly`.

## Rules for all four steps

- Every new behaviour behind a dial that rests at 0 = exactly as now.
- Both engines, in step; the notes compared in `parity.rs` (passages).
- Never touch `e1`, `plain`, `bare`, `biokinetics`.
- The sub: no note below what `fit` allows today; nothing new under the
  bass's lowest note. An octave drop is only taken where it stays in
  range. Run the safety tests and `check-safety.py` at the end.
- A/B clips for each step on at least two genres, one of them a locked
  style (techno) and one a free one (dub plate or steppers).
- The shoot-down rule of `MORE_CREATIVE_SOUNDS.md` holds: cheesy or
  annoying on two genres and it comes out.

## Step 1. What the dials we have can do (no build)

Questions only. The same passage of a preset with:

- Restless at the preset's value, at 1.
- Switch-up at the preset's value, at 1.
- Subject at the preset's value, at 0 and at 1.
- Melodic (`feel_static` down) at the preset's value and at full.
- `feel_bass` 0 against the preset's held style (the style changing
  every few minutes).

Long clips (16 to 32 bars): the variety is over time, not in a bar. On
techno, dub plate, dubstep, tech house. The answers say how much of
steps 2 to 4 is needed and where.

## Step 2. Unlock the locked styles a little (`x_bass_unlock`)

A locked style keeps its rhythm, which is what makes it that style, and
is let to change **pitch** only:

- Every N blocks (N from the dial and Restless: 4 at a touch, 1 at
  full), one note of the two-bar phrase goes to another chord tone: the
  last note of the phrase first (a turnaround), then the note before it.
- Where it goes: the fifth, the seventh or the octave, by Melodic, as
  the free styles choose.
- It comes back after a block or two, so the phrase is still the
  track's phrase. The subject (`x_subject`) is not touched.
- Rolling 16ths and the gallop: the change is to a whole beat's worth of
  notes, not one sixteenth.

In the planner where the locked styles are passed over ("never move,
merge, drop or duet"): a new kind of move for them only.

## Step 3. More notes (`x_bass_notes`)

The step that changes the notes most. A pass over a rendered phrase (so
it works for every style), adding notes that are not chord tones:

- **Approach notes**: a short note a semitone under or over the next
  note, on the sixteenth before it. Most before a bar line or a chord
  change.
- **Passing notes**: where two notes are a third or more apart with room
  between them, a note of the scale between.
- **Octave drops and lifts**: a note in the second half of a bar down or
  up an octave, where it stays in range.
- **A flat seventh or flat second pickup** into the one, for the dub and
  dubstep families.

The dial is how often (none at 0; at full about one added note a bar and
one octave move in four bars). Which kinds a preset gets could be a
second dial or by thirds of one; decide when building. Added notes are
quiet (a level of 0.6 to 0.8 of the note they lead to) and short, and
none is added on a step where the kick lands under a long held note.

Open: whether the second bass (`mid`) follows. Start with no.

## Step 4. A bass style drawn per track (`feel_bass_b`, `feel_bass_c`)

Like the lead pools of 2026-12-31 (`POOL` in `music/lean.rs`), but not
through the lean: `feel_bass` decides what is dealt, so the draw has to
happen **inside the riddim's writing**, from the riddim's seed, before
the plan is made.

- Two dials on `feel_bass`'s scale, 0 = not in the draw. A riddim draws
  among the preset's style (counting twice) and the others that are up.
- "This track:" says which (the riddim's record carries the drawn style;
  the panel's Bass buttons show it).
- A preset's other choices should be styles of its family (techno: on
  the beat, offbeat pump, rolling 16ths; house: house roll, organ house,
  deep sub), chosen with Eli by ear, not set by an agent.

Check: the timetable must not move (a riddim's length and tempo are the
preset's), as `between.rs` checks for the lean.

## Order and size

| Step | Size | Depends on |
|---|---|---|
| 1. Questions on the dials we have | an hour, no build | nothing |
| 2. `x_bass_unlock` | 2 to 3 hours | step 1's answers on techno |
| 3. `x_bass_notes` | half a day to a day | nothing |
| 4. `feel_bass_b`, `_c` | half a day | nothing |

Fixtures are posted again after each step that changes what a riddim
writes (`scripts/post-fixtures.py`), and each step ends with its own
batch of questions.

---

## Critique of This Plan (Before Building)

Reviewed 2026-12-31 against `engine/riddim.scd`, `engine/seq.scd`,
`engine/conductor.scd`, `web/crates/spacedub-core/src/music/lean.rs`, and
`config/presets/`.

### What's Good Here

- **Step 1 ("audition existing dials on 16–32 bar clips before writing code")
  is the right first move.** It prevents building new machinery for variety the
  engine can already produce, and forces long enough clips to judge phrasing
  over time.
- **Keeping Step 2 rhythmic-locked** (moving pitch while preserving the grid
  for techno/psy/house) protects the pocket that makes those styles work.
- **Incremental, zero-at-rest rollout with D1 floor checks** matches the repo's
  safety and parity discipline.

---

### Factual Mismatches Against the Current Codebase

Fix these assumptions before designing Step 1 clips or Step 2 code:

1. **There are 20 bass styles (`feel_bass` 1–20), not 17**
   (`engine/riddim.scd:312-406, 997`): `18 log drum`, `19 slides`, and
   `20 deep space` already exist.
2. **Locked styles are `feel_bass` 6–20 (`if(style >= 6)`), not just 6–13**
   (`engine/riddim.scd:717`). Only `17 grime` swaps figures every block via
   `grime`/`grimeAB`; `14 sub roller`, `15 reese steps`, `16 wobble`,
   `18 log drum`, `19 slides`, and `20 deep space` all go through the locked
   branch.
3. **"Their notes are the same all track" is inaccurate — locked styles already
   have a `\pitch` mutation** (`engine/riddim.scd:722-728`), which toggles
   `ph[1][lastIdx]` to another chord tone and back. The *actual* reasons
   `techno` (`feel_bass: 6`) feels locked to one note today are three specific
   choke points:
   - `techno.yaml` sets `feel_melodic: 0.12` (`still = 0.88`), so the
     `u.() >= still` check rejects **88%** of `\pitch` mutations;
   - `x_subject: 0.75` sets `kept = true` for the first 5 blocks (40 bars) of
     every chapter (`engine/riddim.scd:940`), which **blocks `\pitch`
     completely** on locked styles even though `marks` is only populated for
     `style < 6`;
   - `fit` (`engine/riddim.scd:255-258`) caps `top` tightly when `still` is
     high (`if(asked >= 11) { top = top.max(12) }` exempts house/jungle/etc.,
     but **not** techno `6`/`8` or psy `7`/`9`), folding fifths/octaves back
     down on higher roots like `A1`.
4. **Several existing bass-note dials are missing from the inventory:**
   `x_b2_bass` (Phrygian flat-2nd turnaround in `engine/seq.scd:1623`),
   `x_octave` (8-bar downbeat octave drops in `engine/seq.scd:1628`),
   `x_echo_bass` (post-drop rhythm from the echo), `x_phrygian`, and
   `x_key` / `x_brake_key` (drop/brake key changes).

---

### Step-by-Step Blind Spots & Hidden Traps

#### Step 1 (Existing dials)
- **Don't test `feel_bass = 0` on `techno`, `dubstep`, or `tech house`:**
  When `feel_bass == 0`, `choose.(u.())` (`engine/riddim.scd:278`) only draws
  from dub reggae styles **`1–5`** (`drone`, `answer`, `pulse`, `slide`,
  `walk`) — never `6–20`. Putting a reggae bass over 4/4 techno or tech house
  will likely waste Eli's A/B time unless you genuinely want to test that
  crossover.
- **Restless alone on `techno` will look broken:** Because `still = 0.88` and
  `kept` suppresses `\pitch` for 40 bars, raising `feel_restless` to `1` on
  `techno` while keeping `feel_melodic = 0.12` and `x_subject = 0.75` will
  mostly change note *lengths*, not notes. Test `feel_melodic` up *together*
  with `feel_restless` (and include `x_b2_bass` and `x_octave` in Step 1).

#### Step 2 (`x_bass_unlock`)
- **Avoid duplicating the existing `\pitch` branch:** Instead of bolting a
  second turnaround mechanism onto the planner while the first one sits choked
  by `still`, `kept`, and `top`, unify them: let `x_bass_unlock` relax the
  `still`/`kept`/`top` choke on locked styles AND expand what `\pitch` can move
  (e.g., whole-beat pitch shifts on styles `7`/`9`, and occasional bar-2 anchor
  changes — root → fifth or b7 for a whole beat or half-bar — rather than
  merely flipping the final note). A 1-note turnaround every 4 blocks is subtle
  enough that Eli may still hear the loop as static.

#### Step 3 (`x_bass_notes`) — Highest Risk of Subtle Sub/Musical Bugs
- **Note-length truncation / overlap is unaddressed:** Inserting a 16th
  approach note at step `st - 1` (especially step 15 before beat 1, or a
  passing note between two sustained notes) *without shortening the previous
  note's duration* will overlap two sub-bass notes (causing mud or
  `x_mono_bass` retrigger artifacts). The pass must trim the preceding note's
  `len` cleanly (including across the barline for step 15 → bar 2 step 0).
- **Key-change (`x_key` / `x_brake_key`) + D1 floor collision:** An approach
  note a semitone below the root (`-1`) on an `F1` (`29`) riddim is legal
  (`E1 = 28 >= D1`) when the riddim is written — **until** `x_brake_key` shifts
  the track down to `D1` (`26`), turning `-1` into `C#1` (`34.6 Hz`, below D1),
  where `band.safeHz` will suddenly bounce it **up an entire octave (+11
  semitones)** into a jarring leap! Guard approach direction against `low` with
  key-change headroom, or clamp in `seq.scd` relative to the shifted root.
- **Rolling styles have no empty 16ths:** Styles `7` (`rolling 16ths`: 12
  notes/bar) and `9` (`dark gallop`: 8 notes/bar) leave zero open 16ths before
  most notes. "Insert on the 16th before" and "passing note where there is
  room" will barely fire on psytrance unless the pass **re-pitches** an
  existing 16th instead of inserting.
- **Octave drops rarely fit; octave lifts do:** Since bass roots live at
  `D1–A1` (`26–33`), a root note can *never* drop an octave without violating
  `D1`. Only notes already at `+12` (house roll, organ house, slides) can drop,
  whereas **octave lifts (`+12`)** fit almost everywhere — provided the pass
  bypasses `fit`'s tight `top` cap on styles `1–10`.
- **Interactions to account for explicitly:**
  - `r[\switches]`: apply the pass to Switch-up phrases too, or the bass turns
    sterile after a Switch-up drop.
  - `x_b2_bass`: don't stack a `b2` pickup on top of an already-flipped
    Phrygian `b2` turnaround.
  - `x_exotic_scale`: Hijaz (`M3`, `b2`) and Double Harmonic (`#4`, `M7`) live
    in `seq.scd`, not `riddim.scd`, so scale passing notes baked into
    `riddim.scd` won't know when an exotic scale is active and can clash.
  - `x_808`: inserting a 16th pickup at step 15 right into an 808 downbeat can
    smear the 808's attack; either suppress step-15 pickups when `x_808` takes
    beat 1, or keep them very short (`<= 0.75` step).
  - **Sub mud guardrail:** Semitone-below approach notes at `38–55 Hz` should
    stay short (`<= 0.75–1.0` step) with `slide = 0` by default so low-end
    beating doesn't cloud the kick/sub.

#### Step 4 (`feel_bass_b`, `feel_bass_c`)
- **Watch the `asked` vs. `style` ordering bug in `engine/riddim.scd`:**
  Line 258 (`if(asked >= 11) { top = top.max(12) }`) reads `asked` *before* the
  planner runs. If a track draws `feel_bass_b` (say `11` house roll on a preset
  whose primary is `8` offbeat pump, or `4` slide on `13` deep sub), the draw
  must happen at the top of `generate` before `top`, `r[\patterns][\bass]`, and
  the planner — and `feel_bass_b`/`_c` must be added to `Feel`, `r[\feel]`,
  `stFeel` (Station), and `dials.tsv` (`riddim,snap`).
- **Don't drive the panel's editable Bass buttons with the drawn style:** If
  the Bass buttons flip to the drawn style, saving a preset or editing another
  dial risks overwriting the preset's saved `feel_bass`. Keep the Bass buttons
  bound to the hand/preset value and show the drawn style in `"This track:"`
  (the same pattern `POOL` already uses in `lean.rs`).
- **Track-only vs. chapter-level switching:** `feel_bass = 0` already switches
  styles across chapters (every 48–96 bars), which is great on 10–20 minute
  riddims — it just only knows styles `1–5`. Allowing a pool (`feel_bass`,
  `_b`, `_c`) to switch at **chapter boundaries** (or on `x_switch` drops), not
  only once per track, gives *intra-track* variety too instead of waiting 5–15
  minutes for the next track.

---

### Two High-Leverage Ideas Missing From This Plan

1. **Chord / root progression variety (breaking the 1-chord ceiling):**
   In `engine/riddim.scd:226`, `feel_melodic` (`still`) simultaneously controls
   bass movement *and* the odds of a 1-chord track. On `techno`
   (`still = 0.88`), **88.4% of riddims stay on a single chord for the entire
   track**, and even at high melody the engine only ever writes 1- or 2-chord
   cycles. Adding a 3- or 4-chord / bass-root progression option (e.g.
   `i–i–VI–VII` or `i–iv–VI–v`, decoupled from `feel_melodic` so a locked
   techno groove can still walk across chord roots) will produce far more
   memorable bassline variety than sprinkling chromatic passing notes over a
   static 1-chord root.
2. **4-bar / 8-bar A-A-A-B phrase turnarounds:**
   Every style currently writes a **2-bar** phrase (`basePhrase`), so even with
   extra notes the bass resets every 2 bars. Generalizing `x_grime_ab`'s
   A/B idea into an optional **4-bar or 8-bar turnaround** (bars 1–3 hold the
   hypnotic home line; bar 4 or bar 8 gets a rhythmic fill, syncopated pickup,
   or octave/fifth turnaround) is how real dub, techno, house, and dubstep
   basslines stay hypnotic *and* non-repetitive at the same time.

---

## What was built (2026-12-31, night)

All of it, in both engines, each behind a dial at 0 (`spec.md`, "More
variety in the bass's notes", has what each does to the notes). Nobody
has heard any of it. The critique above changed the plan in these ways:

- **Step 1** is questions q293 to q296 (`/ab`). Restless is asked with
  Melodic, and with Subject at 0, as the critique said it had to be.
  `feel_bass` 0 against a held style is not asked: it only knows the
  five reggae styles. The flat second and the octave drop made no
  difference in the bars tried and are not asked.
- **Step 2**, `x_bass_unlock`. Not a second mechanism in the planner
  and not the planner's own `\pitch` move, which Subject and Melodic
  choke: a turnaround on a copy of the phrase as it is played, on a
  clock of its own (every one to four blocks), so the plan is what it
  was and the phrase always comes back. Whole beats move together, and
  over half the dial the bar's first half can go to the fifth or the
  seventh. With it up a locked style's notes may reach the octave (the
  `top` fold let only the house styles).
- **Step 3**, `x_bass_notes` and `x_bass_notes_kind`. The note before
  is cut to make room (never by more than four tenths). A rolling bass
  has a sixteenth take the pitch, and gets no new onset. Octaves go up
  where that fits and down only where it stays a semitone over the
  lowest note. An approach from below needs a semitone of room over the
  lowest note, else it comes from above. Added notes are 0.75 of a
  sixteenth, with no slide. Switch-up's phrases get them. Not done:
  nothing looks at `x_exotic_scale` (a passing note is of the riddim's
  own scale), at `x_808`, or at `x_b2_bass` (which may turn an added
  pickup into the flat second, as it would any last note of a bar).
  The second bass does not follow.
- **Step 4**, `feel_bass_b` and `feel_bass_c`. The draw is at the top of
  the writing, before `top` and the first pattern. Once a track, not a
  chapter. The Bass buttons are the preset's; the plan's label names
  the style. No preset has a second style: q313 to q316 ask which.
- **The turnaround bar**, `x_bass_turn`, and **more chords**,
  `x_chords_more`: the critique's two missing ideas.

Found while building, by reading what was written and by the tests: an
approach note into another added note, a passing note that cut a drone
in half, a note added on the kick's step of a rolling bass, an added
note under two slides at once, and a turnaround that left a one-note
bar as it was. And by a second reading of the whole change at the
end: SuperCollider's unlock moved a bar's last note twice where the bar
ends in its third beat (deep sub, the wobble, slides, deep space), so
the two engines would have ended such a bar on different notes (parity
cases 94 to 98 are for it). On the page, an arrow-key step on the two
style dials is one whole style.

Not done: "This track:" does not name the drawn style (it is the
lean's line; the plan's label in "Now playing" does). `check-safety.py`
passes (it was run after the desk changes of the same night; nothing
here touches the desk).

The questions are q293 to q318: the dials there were, unlock on three
presets, more notes on five and its kinds on two, the turnaround on
four, more chords on four, and which second styles four presets could
have.
