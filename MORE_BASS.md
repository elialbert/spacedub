# More bass

The first prototypes should give `dubstep` a bass that speaks in time with the
drums and `grime` a square bass that cuts off sharply enough to make the gaps
part of the hook. `deep 140` is the control for both. It can get its identity
from sub phrasing, a short kick and empty space at the same tempo. All three
can have the same low-end budget and still feel like different records.

This proposal uses the working-tree presets through New ground batch 5,
including the square, log drum and 808. The baselines below come from the
preset files, both engines and the saved SuperCollider event fixtures.
The audible diagnoses are hypotheses for Eli to check.

## What makes the bass now

| Part | What the engines do |
| --- | --- |
| Phrase | `feel_bass` picks the note-writing style. Changing cycles among Drone, Answer, Pulse, Slide and Walk. The fixed styles add club pulses, rolls, gallops, dembow, long sub lines, Reese steps, Wobble, Grime, Log drum and Slides. The planner works in eight-bar blocks and can remember a phrase, write a duet or change it on a drop. A Bass button can select a rhythm without selecting its expected oscillator. |
| Body, `bass` | A mono sine with variable second and third harmonics, soft saturation and a 260 Hz low-pass. Presence gives low notes more harmonics. Pressure, dubstep and grime share a +2.316 dB low shelf, even though their Presence and upper voices differ. |
| Character, `growl` | A second synth on the note with driven harmonics, optional beating, pluck, grit, filter motion, fold and a ghost tail. Its two 95 Hz high-passes leave most of the fundamental to the body. Wander and Personalities move the balance among abyssal, liquid, mechanical, organic and extraterrestrial. This voice can keep filling a gap after the body has ended. |
| Keyboard layer and duet, `mid` | Organ, pluck, three detuned saws for reese, square or log drum can follow the main phrase. Low keys get an octave lift for the whole layer. The voice has two 85 Hz high-passes. A separately written upper part from the planner can use the same strip and fader. |
| Kick/bass substitution | The 808 plays the body patch with a two-octave pitch fall in 20 ms, a click and a fading bump. It replaces the body on a seeded share of notes, downbeats first. Its front is stronger when it takes a kick's place. Growl and the keyboard can still play. The displaced kick sends no duck trigger, including to the chords and effects. |
| Desk and form | The kick ducks all three bass strips with a 5 ms dip, 50 ms hold and 200 ms recovery. Sub out can leave the upper bass exposed and bring the body back alone. Drop impact can write a downbeat and briefly change bass level, attack, harmonics or octave. Kick rumble is a separate, band-limited tail on the kick strip. |

[SuperCollider voices](engine/band.scd) · [Sequencing](engine/seq.scd) ·
[Phrases](engine/riddim.scd) · [Desk](engine/desk.scd) ·
[Conductor](engine/conductor.scd) · [Rust engine](web/crates/spacedub-core/src)

### Which dials to reach for

| To change | Dials and their limits |
| --- | --- |
| Where the line sits | Bass buttons, Melodic, Off the one, Four-bar phrases, Odd cycles and Subject select or reshape the phrase. Flat second applies to eligible late notes in Phrygian. Many styles guard their grid. Switch-up selects a drop phrase and, under a break, can change the break too. Onset changes and timbre changes deserve separate comparisons. |
| Note length and pitch | Tails bends long notes down by up to about a semitone, within the pitch floor. Octave drops chooses eligible downbeats. One note at a time trims overlapping body notes and the keyboard layer's hold in the straight path. Growl still has its own hold, release and ghost, and the layer has its own release. Crisp returns governs how the conductor brings the floor back. |
| Weight and audibility | Presence changes the body's harmonics. Bass fader and Low shelf change the body's level, with the shelf concentrated around and below 80 Hz. Growl and Mid faders are better first probes for bite. The Mid fader also moves any duet on that strip. |
| Shape and dirt | Wander and Personalities govern the existing character blend. Fold is on Growl. Crunchier is a broader clipping and sample-hold control that reaches the keyboard layer and other voices. Deeper also changes the drums and the body's release and darkens several bass sounds. Neither is an isolated drive control for a bass patch. |
| Add a voice | Bass layer sets how much keyboard follows the phrase. Bass layer is selects organ, pluck or reese. The second kind overrides that selection. Zero follows the first selector, above zero and below 50% picks square, and 50% or above picks log drum in the code. Reese movement only acts on an active reese layer. The 808 dial is a note share weighted toward downbeats. |
| Make room for it | Kick punch, Break pitch, kick and bass faders, bass duck, chord Pump and kick rumble determine how the front and tail fit together. Echo, spring and chamber sends can make a character note fill the next gap. Use the upper strips for conspicuous throws. |

[Bass controls in the panel](panel/static/index.html) ·
[Browser controls](web/app/index.html) · [Preset files](config/presets)

## First release candidates

### Dubstep · make the midrange play a rhythm

The saved `dubstep` is pinned at 140 with a 75% halftime break, Wobble
phrasing, 80% reese layer, 85% Reese movement, 55% Fold and about 71%
Presence. Wobble generally holds one note a bar. The reese's per-note
cosine opens from 180 Hz to at most about 1.4 kHz at this setting and
reduces its gain as it opens. The sequencer picks a half-, quarter-,
eighth- or eighth-note-triplet rate for an eight-bar block and starts each
note with the filter closed. In the bar 24 fixture, the first three notes
all use 1.167 Hz (half-note cycles), and the first note holds for 1.68 s.
That can make a moving texture while leaving the rhythm of the phrase
mostly unchanged. Fold is processing the parallel Growl, so it can add
edge without changing the reese's rhythmic profile. [Dubstep preset](config/presets/dubstep.yaml) · [Bar 24 event fixture](web/crates/spacedub-core/tests/fixtures/sc_perf_25.txt)

1. **Classic wobble.** Use the existing reese as the first carrier.
   Give the upper voice a two-bar modulation score with beat-relative
   phase. Start with one long opening, two short answers and a patch of
   quiet around a snare. Try a quarter-note opening into eighths in the
   answer, with eighth-note triplets as a turnaround. A rate change on
   an already held note should stay in time without a phase jump.
   Repeat the figure across the section so the listener learns it.
   Keep the body steady through a wobble and reserve actual body rests
   for the written phrase or conductor.
2. **Make closed and open distinct.** Try a rounded triangle or skewed
   envelope with a shorter opening than the current cosine. Prototype a
   range roughly 160–220 Hz closed to 1.2–2.4 kHz open, with a brief
   amplitude dip on closed hits. Audition peak resonance and gain
   compensation together. Give the reese the upper voice's budget by
   turning down generic Growl in the prototype. A peak-matched sweep
   should still have a clear vowel and gaps.
3. **Give the second drop a new answer.** Once the classic voice reads,
   add an optional FM or formant answer. Use a bright, harmonically
   related FM carrier or paired resonant bands, driven in the midrange
   and high-passed after nonlinear processing. Let it speak for a short
   end-of-phrase slot or replace a few reese answers on drop two. A
   modest feedback-free drive stage can make that answer coarse without
   smearing the next note. Keep its stereo texture above the body and
   check the summed mono signal.

Compare an unchanged phrase with the modulation score first. Then
compare the classic and FM answers with that same score. A recognisable
wobble should survive at matched level with the low bass filtered out of
a copy of the render. In the full mix, the snare should still have its
own front and the sub should feel continuous under the moving layer.
That split lets the producer draw the filter rhythm against the drums
while keeping the low note steady. [Subaqueous Music, Getting Solid Dubstep Wobble Bass](https://www.subaqueousmusic.com/getting-solid-dubstep-wobble-bass/)

### Grime · make the square the hook

The 140 BPM `grime` already has the dedicated Grime rhythm, 80% grime
break, 70% Machine drums, 85% square layer and 80% Switch-up. The planner
chooses from six short figures and deals a different one every eight
bars. All six main figures start on the one in the base table. The
second bar can rest or hold a longer note. The current square
falls to 45% of its initial amplitude in about 50 ms and then carries on
for the layer's hold. It also shares the common saturation and crunch
stage. Growl remains at 0 dB with 30% Fold and 5.5 dB of kick duck on all
three strips. The bar 24 event fixture shows a 643 ms square hit on an
answer. It is worth hearing how much of the scratch comes from Growl or
crunch, and how much of the perceived softness is the square's sustained
floor and the common duck. [Grime preset](config/presets/grime.yaml) · [Bar 24 event fixture](web/crates/spacedub-core/tests/fixtures/sc_perf_74.txt)

1. **Try a dry, front-loaded square.** Start with the saved groove and
   square. Lower Growl and turn down the square's inherited crunch for
   a diagnostic render. For the new voice, use a band-limited square
   or near-square pulse. Start with 2–5 ms attack and 20–45 ms release
   on stabs. Bring the cutoff down quickly after the front and give the
   square a lower sustain on stabs plus a deliberate hold envelope on
   answers. Keep a simple body underneath only on selected weight-bearing
   hits. A bare, slightly higher square response can carry a line with
   no new low sustained energy.
2. **Separate attack from recovery.** Let the square cut through on
   selected kick pickups. Audition a shorter 40–80 ms recovery or less
   depth on the upper voice while the body keeps its existing kick
   pocket. Time both from the kick that actually plays. Keep the top
   mostly dry, with a single filtered throw at a switch as an option.
3. **Write an eight-bar A/B.** Repeat one recognizable accent figure in
   A. Answer in B with a delayed first stab, an early cut to silence or
   one short, connected slide into a higher last note. Bring A back after
   B. Keep the gaps around the snare and leave whole bars for an MC.
   A later variant can replace one answer with a pitched metallic
   stab. Check that the planner and Switch-up yield one coordinated
   eight-bar contrast when they land on the same boundary.

The listening target is a bass hook that can be tapped back after eight
bars. The square should have a sharp cut and a clear pitch even at a
moderate level. The B section should be identifiable from the bass and
drums alone. The square, slide and alternating eight-bar blocks are
documented techniques of early grime and Eski production. [Plastician on early grime](https://www.redbullmusicacademy.com/lectures/plastician-plasticman-grime-virtuoso/)

### Deep 140 · let the space carry the weight

`deep 140` already has Sub roller, 20% Presence, Growl at −9 dB, the layer
at zero and a sparser version of the halftime break. Start with phrase
timing. Give it one sustained anchor, a second note that arrives after
the snare or on a pickup, and a clear mute before the phrase cycles.
Compare the current 20% Presence with a little more second harmonic on
the quiet answer so its rhythm survives on small speakers. Leave much
of the sustained anchor round. Try a single high-passed echo from an
answer late in the phrase, then let the body reappear on its own.
[Deep 140 preset](config/presets/deep%20140.yaml)

### Controlled comparisons

- **Dubstep.** Mute the generic Growl with its fader, solo the reese on
  Mid, then compare Reese movement at 0 and the saved 85% over the same
  notes. Restore body and drums. Test the new score against the old at
  the same upper-band level. Use a separate candidate preset for review,
  since `dubstep` is Eli's save.
- **Grime.** Keep the square at 85% and run the same passage with Growl
  audible and down, then try lower Crunchier on the isolated square.
  Inspect the resulting gaps and the tail near the snare. With the full
  drums back, compare a new envelope on the old grid before trying the
  A/B phrase.
- **All three.** Print the note and accent schedule and capture body,
  Growl, Mid, kick and full mix. Compare body levels at the same root,
  and compare the natural preset grooves separately. Ask Eli which
  voice he can follow at a matched level, where the low end goes away
  and whether the bass moves with the drums. Record listening prompts
  and results in [LISTENING.md](docs/LISTENING.md) when candidates exist.

## Extend the preset families

| Presets | What they do today | What to try |
| --- | --- | --- |
| `dub plate`, `black ark`, `nyabinghi`, `lovers rock`, `melodic` | Changing with Tails on the first three; fixed Walk on the last two. Standard body and character. | Model a fingered electric bass with a phase-consistent attack, a fast-falling second/third harmonic and a round sustain. Write fingered short/long pairs, one restrained grace slide and an answer around the one-drop. Keep Nyabinghi long around the hand drums, Black Ark warmer and rougher on the attack, and Lovers Rock legato with melodic pickups. |
| `call and answer`, `on-u live`, `mc session`, `phrygian`, `odd time` | Answer, Changing, Pulse, Slide and Changing respectively, with the same family of bass voices. | Give Call and Answer a round question and a muted upper-register reply. On-U can use a struck-string accent and a timed echo cut. Give MC Session a clearly reserved bar. Use a deliberate passing slide for Phrygian and let Odd Time keep one recognisable anchor where the meter turns over. |
| `steppers`, `digital dub` | Steppers locks On the beat to four dub kicks. Digital dub layers a square at 70% over Changing and uses machine drums. | Try detached pickups between kicks on Steppers with a shallow per-hit length contour. For Digital Dub, use a stable pulse-width patch with a little sampled-keyboard grain, repeated evenly, and a single echo thrown from the high reply. Keep the timing straighter and the articulation squarer than the fingered roots voice. |
| `deep night`, `ghost room`, `space echo`, `zion orbit`, `pressure` | Mostly Changing with the usual body/Growl; Pressure is Pulse with 55% Fold. | Deep Night and Ghost Room get fewer, longer entries with a quiet harmonic emerging late. Put a tiny upper answer into Space Echo's delay and let Zion Orbit's upper duet drift with a stable center. Develop Pressure into short, dry, band-limited saturation around the kick, distinct from the longer dubstep wobble. |
| `tunnel dread`, `berlin chord`, `broken pole`, `psydub` | Tunnel Dread uses Slide and strong Fold; Berlin Chord uses Pulse; Broken Pole and Psydub use Changing. | Give Tunnel Dread a slow nasal sweep over its long slide, and Berlin Chord a blunt filtered pulse under the chord decay. Let Broken Pole mute and re-enter on a recurring broken-beat pickup. For Psydub, use a slow upper-band FM reply or filtered tremolo against the existing arpeggio and keep the swung low line spacious. |
| `trip hop`, `hip hop`, `chill hip hop` | Trip Hop and Chill Hip Hop use Sub roller; Hip Hop uses Changing. All use boom bap break material in the working tree. | Give kick and bass one shared grid and some shared accents. Let one pickup go to bass alone and one kick have its own space. Start with one two-bar phrase and a stable swung pocket. Hip Hop can try a clipped mono pluck with a short, rounded tail; Chill Hip Hop a fingered decay with softer harmonic accents; Trip Hop a darker sustained line with a band-limited parallel drive. |
| `deep house`, `piano house`, `dub disco` | Deep sub with 40% reese, Organ house with 85% organ, Organ house with 50% pluck. | Make Deep House round with a short filter accent as the bass comes up from the kick's duck. Make Piano House's organ bass percussion and octave pickups answer the piano. Give Dub Disco a sustained fingered or pulse-wave note on the anchor, then octaves and a muted pickup; shorten its release on busy bars. |
| `tech house`, `minimal`, `club 128`, `ukg bounce` | The first two use House roll and a pluck at 75% and 50%. Club 128 uses Offbeat pump. UKG uses Answer with 35% organ. | Tech House gets a dry short saw/pulse with a different cutoff on the octave; Minimal leaves more holes and alternates hollow and muted attacks. Club 128 uses a regular, ducked offbeat tail. UKG gets syncopated sub notes with a short high organ reply, tied to the same shuffle as the break so the bass can push and answer the skipped kick. |
| `amapiano` | Log drum rhythm at 112 with a 90% log layer, pitched over a normal bass body, with Growl at −6 dB and a softer kick. The layer is a short downward pitch sweep and a knock from band-passed noise and a higher partial. | Make a pitched percussion hit that owns the low note on selected accents. Try a quick pitch fall and a velocity-sensitive resonant knock, with firmer knocks on the syncopated answer and lighter taps around it. Keep high replies on the layer, and let the low log hit ring into its gap. Give the sequencer an explicit kick policy for that hit and measure its tail against the body it replaces. |
| `techno`, `dark rumble`, `melodic techno`, `acid warehouse`, `electro` | Techno, Acid Warehouse and Electro use On the beat; the other two Offbeat pump. Dark Rumble already has 88% kick rumble. Acid Warehouse has 95% Fold and a separate acid sequence. Electro layers a 45% square. | Give Techno a gated pulse joined to the kick. For Dark Rumble, shorten pitched notes where the kick tail carries the groove. For Melodic Techno, let the offbeat follow the chord roots with a restrained pluck. For Acid Warehouse, audition a dedicated mono resonant pulse or saw with short filter accents and occasional legato, using the acid strip for the upper line and budgeting the kick/body underneath it. Give Electro a fast machine-envelope square or pulse with a short octave pickup. |
| `darkpsy`, `forest psy` | Rolling 16ths and Dark gallop, both with substantial Fold, separate squelches and triplet sections. | Make the kick's decay and bass gate complementary. Compare the level and phase of the first bass cycle after each kick. Use short filter tracking on the three straight Darkpsy notes and a harder pulse on Forest Psy's second gallop hit. Keep wandering formants on the upper voices and quantify the silence before the next kick on both the straight and triplet grids. |
| `jungle dub`, `ragga jungle`, `atmo dnb`, `liquid`, `techstep` | The first two carry a Changing dub line over fast breaks. Atmo DnB uses Sub roller and 85% Tails. Liquid uses Walk. Techstep has Reese steps, 80% reese layer and 60% Reese movement. | Jungle Dub can hold a single sub through several break edits, with a short pickup when the break resets. Ragga gets a more syncopated dub answer. Keep Atmo's pitch glide slow and check the floor on the tails; give Liquid a clean legato line with rounded per-note accents. Give Techstep a long, detuned reese with slow beating or a moving notch and then short answers. Its motion can drift inside a held note, distinct from the scored dubstep wobble. |
| `halftime`, `footwork` | Halftime uses Changing and 30% 808. Footwork uses Slides and 70% 808 below a double-time break. | Halftime gets one weighted 808 anchor with a long, progressively quieter tail and a bare answer. Footwork gets a fast connected slide or a reattack on selected syncopations against the 160 BPM drum grid. Keep low ownership monophonic across the slide. Let upper click/grit distinguish accents from tied notes. |
| `dancehall`, `dark dancehall` | Both use the Dancehall bass style. Dark has 25% 808, 55% Fold and more rumble; Dancehall uses standard body and lighter Fold. | Tie a short answering note to the dembow pattern and leave the following snare open. Try a short rubbery pulse with a rounded root for Dancehall. Try a single longer 808 and a clipped offbeat upper answer for Dark Dancehall, measuring the first sixteenth of the return against Eli's earlier thin mark. |
| `e1`, `plain`, `bare`, `biokinetics` | Starting tuning and reference presets. `bare` and `biokinetics` pin Drone. | Use as baselines for unchanged playback with the new controls at rest. |

## Controls and implementation order

1. **Make the first pair with the existing strips.** Prototype the
   classic wobble score on Mid and the short square articulation on Mid.
   Keep the current Bass style buttons and layer selectors. Add two
   opt-in Bass controls, **Wobble phrasing** and **Square articulation**,
   visible when the matching layer is in use. Zero takes the existing
   path. At 100%, every eligible phrase uses the new profile. Start the
   prototype at 25%, 50% and 100% and make intermediate values a
   deterministic share of two-bar phrases. Separate upper-voice
   envelope and filter choices from the note grid so each can be
   compared independently. Bring the second-drop FM answer and grime
   A/B pattern in after the corresponding voice is clear.
2. **Give percussive bass ownership of the low note.** Prototype the
   Amapiano log hit and then the footwork/halftime 808 tail. Reuse the
   current 808's selection and replacement rules where they apply.
   Describe each event's low owner, attack, end and glide, and whether
   a separate kick fires. Derive chord/space duck separately from bass
   duck so a replacement can keep the desired pump without ducking
   its own front. Keep kick and bass on an agreed actual onset,
   including double-time break subdivisions. Expose decay/glide
   variations as opt-in controls once these comparisons are available.
3. **Develop the remaining families in small pairs.** Start with the
   fingered roots voice and the DnB reese. Then test the shorter club
   envelopes, acid articulation and the psy kick/bass gate. Reuse the
   existing phrase styles where their actual onsets already fit. Tune
   at the candidate preset's saved dial positions before considering
   a wider retrofit.

Use the existing voice and strip paths for desk faders, cuts, sends and
returns. Write beat phases and role choices in the sequencer and pass
them explicitly to the voices. Seed new choices independently so a
resting control leaves the old plan and event stream intact. Match the
two engines and panels, and show the chosen profile and phrase or
section in Now playing. Keep continuous controls smooth on live moves
and make discrete changes take effect at the chosen phrase boundary.
Test station interpolation, joining a phrase mid-note, preset swaps,
recuts and drop returns. A/B should be able to isolate a phrase change
from a synthesis or mix change.

## Acceptance and safety

- Keep the 35 Hz sixth-order subsonic filter, the calibrated D1 floor,
  the −9 dBFS sub RMS ceiling and the −1 dBFS limiter. Use the existing
  pitch policy on every glide, release bend and octave choice. Give
  a replacement log or 808 the body's low-band budget. Keep width and
  modulated distortion in the upper voices, high-pass after nonlinear
  processing and check stereo as well as the mono sum. Keep the
  preset low shelf, bass fader and bus gains at or below the baseline.
  [Protecting the sub](spec.md#protecting-the-sub) · [Engine limits](web/crates/spacedub-core/src/safety.rs)
- Render offline at fixed seed, wall time, bar, sample rate and faders.
  For a timbre comparison use identical note and kick onsets. For a
  phrase comparison keep voices fixed. Print per-hit registers, lengths,
  role selections and rates. Match comparison level on the relevant
  stems and check the full mix at saved values. Measure the first
  sixteenth below 110 Hz on a return, overall and loudest-second
  levels below 160 Hz, leakage below 25 Hz, and the contrast in the
  160–500 Hz and 500 Hz–2 kHz bands. Measure bass output in intended
  gaps as well as on hits. Preserve headroom at the master by matching
  the new voice's output gain before it hits the desk.
- Exercise the lowest roots, full drive and hard resonance, overlapping
  kick/808 timings, slow and fast modulation, loudest preset combinations
  and long tails. Include breaks, triplets, swaps, Sub out, mute and Stop.
  Use the existing limits suite and offline renders, and compare matched
  SuperCollider and Rust passages and event dumps. Include at-rest
  fixtures and the actual values candidates will use. Keep all first
  listening passes offline for Eli. [Rust safety tests](web/crates/spacedub-core/tests/safety.rs) · [Offline rendering](web/README.md)

## What is built (2026-12-29, branch `more_bass`)

Step 1 of "Controls and implementation order", in both engines, each
behind a dial that rests at 0. `spec.md`, "More bass", has the numbers
and [LISTENING.md](docs/LISTENING.md) the questions.

| Proposal | Built as |
| --- | --- |
| Dubstep 1, a two-bar modulation score | **Wobble phrasing** (`x_wobble`): three figures, beat-relative, a turnaround every fourth phrase, a share of the two-bar phrases |
| Dubstep 2, closed and open distinct | In the same dial: a skewed gesture (three tenths open, seven closing), 190 Hz to 1.15 to 2.3 kHz, more resonance, the shut reese at three tenths, peak-matched to the steady wobble |
| Dubstep 3, a new answer | **Wobble answer** (`x_wobble_fm`): an FM voice speaks the figure's answers in a share of the eight-bar blocks (not tied to the second drop) |
| Grime 1, a dry front-loaded square | **Square articulation** (`x_square_art`): the stab, the held note, less crunch, and no body under the stabs off the downbeat |
| Grime 2, attack and recovery | Not built: the kick's duck is the same on all three bass strips |
| Grime 3, an eight-bar A/B | **Grime in A and B** (`x_grime_ab`), with Switch-up's phrase a B of the same A |
| Deep 140 | The **Deep space** Bass button (`feel_bass` 20); the echo throw is not built |
| Candidate presets | `dubstep wobble`, `grime hook`, `deep 140 space` |
| Steps 2 and 3 | Not built |
