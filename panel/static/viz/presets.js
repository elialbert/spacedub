// The one world, and a signature for every preset: its genre, three
// colours (the room, the light, the accent) and a few numbers. The colours
// are VISUALIZER_SPEC.md's tables.
//
// The Optical Desk (worlds/12_optical_desk.js, VISUALIZER_OPTICAL_DESK_V3_SPEC.md)
// is every preset's world: a plate painted from the track, and a desk of
// one transformation a channel. There were eleven before it (the worlds of
// solid things, the Wells, Flow and its nine scenes), and they went on
// 2027-01-02 (Eli, of the Desk: "the one"). A preset's `world` below is
// the name of the world it had then, and is its GENRE now: it leans the
// moods a plate is painted in (moods.js).
const DESK = { id: 'optical_desk', name: 'Optical Desk', genre: 'All', load: () => import('./worlds/12_optical_desk.js') };
export const WORLDS = [DESK];
export const worldById = () => DESK;
// preset: [genre, room, light, accent, { numbers }]
//   fog 0..1 (how thick), pace (the glide against the tempo), scale (how
//   big the place is), bloom, grain, and a `twist`.
const S = (world, bg, primary, accent, x) => Object.assign({ world, bg, primary, accent, fog: 0.5, pace: 1, scale: 1, bloom: 1, grain: 0.3, twist: '' }, x || {});
// THE DESK'S CHARACTER, by the family of the music (VISUALIZER_NEXT_STEPS.md, 5.1; Eli, 2027-01-01:
// "whether the ring should be half that for some kinds of music, and whether a preset should have its own
// Lab values one day"). A family is a quiet lean UNDER the Lab's dials, never in place of them: `m` is what
// each of the Lab's dials is multiplied by (so his hand is still the whole of the range, and Reset is
// still Reset), `schools` the painting schools it favours (worlds/12_optical_desk.js, ARCH_ID: 0 horizon,
// 1 eddy, 2 braid, 3 veils, 4 oil on glass, 5 agate, 6 cymatic, 7 ebru), `hat` the hats' style where the
// Lab's is left to the genre, and `x` a few things with no dial (lift: the bodies float higher; stab: the
// raking light; mist: the wet spreads). The Lab's Genre character says how much of it there is.
export const FAMILIES = {
  roots: { name: 'Roots dub', schools: [0, 7, 5], hat: 'mercury', m: { kickRing: 1, wetDecay: 1.25, grain: 1.12, hatWarp: 0.85 }, x: {} },
  dancehall: { name: 'Dancehall', schools: [7, 2, 0], hat: 'combo', m: { kickRing: 0.85, snarePunch: 1.15, shoveAmt: 1.12 }, x: {} },
  deep: { name: 'Deep dub and dub techno', schools: [5, 1, 3], hat: 'mercury', m: { kickRing: 0.75, curlAmt: 1.15, contrast: 1.05 }, x: { stab: 1.3 } },
  house: { name: 'House and garage', schools: [6, 3], hat: 'combo', m: { kickRing: 0.6, chordColor: 1.25, hatOpen: 1.2 }, x: { lift: 0.12 } },
  techno: { name: 'Techno, electro and acid', schools: [4, 5], hat: 'prism', m: { kickRing: 0.75, curlAmt: 1.15, solarize: 1.3, contrast: 1.07, hatChroma: 1.15 }, x: {} },
  psy: { name: 'Psytrance', schools: [4, 6, 2], hat: 'combo', m: { kickRing: 0.6, curlAmt: 1.2, solarize: 1.3, chordColor: 1.2 }, x: { fold: 0.25 } },
  jungle: { name: 'Jungle and drum & bass', schools: [2, 7], hat: 'prism', m: { kickRing: 0.55, snarePunch: 1.25, wetDecay: 0.8, shoveAmt: 1.15 }, x: {} },
  dubstep: { name: 'Dubstep, grime and half-time', schools: [4, 1], hat: 'combo', m: { kickRing: 1.15, bodyLens: 1.3, bodyVis: 1.1, contrast: 1.08 }, x: { stab: 1.2 } },
  downtempo: { name: 'Downtempo', schools: [0, 6, 5], hat: 'mercury', m: { kickRing: 0.8, wetDecay: 1.3, idleFlow: 0.85 }, x: { mist: 0.04 } },
  ambient: { name: 'Ambient and beatless', schools: [6, 0], hat: 'mercury', m: { kickRing: 0.25, wetDecay: 1.5, idleFlow: 0.75, hatGain: 0.8, shoveAmt: 0.8 }, x: { mist: 0.08, lift: 0.06 } },
  lab: { name: 'Playgrounds', schools: [4, 6, 5], hat: 'combo', m: { kickRing: 0.8, solarize: 1.2, curlAmt: 1.1 }, x: {} },
};
// A preset's `twist` (a word kept from the worlds before the Desk, unused since): a whisper of its own
// on top of the family, in the same terms.
export const TWISTS = {
  flutter: { m: { hatShiver: 1.3 } }, rings: { x: { rings: 0.1 } }, prism: { m: { hatChroma: 1.3 } }, mercury: { m: { solarize: 1.3, hatWarp: 1.15 } },
  tunnel: { x: { tunnel: 0.07 } }, iris: { x: { fold: 0.2 } }, symmetry: { x: { fold: 0.3 } }, bauhaus: { m: { contrast: 1.07, grain: 0.8 } }, hollow: { m: { bodyVis: 0.85 } },
  heave: { m: { kickPush: 1.2 } }, sparse: { m: { idleFlow: 0.8 } }, wobble: { m: { bodyLens: 1.2 } }, mech: { m: { hatShiver: 1.2 } }, snap: { m: { snarePunch: 1.15 } },
  stepped: { m: { hatShiver: 1.25 } }, skip: { m: { shoveAmt: 1.2 } }, cascade: { x: { lift: 0.08 } }, klein: { x: { fold: 0.3 } }, gyroid: { m: { curlAmt: 1.15 } }, low: { x: { lift: -0.08 } }, high: { x: { lift: 0.1 } },
};
const FAMILY_OF = { tape_cathedral: 'roots', zion_orbital: 'deep', abyssal_biolume: 'downtempo', chromatic_pavilion: 'house', ferrofluid_monolith: 'techno', hyperbolic_mycelium: 'psy',
  kinetic_wireframe_city: 'jungle', gravity_well: 'dubstep', solar_sound_system: 'dancehall', anechoic_lab: 'lab' };
// (The few presets whose family is not their genre's.)
const FAMILY_BY_NAME = { 'ambient dub': 'ambient', 'alien drift': 'ambient', 'halftime': 'dubstep', 'psydub': 'psy', 'zion choir': 'ambient', 'acid throat': 'techno', 'acid warehouse': 'techno',
  'iron tunnel': 'deep', 'berlin ghost': 'deep', 'gnawa sub': 'roots', 'eski grime v2': 'dubstep', 'dub disco': 'house', 'jungle dub': 'jungle' };
// The family of a signature, as one object: the family's own, with the twist's laid over it.
const famCache = {};
export function familyOf(sig, name, desk) {
  const d = desk || {};
  const id = d.x_beatless > 0.5 ? 'ambient' : FAMILY_BY_NAME[name] || FAMILY_OF[sig.world] || 'deep', key = id + '|' + (sig.twist || '');
  if (famCache[key]) return famCache[key];
  const f = FAMILIES[id], t = TWISTS[sig.twist] || {}, m = Object.assign({}, f.m), x = Object.assign({}, f.x);
  for (const k in t.m || {}) m[k] = (m[k] || 1) * t.m[k];
  for (const k in t.x || {}) x[k] = (x[k] || 0) + t.x[k];
  return famCache[key] = { id, name: f.name, schools: f.schools, hat: f.hat, m, x };
}
const T = 'tape_cathedral', Z = 'zion_orbital', A = 'abyssal_biolume', C = 'chromatic_pavilion', F = 'ferrofluid_monolith',
  M = 'hyperbolic_mycelium', K = 'kinetic_wireframe_city', G = 'gravity_well', SS = 'solar_sound_system', L = 'anechoic_lab';
export const SIGNATURES = {
  // Roots dub
  'dub plate': S(T, '#070605', '#e89b3c', '#38b87c'),
  'black ark': S(T, '#0b0705', '#d96b27', '#a8382b', { fog: 0.8, grain: 0.8, twist: 'flutter' }),
  'nyabinghi': S(T, '#0a0806', '#e6b347', '#9e2a2b', { pace: 0.7, twist: 'rings' }),
  'on-u live': S(T, '#07090b', '#dfe8e2', '#f09a36', { fog: 0.35, twist: 'spot' }),
  'mc session': S(T, '#050505', '#d4a359', '#46c08a', { twist: 'column' }),
  'call and answer': S(T, '#050a0b', '#e8a23c', '#4fd1c5', { twist: 'split' }),
  'melodic': S(T, '#060812', '#f2c15a', '#5cd6b2', { scale: 1.15 }),
  'phrygian': S(T, '#0c050a', '#e07b39', '#c43347', { twist: 'low' }),
  'odd time': S(T, '#08090a', '#d87a4a', '#b9d86a', { twist: 'odd' }),
  'plain': S(T, '#080a09', '#c8d6cc', '#6bc29a', { bloom: 0.6, fog: 0.3 }),
  'bare': S(T, '#040505', '#bfb8a8', '#8c6d46', { bloom: 0.7, twist: 'sparse' }),
  'lovers rock': S(T, '#0f060a', '#e88ca5', '#f2b880', { bloom: 1.3, pace: 0.8 }),
  'steppers': S(T, '#060809', '#f0a63a', '#5aa9f5', { twist: 'march' }),
  'digital dub': S(T, '#05090b', '#3ad6d0', '#7ae868', { grain: 0.15, twist: 'stepped' }),
  // Deep dub and dub techno
  'deep night': S(Z, '#03050a', '#4d7ea8', '#6ce5f0', { fog: 0.85, pace: 0.6, scale: 1.5 }),
  'ghost room': S(Z, '#07080a', '#b7c4cc', '#559e99', { fog: 0.75, twist: 'hollow' }),
  'space echo': S(Z, '#040609', '#e89c3e', '#49c6c0', { twist: 'arches' }),
  'zion orbit': S(Z, '#040708', '#34b878', '#e39a34', { twist: 'ribs' }),
  'tunnel dread': S(Z, '#030305', '#b84a32', '#8fa3b0', { scale: 0.7, fog: 0.7, twist: 'tunnel' }),
  'pressure': S(Z, '#050507', '#e85d2a', '#7b8894', { twist: 'heave' }),
  'berlin chord': S(Z, '#060709', '#c2ccd4', '#4f8fd6', { fog: 0.4, grain: 0.2, twist: 'bauhaus' }),
  'broken pole': S(Z, '#04070c', '#3d9be9', '#dcebf7', { twist: 'tilt' }),
  'biokinetics': S(Z, '#040908', '#46c08a', '#b89c52', { grain: 0.15, twist: 'symmetry' }),
  // Downtempo and ambient
  'trip hop': S(A, '#08050d', '#9d7cd8', '#e09850', { pace: 0.7, grain: 0.6 }),
  'hip hop': S(A, '#07080f', '#e6a94e', '#42b8a8', { pace: 0.85 }),
  'chill hip hop': S(A, '#09080c', '#e89c74', '#6ec49c', { bloom: 1.3, pace: 0.75 }),
  'psydub': S(A, '#030a0d', '#2ee8d8', '#b366ff', { twist: 'iris' }),
  'ambient dub': S(A, '#020508', '#2a6fb8', '#7ce8e0', { pace: 0.45, fog: 0.8, scale: 1.4 }),
  // House and garage
  'deep house': S(C, '#060710', '#e8964c', '#c95b7a', { pace: 0.85, bloom: 1.2 }),
  'piano house': S(C, '#050814', '#f5d27a', '#5ec8f2', { twist: 'cascade' }),
  'tech house': S(C, '#060708', '#8ae84c', '#e6f0ea', { grain: 0.2, twist: 'mech' }),
  'club 128': S(C, '#05060a', '#3d7eff', '#e84ca8', { scale: 1.3, twist: 'beams' }),
  'ukg bounce': S(C, '#07060d', '#46e8a0', '#9a66ff', { twist: 'skip' }),
  'minimal': S(C, '#08090a', '#dad6cc', '#8ab4c9', { bloom: 0.7, twist: 'sparse' }),
  'jazz techno': S(C, '#0a0706', '#dba24a', '#489e96', { fog: 0.65, twist: 'tilt' }),
  'dub disco': S(C, '#090512', '#e6e2f0', '#f06e5a', { twist: 'prism' }),
  'amapiano': S(C, '#0c0705', '#eb9234', '#3db87a', { twist: 'rings' }),
  // Techno
  'techno': S(F, '#030304', '#cfd8de', '#e03a32', { grain: 0.25 }),
  'dark rumble': S(F, '#020203', '#5e6670', '#c44420', { fog: 0.75, twist: 'heave' }),
  'acid warehouse': S(F, '#040706', '#b8f230', '#d8e6dc', { twist: 'mercury' }),
  'melodic techno': S(F, '#04060e', '#52b2ff', '#f09a4a', { scale: 1.2, twist: 'arches' }),
  'electro': S(F, '#050510', '#30e8e0', '#e8f4f8', { grain: 0.15, twist: 'snap' }),
  // Psytrance
  'darkpsy': S(M, '#030206', '#8f38ff', '#28e8c8', { pace: 1.3, twist: 'klein' }),
  'forest psy': S(M, '#030805', '#4ce87a', '#e89c30', { fog: 0.65, twist: 'gyroid' }),
  // Jungle and drum & bass
  'jungle dub': S(K, '#040706', '#f09a36', '#3cd48a', { fog: 0.65, grain: 0.5 }),
  'ragga jungle': S(K, '#070506', '#f5b832', '#e0443c', { pace: 1.3 }),
  'atmo dnb': S(K, '#040814', '#5ce0f5', '#c8dce8', { scale: 1.4, twist: 'high' }),
  'liquid': S(K, '#070614', '#f07aa8', '#f5c468', { bloom: 1.25 }),
  'techstep': S(K, '#040507', '#48e878', '#8fa0a8', { grain: 0.15, twist: 'mech' }),
  'halftime': S(K, '#050508', '#d86838', '#d6dfe6', { scale: 1.5, pace: 0.6 }),
  'footwork': S(K, '#030408', '#3a8cff', '#ff5277', { twist: 'skip' }),
  // Dubstep and grime
  'dubstep': S(G, '#030306', '#7b4ce8', '#dde6f0'),
  'deep 140': S(G, '#030506', '#389e9c', '#9ab0b5', { bloom: 0.7, twist: 'sparse' }),
  'grime': S(G, '#040508', '#7ae8ff', '#c8d4dc', { grain: 0.2, twist: 'arcs' }),
  'dubstep wobble': S(G, '#05020a', '#a84cff', '#66f052', { twist: 'wobble' }),
  'grime hook': S(G, '#05060e', '#4cd8ff', '#f0a63a', { twist: 'split' }),
  'deep 140 space': S(G, '#020408', '#4c6ee8', '#6ee8d8', { scale: 1.4, fog: 0.7 }),
  // Dancehall
  'dark dancehall': S(SS, '#080405', '#d83c2c', '#7a3ce8', { fog: 0.65 }),
  'dancehall': S(SS, '#0d0605', '#f5a630', '#e8487a', { bloom: 1.2 }),
  // Playgrounds
  'eski grime v2': S(L, '#03060a', '#52f0ff', '#e8f8ff', { grain: 0.15 }),
  'zion choir': S(L, '#06040c', '#f0c45a', '#a878ff', { bloom: 1.3, twist: 'rings' }),
  'iron tunnel': S(L, '#060505', '#b8c0c8', '#e06230', { scale: 0.75, twist: 'tunnel' }),
  'acid throat': S(L, '#040805', '#a8f532', '#e848a0', { twist: 'mercury' }),
  'berlin ghost': S(L, '#060709', '#cfd8dc', '#5898d4', { fog: 0.7, twist: 'hollow' }),
  'gnawa sub': S(L, '#090604', '#eb9a30', '#3c5ce8', { twist: 'rings' }),
  'glitch box': S(L, '#030506', '#46f088', '#f04858', { twist: 'snap' }),
  'alien drift': S(L, '#03050d', '#32e8d0', '#b852ff', { pace: 0.6, twist: 'iris' }),
};
// The starting tuning is Zion's own.
SIGNATURES.e1 = SIGNATURES['zion orbit'];

const hex = n => '#' + [n >> 16 & 255, n >> 8 & 255, n & 255].map(v => v.toString(16).padStart(2, '0')).join('');
function hsl(h, s, l) {
  const f = n => { const k = (n + h * 12) % 12, a = s * Math.min(l, 1 - l); return Math.round(255 * (l - a * Math.max(-1, Math.min(k - 3, 9 - k, 1)))); };
  return hex(f(0) << 16 | f(8) << 8 | f(4));
}
// A preset that is in no list (one of his own, or Totally random): a
// genre by what its dials would play, and colours from its feel.
export function classify(desk, seed) {
  const d = desk || {}, v = k => typeof d[k] === 'number' ? d[k] : 0;
  let world = Z;
  if (v('x_beatless') > 0.5) world = A;
  else if (v('x_dancehall') > 0.5) world = SS;
  else if (v('x_break') > 0.4) world = K;
  else if (v('x_wobble') > 0.3 || v('x_reese_move') > 0.4) world = G;
  else if (v('x_glitch_catch') > 0.4 || v('x_spectral_pan') > 0.4) world = L;
  else if (v('x_four_floor') > 0.5) world = v('x_squelch') > 0.3 || v('feel_crunch') > 0.6 ? F : C;
  else if (v('feel_slow') > 0.8) world = A;
  else if (v('feel_deep') < 0.5) world = T;
  const r = Math.abs(Math.sin((seed || 1) * 12.9898) * 43758.5453) % 1;
  const warm = 0.08 + 0.1 * r, cool = 0.48 + 0.2 * r, h = v('feel_synth') > 0.5 ? cool : warm;
  return S(world, hsl(h, 0.25, 0.022), hsl(h, 0.72, 0.58), hsl((h + 0.42) % 1, 0.6, 0.6), { fog: 0.35 + 0.5 * v('feel_deep'), grain: 0.15 + 0.6 * v('feel_crunch') });
}
export function signatureOf(preset, desk, seed) {
  const sig = SIGNATURES[preset] || classify(desk, seed);
  // (A copy, with the family on it: the table's own entries are left as they are written.)
  return Object.assign({}, sig, { family: familyOf(sig, preset, desk) });
}
// Two signatures of one genre, a share of the way from a to b (the
// station's day into its night). The numbers go straight; the colours
// are mixed by the world, which has them as light.
export function mixSignatures(a, b, t) {
  if (!b || t <= 0) return a;
  if (t >= 1) return b;
  const m = (x, y) => x + (y - x) * t;
  return Object.assign({}, a, { fog: m(a.fog, b.fog), pace: m(a.pace, b.pace), scale: m(a.scale, b.scale), bloom: m(a.bloom, b.bloom), grain: m(a.grain, b.grain), twist: t < 0.5 ? a.twist : b.twist, family: t < 0.5 ? a.family : b.family, mixWith: b, mix: t });
}
