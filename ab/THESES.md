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

## Results

None yet: the first queue went up on 2026-12-30.
