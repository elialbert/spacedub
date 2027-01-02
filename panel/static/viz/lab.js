// The Lab: every dial of the Optical Desk's tuning drawer, written once
// (VISUALIZER_OPTICAL_DESK_V3_SPEC.md, section 5). The engine keeps their
// values (knobs.lab, one flat object, never replaced), the Desk reads them
// each frame, and the drawer (labui.js) is drawn from this list.
//
//   { k, label, g, min, max, def, tip }     a fader
//   { k, label, g, opts, def, tip }         a choice
//   ch: true                                a sound's channel: it has Solo and Mute beside it
//                                           (kept as k + '_s' and k + '_m', 0 or 1)
// The drawer's groups, in their order. What Eli has moved, or was made for him to try, is at the top; the
// ARCHIVE at the bottom, folded away, has every dial that has rested where it was first put since the day
// it was made (2027-01-02: "cleanup lab dials that don't need to / have never moved to the bottom under a
// collapsed archive section"). Nothing was taken out: a dial there works as it did, and Copy JSON, Reset
// and a kept value know nothing of groups. A dial he moves from there belongs above again.
export const LAB_GROUPS = [
  ['new', 'New: try these'],
  ['bars', 'The vocoder\'s bars'],
  ['colour', 'Colour'],
  ['hats', 'Wild hats'],
  ['kick', 'The kick\'s ring, and the snare'],
  ['motion', 'Liquid, grain & the desk\'s wander'],
  ['archive', 'Archive: never moved'],
];
// (Groups that open folded away.)
export const LAB_FOLDED = { archive: true };
export const HAT_MODES = ['prism', 'mercury', 'glass', 'shards', 'combo', 'off', 'auto'];
export const FLOW_TOPOS = ['drift', 'vortex', 'radial', 'cross', 'kaleido', 'thermal', 'spiral'];
export const FLOW_NAMES = { drift: 'Marbling drift', vortex: 'Twin vortex', radial: 'Radial upwelling', cross: 'Cross-tide', kaleido: 'Kaleido-fold', thermal: 'Thermal columns', spiral: 'Spiral shear' };
// (The twenty-four moods of viz/moods.js, MOODS, in its order.)
export const PALETTES = ['Saffron and indigo', 'Velvet dusk', 'Biolume reef', 'Copper lagoon', 'Rose and obsidian', 'Polar aurora', 'Moss and honey', 'Volcanic plum', 'Glacial apricot', 'Smoked emerald',
  'Twilight terracotta', 'Abyssal amethyst', 'Solar crimson', 'Midnight mint', 'Mercury violet', 'Ember and teal',
  'Chiaroscuro gold and ink', 'Iridescent petrol', 'Cinnabar and slate', 'Jade and bone', 'Cobalt and vermilion', 'Ultraviolet moss', 'Amber monochrome', 'Nocturne sapphire'];
// (The eight schools a plate is painted in: worlds/12_optical_desk.js, ARCH_ID and ARCHETYPES, in their order.)
export const SCHOOLS = ['horizon', 'eddy', 'braid', 'veils', 'cells', 'agate', 'cymatic', 'ebru'];
export const SCHOOL_NAMES = { auto: 'Auto (the track\'s own)', horizon: 'Stratified horizon', eddy: 'Tidal eddy', braid: 'Braided currents', veils: 'Layered veils', cells: 'Oil on glass', agate: 'Mineral agate', cymatic: 'Cymatic pools', ebru: 'Combed ebru' };
export const KICK_MODES = ['ring', 'bodies', 'both'];
export const KICK_NAMES = { ring: 'A ring inside the frame', bodies: 'In the bodies (as it was)', both: 'Both' };
export const HAT_NAMES = { prism: 'Prism cuts', mercury: 'Mercury ripples', glass: 'Stepped glass', shards: 'Chromatic shards', combo: 'Combo (prism + mercury)', off: 'Off', auto: 'Auto (the genre\'s own)' };

export const LAB = [
  // ---- new on 2027-01-02 (VISUALIZER_NEXT_STEPS.md): each is an experiment with a dial, and 0 or the first choice is as it was ----
  { k: 'plateSchool', label: 'Painting school', g: 'new', opts: ['auto', ...SCHOOLS], names: SCHOOL_NAMES, def: 'auto', tip: 'The medium the plate is painted in. Auto: the music and its genre lean it, the track deals it. The last four are new: oil pools, a cut agate, rings in water, combed marbling' },
  { k: 'genreChar', label: 'Genre character', g: 'new', min: 0, max: 2, def: 1, tip: 'Each family of music leans the Desk its own way under these dials: a deep slow ring and long trails for roots, half the ring on four to the floor, a nimble ring and a harder snare for jungle, the heaviest ring and lens for dubstep, hardly a ring and long mist for ambient; and it favours its own painting schools. 0: every preset the same, as it was. The readout says which family is up' },
  { k: 'arcAmt', label: 'Three-act arc', g: 'new', min: 0, max: 2, def: 1, tip: 'The track\'s material over its three acts: tight, dry and crisp; then wetter, the bodies more of a lens, the chords turning the colour further; then nearer, an oil-slick along the seams, more light and shade. 0: the same from the first bar to the last' },
  { k: 'dayNight', label: 'Station day and night', g: 'new', min: 0, max: 2, def: 1, tip: 'With The Station on: its day is lighter and a little golden, its night deeper, cooler in the shadows and richer. 0: the hour does not reach the colours' },
  { k: 'foldSym', label: 'Fold symmetry', g: 'new', opts: ['auto', 'mirror', 'three', 'six'], names: { auto: 'Auto (the section\'s own)', mirror: 'Mirror (as it was)', three: 'Three-fold rosette', six: 'Six-fold rosette' }, def: 'auto', tip: 'What the kaleido fold is when it comes (the Kaleido fold dial, the kaleido topology, a loud return): a soft mirror, or a rosette of three or six with no pinch at its middle' },
  { k: 'caustics', label: 'Caustics', g: 'new', min: 0, max: 2.5, def: 1, tip: 'Where the liquid\'s surface gathers what is seen through it (the crests of the swells, the middle of a body), the colour is richer and a shade lighter, as light is gathered by moving water; where it spreads, deeper. Never a white light. 0: none' },
  { k: 'rimLight', label: 'Rim light', g: 'new', min: 0, max: 2.5, def: 1, tip: 'A second light from behind the bodies, all the time: the edge that faces away from the chord\'s light is cool and rich, the one that faces it warm. 0: the bodies are lit only by a stab' },
  { k: 'inkCraft', label: 'Ink craft', g: 'new', min: 0, max: 1.5, def: 1, tip: 'The wet\'s marks as a brush makes them: a snare a curved sweep, an echo\'s repeats crescents going inward, a note of the tune a quill\'s stroke; and a crisp wet kept as threads, not smudges. 0: round dots, as it was' },
  { k: 'glassPiece', label: 'Drifting glass', g: 'new', min: 0, max: 1.3, def: 1, tip: 'In about one section in three, one soft piece of glass drifts over the plate: a wide band that draws out what is behind it, or a round magnifier. It lies flat when the vocoder\'s bars, the iris, the tide or a fold is up. 0: never' },
  { k: 'surface', label: 'Surface', g: 'new', opts: ['glass', 'litho', 'fluted'], names: { glass: 'Liquid glass (as it was)', litho: 'Wet lithograph', fluted: 'Fluted lens' }, def: 'glass', tip: 'What it is all seen through. Wet lithograph: paper\'s tooth, and pigment pooled along every seam; nothing blurred. Fluted lens: upright ribs of glass, deeper with the passage\'s energy' },
  { k: 'react', label: 'New reactions', g: 'new', min: 0, max: 1.5, def: 1, tip: 'What the picture newly answers: the mix between tracks and its tease, a breakdown\'s three flavours, half-time\'s weight, a fakeout, the ghost throw, the recede, the tape brake, the intro unfolding, a hand on the sweep, the pump, a break\'s slits, the hand drums\' dimples, swing, and the tune drawing the stylus. 0: as it was' },
  // ---- optics, clarity and fog: the cure for the white bloom ----
  { k: 'bloomAmt', label: 'Bloom amount', g: 'archive', min: 0, max: 1.5, def: 0.22, tip: 'The glow laid over the picture (0: none)' },
  { k: 'bloomKnee', label: 'Bloom knee', g: 'archive', min: 0.1, max: 2, def: 0.85, tip: 'How bright a place must be before it glows' },
  { k: 'wetMix', label: 'Wet return', g: 'archive', min: 0, max: 1.5, def: 0.75, tip: 'How much of the wet (echoes, inks, trails) is seen' },
  { k: 'wetDiff', label: 'Wet blur', g: 'archive', min: 0, max: 0.5, def: 0.015, tip: 'How far the wet spreads each step (0: crisp marbling)' },
  { k: 'wetDecay', label: 'Wet trail life', g: 'archive', min: 0.2, max: 3.5, def: 1.1, tip: 'How long the wet stays' },
  { k: 'wetBlend', label: 'Wet blend', g: 'archive', opts: ['dye', 'screen', 'add'], def: 'dye', tip: 'Dye stains the liquid; screen and add lay light on it (add is how it was)' },
  { k: 'contrast', label: 'Contrast', g: 'archive', min: 0.6, max: 1.8, def: 1.15, tip: 'Punch in the middle tones, depth in the shadows' },
  { k: 'chroma', label: 'Saturation', g: 'archive', min: 0.5, max: 2, def: 1.25, tip: 'How rich the colour is' },
  { k: 'plateSharp', label: 'Crispness', g: 'archive', min: 0, max: 1, def: 1, tip: 'How sharp the painting is read (1: as sharp as it was painted)' },
  { k: 'grain', label: 'Mineral grain', g: 'motion', min: 0, max: 2, def: 2, tip: 'The pigment\'s sediment' },
  // ---- the vocoder's bars (Eli, 2027-01-02: "they're good but i'd love to play with them in the lab a bit"); at rest they are as they were ----
  { k: 'barsAmt', label: 'Bars strength', g: 'bars', min: 0, max: 2, def: 1, tip: 'How much of a bar there is at all (0: the vocoder stands none up)' },
  { k: 'barsCount', label: 'Bars across', g: 'bars', min: 3, max: 24, def: 8, tip: 'How many bars across the frame. There are eight bands: more bars than that share them, fewer skip some' },
  { k: 'barsWidth', label: 'Bar width', g: 'bars', min: 0.25, max: 3, def: 1, tip: 'How wide each bar is in its place: thin rods of glass, or slabs that touch' },
  { k: 'barsHeight', label: 'Bar height', g: 'bars', min: 0.2, max: 2, def: 1, tip: 'How tall a bar stands for how loud its band is' },
  { k: 'barsSoft', label: 'Bar ends', g: 'bars', min: 0.02, max: 0.8, def: 0.2, tip: 'How softly a bar ends, top and bottom (low: cut off; high: it fades away)' },
  { k: 'barsBend', label: 'Bar refraction', g: 'bars', min: 0, max: 0.5, def: 0.13, tip: 'How far a bar bends the painting behind it' },
  { k: 'barsHue', label: 'Bar colour turn', g: 'bars', min: -3.14, max: 3.14, def: 1.5, tip: 'How far round the wheel the painting is turned inside a bar (0: only bent, its own colour)' },
  { k: 'barsRim', label: 'Bar rim shade', g: 'bars', min: 0, max: 0.6, def: 0.22, tip: 'How dark a bar\'s two edges are' },
  { k: 'barsSway', label: 'Bar sway', g: 'bars', min: 0, max: 0.6, def: 0.1, tip: 'How far the bars lean and sway up their length (0: dead upright and still)' },
  { k: 'barsDrift', label: 'Bar walk', g: 'bars', min: -2, max: 2, def: 0, tip: 'The bars walking across the frame, bars a second, either way (0: each stays over its band)' },
  // ---- colour ----
  { k: 'palette', label: 'Palette', g: 'colour', opts: ['auto', ...PALETTES.map((_, i) => String(i))], names: Object.assign({ auto: 'Auto (the track\'s own)' }, Object.fromEntries(PALETTES.map((n, i) => [String(i), n]))), def: 'auto', tip: 'The five tones the plate is painted in. Auto: the genre leans it, the track deals it, the key turns it' },
  { k: 'counterColour', label: 'Counter colour', g: 'colour', min: 0, max: 1.5, def: 1, tip: 'How rich the palette\'s colours far round the wheel from its wash are (0: one colour and its neutrals; 1: the mood as it was mixed)' },
  { k: 'cleanMix', label: 'Clean seams', g: 'colour', min: 0, max: 1, def: 0.82, tip: 'Where two washes from opposite sides of the wheel meet. 0: they mix through olive and khaki over a wide band. 1: they meet in a narrow, darker seam of pigment' },
  { k: 'wetHue', label: 'Wet in the plate\'s hue', g: 'colour', min: 0, max: 1, def: 1, tip: 'An ink of one hue over a plate of another makes a third (orange over green: olive). 0: the wet keeps its inks\' own colours. 1: it stains in the colour already there, only richer' },
  { k: 'hueTurn', label: 'Sounds turn the colour', g: 'colour', min: 0, max: 2, def: 2, tip: 'How far a body\'s note, the chord\'s split and the kick\'s ring turn colours away from the palette (the hats have their own: Hat prism split)' },
  { k: 'actDrift', label: 'Mood drift', g: 'colour', min: 0, max: 1, def: 0.75, tip: 'How far the track\'s second and third moods carry the colours from the first' },
  // ---- the hats ----
  { k: 'hatMode', label: 'Hat style', g: 'hats', opts: HAT_MODES, names: HAT_NAMES, def: 'mercury', tip: 'What a hat does to the picture' },
  { k: 'hatGain', label: 'Hat punch', g: 'hats', min: 0, max: 2.5, def: 0.62, tip: 'How much a hat is seen at all' },
  { k: 'hatWarp', label: 'Hat refraction', g: 'hats', min: 0, max: 2.5, def: 0.6, tip: 'How far a cut or a ripple bends the painting' },
  { k: 'hatChroma', label: 'Hat prism split', g: 'hats', min: 0, max: 2.5, def: 0.7, tip: 'The spectrum in a cut, the turned colour in a ripple' },
  { k: 'hatSpread', label: 'Hat scale', g: 'hats', min: 0.4, max: 2, def: 0.65, tip: 'How wide and how far a cut or a ripple reaches' },
  { k: 'hatShiver', label: 'Surface step', g: 'hats', min: 0, max: 2.5, def: 0.46, tip: 'The whole surface shivering a step with each hat' },
  { k: 'hatOpen', label: 'Open hat drama', g: 'hats', min: 0.5, max: 2.5, def: 1.53, tip: 'How much more an open hat is than a closed one' },
  // ---- the kick ----
  { k: 'kickMode', label: 'Kick', g: 'archive', opts: KICK_MODES, names: KICK_NAMES, def: 'ring', tip: 'Where the kick is seen: a ring round the frame that pushes the liquid in, every body heaving as it did, or both' },
  { k: 'kickRing', label: 'Ring depth', g: 'kick', min: 0, max: 2.5, def: 0.84, tip: 'How hard the ring bends and turns the painting' },
  { k: 'kickPush', label: 'Ring push', g: 'kick', min: 0, max: 2.5, def: 1.06, tip: 'How far a kick pushes the liquid, the wet and the bodies in from the frame' },
  { k: 'kickInset', label: 'Ring inset', g: 'kick', min: 0, max: 1, def: 0.4, tip: 'How far inside the frame the ring stands' },
  { k: 'snarePunch', label: 'Snare punch', g: 'kick', min: 0, max: 2.5, def: 1.5, tip: 'How hard a snare jolts the bodies and lurches the relief to its side (0: only its shear, as it was)' },
  // ---- the liquid ----
  { k: 'flowTopo', label: 'Flow topology', g: 'motion', opts: ['auto', ...FLOW_TOPOS], names: Object.assign({ auto: 'Auto (each section its own)' }, FLOW_NAMES), def: 'auto', tip: 'How the liquid runs' },
  { k: 'idleFlow', label: 'Idle drift', g: 'archive', min: 0, max: 2, def: 0.45, tip: 'How fast the liquid moves when nothing plays' },
  { k: 'melFlow', label: 'Melody speed', g: 'archive', min: 0, max: 3, def: 1.5, tip: 'How much the tune and the chords hurry it' },
  { k: 'curlAmt', label: 'Marbling curl', g: 'archive', min: 0, max: 2.5, def: 1.15, tip: 'The currents and the fine filaments folded into them' },
  { k: 'bodyVis', label: 'Body contrast', g: 'archive', min: 0, max: 2.5, def: 1.2, tip: 'How plainly the six bodies are seen' },
  { k: 'bodyLens', label: 'Body lens', g: 'archive', min: 0, max: 2.5, def: 1.2, tip: 'How far a body bends the painting under it' },
  { k: 'shoveAmt', label: 'Hit shoves', g: 'archive', min: 0, max: 2.5, def: 1.2, tip: 'How far a drum or a chord throws the bodies' },
  { k: 'kaleido', label: 'Kaleido fold', g: 'motion', min: 0, max: 1, def: 0, tip: 'A soft mirror across the picture (the kaleido topology folds it by itself)' },
  { k: 'sectionJump', label: 'Section morph', g: 'archive', min: 0, max: 2, def: 1, tip: 'How much each eight bars moves the view and changes the flow' },
  // ---- the sounds ----
  { k: 'chBass', label: 'Bass + sub', g: 'archive', ch: true },
  { k: 'chKick', label: 'Kick', g: 'archive', ch: true },
  { k: 'chSnare', label: 'Snare + clap', g: 'archive', ch: true },
  { k: 'chHat', label: 'Hats + air', g: 'archive', ch: true },
  { k: 'chStab', label: 'Chord stab', g: 'archive', ch: true },
  { k: 'chSkank', label: 'Chord skank', g: 'archive', ch: true },
  { k: 'chOrgan', label: 'Organ', g: 'archive', ch: true },
  { k: 'chVis', label: 'Visitors + leads', g: 'archive', ch: true },
  { k: 'chEcho', label: 'Echo + runaway', g: 'archive', ch: true },
  { k: 'chFx', label: 'Spring, chorus, ring, tunnel, sweep', g: 'archive', ch: true },
  { k: 'pitchAmt', label: 'Pitch \u2192 place + hue', g: 'archive', min: 0, max: 2.5, def: 1, tip: 'How far a note moves its body and turns its colour' },
  { k: 'chordColor', label: 'Chord colour + mood drift', g: 'archive', min: 0, max: 2.5, def: 1, tip: 'The two washes turned apart by each chord, and the three moods of the track' },
  { k: 'solarize', label: 'Acid / growl oil-slick', g: 'archive', min: 0, max: 2.5, def: 1, tip: 'The soap-film colour along the folds' },
  { k: 'wanderFollow', label: 'Wander follow', g: 'motion', min: 0, max: 2, def: 2, tip: 'How far the desk\'s wandering dials (Crunchier, Squelch, Reese movement, Machine drums and the rest) move the Lab\'s: more grit is more grain, more squelch more oil and curl. 0: the Lab\'s dials stay where they are put' },
  { k: 'fftDrive', label: 'Live analyser drive', g: 'archive', min: 0, max: 2.5, def: 1, tip: 'How much the sound as heard (60 a second) moves it' },
];
for (const d of LAB) if (d.ch) { d.min = 0; d.max = 2.5; d.def = 1; }
export const LAB_BY = Object.fromEntries(LAB.map(d => [d.k, d]));
export const LAB_CHANNELS = LAB.filter(d => d.ch).map(d => d.k);

export function labDefaults(into) {
  const o = into || {};
  for (const d of LAB) { o[d.k] = d.def; if (d.ch) { o[d.k + '_s'] = 0; o[d.k + '_m'] = 0; } }
  return o;
}
// A value as the Lab may hold it, or undefined where it may not.
export function labClean(k, v) {
  if (/_[sm]$/.test(k) && LAB_BY[k.slice(0, -2)] && LAB_BY[k.slice(0, -2)].ch) return +v ? 1 : 0;
  const d = LAB_BY[k];
  if (!d) return undefined;
  if (d.opts) return d.opts.includes(String(v)) ? String(v) : undefined;
  v = +v;
  return isFinite(v) ? Math.max(d.min, Math.min(d.max, v)) : undefined;
}
// Only what differs from the resting values (for Copy JSON and for keeping).
export function labChanged(lab) {
  const o = {};
  for (const d of LAB) {
    if (d.opts ? lab[d.k] !== d.def : Math.abs(lab[d.k] - d.def) > 1e-6) o[d.k] = d.opts ? lab[d.k] : Math.round(lab[d.k] * 1000) / 1000;
    if (d.ch) { if (lab[d.k + '_s']) o[d.k + '_s'] = 1; if (lab[d.k + '_m']) o[d.k + '_m'] = 1; }
  }
  return o;
}
