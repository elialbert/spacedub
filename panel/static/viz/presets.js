// The ten worlds, and a signature for every preset: which world, three
// colours (the room, the light, the accent) and a few numbers a world
// reads its own way. The colours are VISUALIZER_SPEC.md's tables.
//
// A world whose file is not there yet is played by its stand-in (`as`),
// with the preset's own colours, so every preset already looks like
// itself (the engine falls back when the import fails).

// Flow (worlds/11_flow.js, VISUALIZER_CREATIVE_DIRECTION.md) is every
// preset's world now: one field of colour and nine scenes that grow out of
// it, the journey through them first and then each by itself. A preset's
// old world (`world` in its signature) says its genre, which leans the
// journey's moods and scenes. The worlds of solid things and the first
// Wells are kept below them, to go back to.
const FLOW = () => import('./worlds/11_flow.js');
const one = (id, name) => ({ id: 'flow_' + id, name, genre: 'All', load: () => FLOW().then(m => ({ default: m.scene(id) })) });
export const FLOW_WORLDS = [
  { id: 'flow', name: 'Flow (each scene in turn)', genre: 'All', load: FLOW },
  one('lens', 'Orbital Lens'), one('mirage', 'Horizon Mirage'), one('canopy', 'Caustic Canopy'), one('bloom', 'Fluid Bloom'), one('veils', 'Aurora Veils'),
  one('glass', 'Refractive Glass'), one('nave', 'Tape Cathedral (the nave)'), one('zion', 'Zion Orbital (the doorway)'), one('ferro', 'Ferrofluid'),
];
const OLD = [
  { id: 'tape_cathedral', name: 'Tape Cathedral', genre: 'Roots dub', as: 'zion_orbital', load: () => import('./worlds/01_tape_cathedral.js') },
  { id: 'zion_orbital', name: 'Zion Orbital', genre: 'Deep dub and dub techno', load: () => import('./worlds/02_zion_orbital.js') },
  { id: 'abyssal_biolume', name: 'Abyssal Biolume', genre: 'Downtempo and ambient', as: 'zion_orbital', load: () => import('./worlds/03_abyssal_biolume.js') },
  { id: 'chromatic_pavilion', name: 'Chromatic Pavilion', genre: 'House and garage', as: 'zion_orbital', load: () => import('./worlds/04_chromatic_pavilion.js') },
  { id: 'ferrofluid_monolith', name: 'Ferrofluid Monolith', genre: 'Techno', as: 'zion_orbital', load: () => import('./worlds/05_ferrofluid_monolith.js') },
  { id: 'hyperbolic_mycelium', name: 'Hyperbolic Mycelium', genre: 'Psytrance', as: 'zion_orbital', load: () => import('./worlds/06_hyperbolic_mycelium.js') },
  { id: 'kinetic_wireframe_city', name: 'Kinetic Wireframe City', genre: 'Jungle and drum & bass', as: 'zion_orbital', load: () => import('./worlds/07_kinetic_wireframe_city.js') },
  { id: 'gravity_well', name: 'Gravity Well', genre: 'Dubstep and grime', as: 'zion_orbital', load: () => import('./worlds/08_gravity_well.js') },
  // The rebuild's first world (STATE.md): the Well as light on a canvas,
  // beside the one above for Eli to compare. No preset chooses it.
  { id: 'gravity_light', name: 'Gravity Well (painted)', genre: 'Dubstep and grime', as: 'gravity_well', load: () => import('./worlds/08b_gravity_light.js') },
  // The shot CRITIQUE.md asks for, beside both of the above: the same hole
  // seen across a tide, with a near fold and each voice a shape. No preset
  // chooses it until Eli has seen it move.
  { id: 'gravity_tide', name: 'Gravity Well (tide)', genre: 'Dubstep and grime', as: 'gravity_well', load: () => import('./worlds/08c_gravity_tide.js') },
  { id: 'solar_sound_system', name: 'Solar Sound System', genre: 'Dancehall', as: 'zion_orbital', load: () => import('./worlds/09_solar_sound_system.js') },
  { id: 'anechoic_lab', name: 'Anechoic Lab', genre: 'Playgrounds', as: 'zion_orbital', load: () => import('./worlds/10_anechoic_lab.js') },
];
OLD.forEach(w => { w.name = 'Old: ' + w.name; });
// The Optical Desk (worlds/12_optical_desk.js, VISUALIZER_OPTICAL_DESK_SPEC.md):
// a plate painted from the track, and a desk of one transformation a
// channel. Beside Flow in the selector; no preset chooses it until Eli has
// seen it move.
const DESK = { id: 'optical_desk', name: 'Optical Desk', genre: 'All', load: () => import('./worlds/12_optical_desk.js') };
export const WORLDS = [FLOW_WORLDS[0], DESK].concat(FLOW_WORLDS.slice(1), OLD);
// (The harness's test card is no world of the list: no preset and no
// selector shows it.)
const CARD = { id: 'test_card', name: 'Test card', load: () => import('./worlds/00_test_card.js') };
export const worldById = id => id === 'test_card' ? CARD : WORLDS.find(w => w.id === id) || OLD[1];
// preset: [world, room, light, accent, { numbers }]
//   fog 0..1 (how thick), pace (the glide against the tempo), scale (how
//   big the place is), bloom, grain, and a `twist` a world may know.
const S = (world, bg, primary, accent, x) => Object.assign({ world, bg, primary, accent, fog: 0.5, pace: 1, scale: 1, bloom: 1, grain: 0.3, twist: '' }, x || {});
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
// world by what its dials would play, and colours from its feel.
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
  return SIGNATURES[preset] || classify(desk, seed);
}
// Two signatures of one world, a share of the way from a to b (the
// station's day into its night). The numbers go straight; the colours
// are mixed by the world, which has them as light.
export function mixSignatures(a, b, t) {
  if (!b || t <= 0) return a;
  if (t >= 1) return b;
  const m = (x, y) => x + (y - x) * t;
  return Object.assign({}, a, { fog: m(a.fog, b.fog), pace: m(a.pace, b.pace), scale: m(a.scale, b.scale), bloom: m(a.bloom, b.bloom), grain: m(a.grain, b.grain), twist: t < 0.5 ? a.twist : b.twist, mixWith: b, mix: t });
}
