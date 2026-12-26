# spacedub — brief

Two parts. [Part 1](#part-1--the-original-brief) is the original exchange,
copied in on 2026-12-26. [Part 2](#part-2--critique-and-colour) is Claude's
critique and additions from the same day.

---

## Part 1 — the original brief

### The ask (Eli)

> help me brainstorm a music idea? basically. "space dub generator". a very
> specific, opinionated sound inspired exactly by neuromancer — in the book it
> never stops playing. so it's algorithmically generated.
>
> i think getting all the sounds right is the hardest part. and i also want the
> sounds to be generated, not just samples. i think.
>
> question: this will be playing from linux. worth doing in a lower level than
> js, for better sound generation abilities?

### The reply (ChatGPT)

I love this idea. Especially if you approach it less as an infinite song
generator and more as a continuously operating dub machine that happens to
produce music.

I imagine the sound as:

- Enormous, warm, almost architectural sub-bass.
- Sparse, syncopated percussion.
- Heavily processed metallic and electronic textures.
- Self-modulating tape delays and cavernous reverbs.
- Occasional fragments of melody that emerge, repeat, mutate and disappear.
- A persistent rhythmic pocket, even as everything else changes.
- No obvious beginning, ending, or point at which a loop resets.
- Something that sounds like it's been playing in a space station bar for 40 years.

#### Tech stack: separate synthesis from composition

I would go lower-level than JS for the actual sound synthesis, but I wouldn't
write the DSP engine yourself in C++ or Rust. There's a fantastic open-source
project almost tailor-made for this: SuperCollider.

It has a native C++ real-time synthesis server (scsynth), with hundreds of
composable DSP primitives. You can control it from any language over OSC,
including JavaScript and Python. It runs on Linux without needing a browser.

| Technology | My take |
| --- | --- |
| JS / Web Audio | Capable, but not my first choice for a headless Linux installation. |
| SuperCollider | Almost perfect for this project. |
| Faust | Excellent for building custom DSP algorithms. |
| C++ / Rust | Unnecessary complexity unless developing novel synthesis techniques. |

There isn't an inherent sound quality advantage to a lower-level language. The
advantage is precise timing, predictable real-time performance and access to
sophisticated DSP primitives.

#### The sound design

I completely agree that this is the hardest part. I'd handcraft a very limited
palette of procedurally synthesized instruments.

| Instrument | Synthesis approach |
| --- | --- |
| Sub-bass | Sine and softly saturated triangle oscillators, subtle pitch drift |
| Kick | Pitch-swept sine with a short transient |
| Snare | Filtered noise and resonant oscillators |
| Hi-hat | Inharmonic metallic oscillators and noise |
| Dub chord | Detuned oscillators, resonant low-pass filter, short envelope |
| Alien textures | FM synthesis, resonators, slow granular modulation of synthetic sounds |
| Atmospheric drone | Additive synthesis with independently evolving harmonics |
| Tape echo | Feedback delay with filtering, saturation, wow and flutter |
| Spring reverb | Dispersive delays and resonant networks |

All of this can be done without a single recorded sample.

I'd actually embrace the limitation. You want the machine to have a
recognizable sonic identity rather than an unlimited repertoire.

#### The generative philosophy

I would design it to imitate the behavior of a dub producer operating a mixing
desk, rather than a composer writing songs.

Have several processes running on very different timescales:

| Timescale | What moves |
| --- | --- |
| Milliseconds | Oscillation, distortion, filter movement |
| Seconds | Groove, bass notes, percussion |
| Minutes | Instrument entrances, echo throws, breakdowns |
| Tens of minutes | Harmonic shifts, density, tempo drift |
| Hours | The overall atmospheric character |

The crucial thing is statefulness rather than randomness. Musical ideas should
persist long enough to become familiar. The rhythm should feel intentional.
Deviations from a pattern should feel meaningful precisely because there is an
established pattern.

I'd have slowly evolving global variables:

- Energy
- Darkness
- Rhythmic complexity
- Spaciousness
- Harmonic tension
- Bass dominance
- Psychedelic intensity

These influence the behavior of every instrument, in correlated ways.

#### How I'd prototype it

Don't build the generative composition engine yet.

1. Build a single synthesized bass instrument that sounds absolutely fantastic.
2. Build three percussion instruments.
3. Build a really characterful feedback delay and reverb.
4. Hardcode one eight-bar groove.
5. Make it play for 30 minutes, with algorithmic manipulation of the mixing desk alone.

If that is genuinely pleasurable to listen to for half an hour, you've solved
the most important problem.

Given your taste for bass-heavy ambient dub and Ghost Dubs, I'd bias it heavily
toward deep, physical bass, negative space and interesting decay tails, rather
than conventional sci-fi synthesizer arpeggios.

The artistic goal I'd set is that someone could listen for three hours and
never be able to tell whether it was an algorithm or a particularly zoned-out
human dub producer.

---

## Part 2 — critique and colour

### Verdict

The brief has one very good idea, one correct tech call, and a sound-design
section that would produce competent dub techno rather than dub.

- **Keep:** "imitate a dub producer at a desk, not a composer", and "prove the
  desk on one hardcoded groove before building any composition engine".
- **Fix:** it never gives the desk anything to subtract from, it lists
  instruments when the sound lives in the effects and the mix bus, and its
  seven drifting mood variables are a recipe for screensaver music.

### 1. It skipped the book

The reply's image is "a space station bar". In *Neuromancer* the dub belongs to
Zion, the Rastafarian orbital colony, and it pulses through the whole cluster
without stopping. Gibson describes it (quoting from memory, worth checking
against the text) as "a sensuous mosaic cooked from vast libraries of
digitalized pop", and Molly calls it worship and a sense of community.

That changes the brief in three ways.

- **It is devotional, not ambient.** The reference point is a sound system
  that never powers down, not background music for a lounge. That argues for
  weight, patience and repetition over "alien textures".
- **It is reggae.** The reply never mentions an offbeat skank, an organ
  bubble, a one-drop, a melodica or a horn line. Take those away and what is
  left is Basic Channel. That may be what you want, given Ghost Dubs, but it
  should be a decision. See [Decisions](#decisions-2026-12-26).
- **In the fiction it is made of samples.** "Cooked from libraries of
  digitalized pop" is the opposite of pure synthesis. The way to honour both
  the book and your "generated, not samples" instinct is in the next section.

### 2. Dub is a version of something

The best line in the brief is the desk idea, but it stops short. A dub is a
remix by subtraction. Tubby had a finished four-track of a full band and made
the dub by muting most of it.

So the machine should have two layers.

- **The riddim.** A complete, fairly dense synthesized band that plays all the
  time internally: bass, drums, skank, organ bubble, a lead hook, a horn-ish
  counter-line. Most of it you never hear clean.
- **The desk.** The thing that mutes, sends, filters and rides feedback. What
  reaches the speakers is whatever the desk lets through.

This is how the generated source stands in for Gibson's "libraries of pop":
the machine cooks its own pop and then dubs it. It also delivers "fragments of
melody emerge and disappear" for free, because the melody was always there and
the desk only opened the fader for two bars.

It means the hardcoded prototype groove needs to be a full riddim, not bass
plus three drums. With only four parts the desk has nothing to take away.

### 3. The sound is in the effects and the bus

The instrument table is a reasonable synth-drum starter list. Almost none of
the character of dub is in it.

**The echo is the lead instrument.** What matters:

- It is a send, not an insert. An echo throw is the send opening for one snare
  hit and closing again.
- The feedback path has a filter and saturation in it, and feedback is ridden
  past unity so it self-oscillates until something pulls it back.
- Delay time is moved while sound is in the loop, which smears the pitch.
- Delay time sits at a dotted eighth or three sixteenths against the tempo.
- The noise floor (hiss, hum) feeds the loop. That is much of why real tape
  echo sounds alive and a clean digital delay does not.

**The desk gestures the table omits:** the swept high-pass filter (Tubby's big
knob), the spring tank being struck, a phaser on the hats, the siren, the
flying cymbal.

**The bus matters more than any single instrument.** Everything should go
through one shared desk: common saturation, bus compression, mono below about
100 Hz, one shared room. "A bass that sounds absolutely fantastic on its own"
is the wrong target. The target is a bass that sounds right through the desk
with the drums.

**The bass is a writing problem, not a timbre problem.** A dub bassline is the
melody of the track. Sine plus soft triangle is fine. What makes it work is
note length, rests, slides and where it sits against the kick. Two practical
points:

- Pick keys where the root lands around 41 to 55 Hz (E up to A). With the
  subwoofer (see [Decisions](#decisions-2026-12-26)) the fundamental is the
  point, so lower roots down to the mid 30s are worth trying.
- Keep some harmonics so the line still has definition above the sub, but
  they are seasoning now and not a substitute for the fundamental.
- Protect the driver and the headroom: a subsonic high-pass around 25 Hz, the
  kick and bass kept out of each other's way, and a limiter on the bus.

**Feel.** Nothing in the brief mentions tempo or timing. Around 65 to 75 BPM
felt in half time, a drummer who sits behind the beat, and velocity variation
are the difference between a riddim and a sequencer.

### 4. Gestures, not drifting moods

Seven slow global variables (energy, darkness, psychedelic intensity and so
on) overlap heavily and, left to wander, produce music where nothing ever
happens. Dub is the opposite. It is built from decisive events: the bass
vanishes for four bars and comes back.

What I would build instead:

- **Two or three latent variables at most.** Something like density and
  wetness, plus maybe tension.
- **A vocabulary of discrete gestures.** Drop the bass, drums only, throw the
  snare, run the echo away, sweep the high-pass, strike the spring. Each is
  bar-quantized, lands on phrase boundaries of 4, 8 or 16 bars, and has a
  cooldown.
- **Tension accounting.** Withholding the bass builds a debt, and bringing it
  back pays it. The scheduler should know how long it has been since the last
  payoff.
- **The riddim as the unit of long-form structure.** A riddim lives for 10 to
  20 minutes and gets versioned several times, the way a 7-inch has a version
  on the B-side. Then the selector changes the record: the old riddim is
  echoed out into a wash and the new drums come in under it. Old riddims can
  return hours later as recuts, which gives the hours timescale real memory
  instead of "atmospheric character".

### 5. Tech stack

SuperCollider is the right call, and "language level does not buy sound
quality" is the right answer to your question. Quality comes from the
algorithms: anti-aliased oscillators, oversampled saturation, a well-designed
feedback path. Some things the brief leaves out:

- **Start in one language.** The reply suggests driving scsynth from JS or
  Python over OSC. sclang's patterns and routines already do tight scheduling,
  and a second language adds a timing problem (you need timestamped bundles)
  for no early gain. Split later if the composition logic outgrows sclang.
- **Feedback has a block-size floor.** A feedback loop built from SC's
  LocalIn/LocalOut is delayed by one control block, 64 samples by default.
  That is irrelevant for an echo and a real limit for a spring model or
  anything needing tight feedback. Web Audio has the same issue at 128
  samples.
- **That is where Faust earns its place.** Write the tape echo and the spring
  in Faust, where single-sample feedback is natural, and compile them to SC
  UGens. Everything else stays in plain SC.
- **Check existing plugin packs first.** sc3-plugins and the PortedPlugins
  collection (I believe the latter has a tape model and analog-style drum
  ports) may cover a good part of the palette. Verify before writing DSP.
- **Linux plumbing.** scsynth wants JACK, which PipeWire provides on a modern
  desktop. sclang has historically needed Qt even headless; running it with an
  offscreen Qt platform or a no-Qt build is a known wrinkle to sort out on day
  one.
- **Non-realtime rendering.** scsynth can render to a file faster than real
  time. A 30-minute test becomes a file you can skim, compare against a
  reference and look at as a spectrogram, instead of a 30-minute wait.

### 6. The prototype plan

The plan's shape is right. Amendments:

1. **Build the echo and spring first, not the bass.** They are the sound.
2. **Tune them on a real record.** Running an actual reggae track through
   your desk is the fastest way to hear whether the effects are right. This is
   development scaffolding and does not compromise "no samples" in the output.
3. **Hardcode a full riddim** (see section 2), then do the 30-minute
   desk-only test.
4. **A/B against references at matched loudness** from the first day.

On the stated goal: "nobody can tell if it's an algorithm or a human" is hard
to test and slightly beside the point. "Would I leave it on all day" is the
real bar, and it is one you can check weekly.

One limit to be plain about: I can write SynthDefs and analyse renders for
spectrum, loudness and timing, but I cannot hear them. Your ears are the only
judge of whether the bass is right.

### 7. Ideas the brief did not have

- **Music as a function of the clock.** Make the composition layer
  deterministic from wall-clock time and a seed. Then the machine has in
  effect been playing since some epoch, and starting it up joins the
  broadcast where it would have been. That is the most literal reading of "it
  never stops playing". The audio tails will differ between runs, but the
  riddim, the bar and the desk state would not.
- **A station, not an app.** Stream it over Icecast from the homelab so every
  room and phone hears the same moment.
- **Voices.** Gibson's dub is cooked from pop, so it has singers in it. A
  formant-synthesized voice, wordless and mostly drowned in echo, would keep
  the no-samples rule and add the human trace that pure synth dub lacks.
- **Room tone.** A constant low bed (hum, air handling, a distant structural
  creak) under everything, feeding the echo loop. It places the music in
  Zion, and it gives the desk something to echo when the band is muted.
- **Time of day.** If it runs off the clock anyway, let the hours variable be
  the actual hour: heavier and sparser at night.

### Reference listening

- **Scientist, *Scientist Meets the Space Invaders* (1981)** and **Creation
  Rebel, *Starship Africa* (1980).** Literal space dub, both from just before
  the book.
- **King Tubby** and **Lee Perry's Black Ark** output (*Super Ape*). The desk
  as instrument, and the dirt.
- **Rhythm & Sound, Basic Channel.** The other end of the axis.
- **Ghost Dubs, *Damaged*; The Bug.** The weight you already like.

### Decisions (2026-12-26)

Eli's answers to the four questions this section first asked.

1. **The axis: closer to Rhythm & Sound than to Tubby.** Start from the
   suggested hybrid, which is roots structure (full riddim, skank, one-drop)
   at Ghost Dubs weight and tempo, and expect to lean it further toward
   Rhythm & Sound after listening. In practice that means a sparser, more
   machine-steady drummer, the chord stab given equal standing with the
   skank, and long tails.
2. **Playback: a very large subwoofer on the desktop, to be pushed hard.**
   The bass is designed around real fundamentals. The harmonics-first
   approach for small speakers is dropped.
3. **Voices: yes.** They are part of the sound.
4. **Samples: flexible.** The all-generated system is preferred for its
   elegance, but it is not a rule. Real reggae records are welcome as input.
   Generated stays the default, and the first use of real records is tuning
   the echo and spring.

Section 1's "should be a decision" and section 6's note on scaffolding are
settled by items 1 and 4.
