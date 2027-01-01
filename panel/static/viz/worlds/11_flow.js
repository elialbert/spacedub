// Flow: a field of colour that grows forms and lets them go again.
// VISUALIZER_CREATIVE_DIRECTION.md is the brief. This file is the field
// and everything the scenes share; worlds/flow_scenes.js is the scenes
// (the lens, the mirage, the canopy, the bloom, the veils, the glass, and
// the old worlds made again in this way: the nave, Zion, the ferrofluid).
//
// The first rule is the frame rate (Eli, 2027-01-01: "we could make
// everything else simpler but we absolutely can't sacrifice 60fps"). So
// there is nothing here that costs by what is on the screen:
//   - no ray is stepped, and nothing has an outline that is found: every
//     form is a smooth function of place, so there is no ledge, no crease
//     and no branch whose two sides disagree;
//   - the broad colour is sums of sines, not a small texture magnified.
//     The one texture is the dust, read near the size it was made at;
//   - no canvas is kept: what an attack does is a function of its age.
//
// Colour is the subject. Five tones (a deep ground, a wash, a counter
// wash, a luminous heart, a coloured shadow) from one of sixteen moods;
// the genre leans the choice and the track's seed makes it. They are
// mixed in OKLab with the chroma kept, so two far hues meet in a colour
// and not in grey-brown. Nothing is black.
//
// ONE FIELD, MANY SCENES. Every scene is the same field with its own two
// pieces of shader: a `warp` (how it bends the field) and a `form` (what
// it lays on it), both scaled by `form` (0 the field alone, 1 the scene).
// At form 0 every scene is the same picture to the last pixel, so one
// scene is changed for another THERE, with no cut, no cross-fade and no
// frame on which two are drawn: the form sinks into the field, the shader
// is changed (it was compiled beforehand, off the frame), and another
// form grows out of the same colour. The journey ("Flow" in the selector)
// does that at a breakdown, at a phrase dealt as field, at a wash and at
// a new track; each scene is also in the selector by itself.
//
// What the music does everywhere (a scene's first lines say what it adds):
//   kick      a ring of displaced colour from the scene's centre; the near fold heaves
//   bass      its note slides and tilts the strata; a held note deepens the ground and lifts the fold
//   snare     a bloom of the heart's colour, one side then the other, that heals; the fold parts there
//   hats      small catch-lights in the dust
//   chord     a glaze pours in from the side the light is on, and the light turns
//   throw     the bloom again, smaller and cooler, stepping toward the centre
//   visitor   a ribbon of its own colour across the field while it plays
//   build     the form gathers; the breath stops the flow and dims the field
//   return    one wide wave thrown outward, and the washes change places
//
// Every pose is followed by the time that passed, so nothing jumps on a
// return; an attack is read by its age, so it is there on the frame it
// sounds. Nothing is allocated in update().
import * as THREE from '../three.js';
import { KICK, SNARE, HAT, CHORD, ECHO } from '../director.js';
import { SCENES } from './flow_scenes.js';

const HEAD = `precision highp float; varying vec2 vUv;
uniform sampler2D tFleck;
uniform float uAspect, uT, uOrb, uForm, uSoft, uDetail, uGain, uWashK, uBal, uTilt, uShift, uChord, uLightAz, uDeep, uDust, uHeat, uTen, uBreath, uFore, uRingK, uPulse, uSnap;
uniform vec2 uCentre, uDir, uFold;
uniform vec3 uTone[5];
uniform vec4 uKick[3], uSnare[3], uEcho[4], uHat[4], uVis[2], uWave;
#define TAU 6.2831853
float sq(float x){ return x * x; }
// OKLab to linear light.
vec3 rgb(vec3 c){
  vec3 lms = vec3(c.x + 0.3963377774 * c.y + 0.2158037573 * c.z, c.x - 0.1055613458 * c.y - 0.0638541728 * c.z, c.x - 0.0894841775 * c.y - 1.2914855480 * c.z);
  lms = lms * lms * lms;
  return max(vec3(4.0767416621 * lms.x - 3.3077115913 * lms.y + 0.2309699292 * lms.z, -1.2684380046 * lms.x + 2.6097574011 * lms.y - 0.3413193965 * lms.z, -0.0041960863 * lms.x - 0.7034186147 * lms.y + 1.7076147010 * lms.z), vec3(0.0));
}
// Two tones mixed with the chroma kept: halfway between two far hues is a
// colour, not the grey the straight line passes through.
vec3 lmix(vec3 a, vec3 b, float t){
  vec3 c = mix(a, b, t);
  float want = mix(length(a.yz), length(b.yz), t), got = length(c.yz);
  c.yz *= mix(1.0, want / max(got, 0.03), 0.65 * step(0.0, want - got));
  return c;
}
`;
const MAIN_A = `
void main(){
  vec2 sp = (vUv - 0.5) * vec2(uAspect, 1.0) / min(uAspect, 1.0);
  vec2 p = sp - uCentre;
  float rp = max(length(p), 1e-4);
  // ---- the kick's rings and the return's wave: the picture itself is pushed ----
  float crest = 0.0, push = 0.0;
  for (int i = 0; i < 3; i++) {
    vec4 k = uKick[i];
    if (k.y <= 0.0) continue;
    float R = 0.04 + k.z * k.x, w = 0.05 + 0.13 * k.x, g = exp(-sq((rp - R) / w)), a = k.y * exp(-k.x / 0.5) * uRingK;
    push += g * a; crest += g * a * (0.4 + 0.6 * exp(-k.x / 0.12));
    // (There on the frame it sounds: a pocket of light where it lands.)
    crest += 0.7 * a * exp(-k.x / 0.09) * exp(-sq(rp / 0.2));
  }
  if (uWave.y > 0.0) {
    float R = 0.05 + 1.1 * uWave.x, w = 0.09 + 0.16 * uWave.x, g = exp(-sq((rp - R) / w)), a = uWave.y * exp(-uWave.x / 1.3);
    push += 1.8 * g * a; // (A scene with little of the ring has its own way to show the return: less of this light there.)
    crest += (0.35 + 0.65 * uRingK) * 1.3 * g * a + uRingK * uWave.y * exp(-uWave.x / 0.12) * exp(-sq(rp / 0.3));
  }
  vec2 pd = p - p / rp * push * 0.05;
  vec2 f = pd + uCentre;
  float dust2 = 0.0, emitW = 0.0;
  // ---- the scene bends the field ----
`;
const MAIN_B = `
  // ---- the field: strata of the five tones, folding slowly ----
  vec2 q = vec2(uDir.x * f.x + uDir.y * f.y, -uDir.y * f.x + uDir.x * f.y) * 1.2;
  q.y += 0.14 * uShift + uTilt * q.x;
  q += 0.34 * vec2(sin(q.y * 1.9 + uT * 0.21 + 1.3 * sin(q.x * 0.8 - uT * 0.13)), sin(q.x * 1.4 - uT * 0.17 + 1.1 * sin(q.y * 1.1 + uT * 0.09)));
  q += 0.11 * vec2(sin(q.y * 4.3 - uT * 0.31 + q.x), sin(q.x * 3.7 + uT * 0.27 - q.y));
  float s1 = sin(q.y * 2.1 + 0.6 * sin(q.x * 0.9 + uT * 0.05) + uT * 0.08);
  float s2 = sin(q.x * 1.3 + q.y * 0.7 - uT * 0.06 + 1.4 * sin(q.y * 1.6 + uT * 0.04));
  float s3 = sin((q.x - q.y) * 2.9 + uT * 0.11 + 1.2 * s1);
  float s4 = sin(q.x * 6.1 + 2.0 * s2 - uT * 0.19) * sin(q.y * 5.3 + 2.0 * s1 + uT * 0.15);
  float wd = 0.28 + 0.5 * uSoft;
  float wash = smoothstep(-wd, wd, s1 + 0.35 * s3 + 0.12 * s4 + uBal);
  float pool = smoothstep(0.1, 0.1 + 2.0 * wd, s2 * 0.75 + 0.3 * s1 * s3 - 0.12 * s4) * (1.0 - 0.6 * uWashK);
  float trough = smoothstep(0.25, 0.25 + 1.6 * wd, -s2 * 0.8 + 0.3 * s3) * (1.0 - 0.7 * uWashK);
  float glow = smoothstep(0.55, 1.0, 0.5 + 0.5 * s1 * s2 + 0.2 * s4);
  float seam = 1.0 - abs(2.0 * wash - 1.0);
  vec3 c = lmix(uTone[2], uTone[1], wash);
  c = lmix(c, uTone[0], pool * (0.62 + 0.25 * uDeep));
  c = lmix(c, uTone[4], trough * 0.55);
  c = lmix(c, uTone[3], glow * (0.2 + 0.25 * uWashK));
  // Where two washes meet the pigment pools (a darker, richer edge on the
  // one side), and soft veins of light lie along the currents (veins, not
  // hairlines: he wants no thin lines).
  float edge = smoothstep(0.35, 1.0, seam) * smoothstep(0.5, 0.0, wash) ;
  float th1 = pow(1.0 - abs(sin(q.x * 2.3 + 2.4 * s2 + 1.3 * s3 + uT * 0.05)), 2.2 + 3.0 * (1.0 - uSoft));
  float th2 = pow(1.0 - abs(sin(q.y * 3.1 - 2.0 * s1 + 1.6 * s4 - uT * 0.04)), 2.6 + 3.0 * (1.0 - uSoft));
  float threads = (th1 * smoothstep(-0.2, 0.7, s3) + 0.7 * th2 * smoothstep(0.0, 0.8, -s3 * s1)) * (1.0 - 0.6 * uWashK) * min(1.2, uDetail);
  c.x *= 1.0 - 0.16 * edge + 0.05 * s4 + 0.07 * uWashK;
  c.yz *= 1.0 + 0.3 * edge + 0.12 * s3;
  c = lmix(c, uTone[3], 0.16 * threads);
  // The chord's glaze, from the side the light is on.
  vec2 Ld = vec2(cos(uLightAz), sin(uLightAz));
  float side = dot(sp, Ld);
  c = lmix(c, mix(uTone[1], uTone[3], 0.55), uChord * 0.4 * smoothstep(-0.5, 0.9, side + 0.25 * s3));
  float emit = 0.02 * threads + emitW, dustK = 0.5 + 0.5 * seam;

  // ---- the attacks that are places: blooms, their repeats, the ribbons ----
  vec2 wsp = sp + 0.05 * vec2(s1, s2);
  for (int i = 0; i < 3; i++) {
    vec4 s = uSnare[i];
    if (s.w <= 0.0) continue;
    float R = 0.09 + 0.24 * (1.0 - exp(-s.z / 0.25)), d = length(wsp - s.xy) / R;
    float o = s.w * (1.0 - exp(-s.z / 0.015)) * exp(-s.z / 0.9);
    c = lmix(c, uTone[3], 0.8 * o * exp(-d * d));
    emit += 0.5 * o * exp(-s.z / 0.18) * exp(-d * d * 1.6);
  }
  for (int i = 0; i < 4; i++) {
    vec4 e = uEcho[i];
    if (e.w <= 0.0) continue;
    float age = fract(e.w) * 4.0, str = floor(e.w) / 100.0, R = 0.16 * pow(0.82, e.z), d = length(wsp - e.xy) / R;
    float o = str * (1.0 - exp(-age / 0.02)) * exp(-age / 0.7);
    c = lmix(c, mix(uTone[3], uTone[2], min(1.0, 0.3 * e.z)), 0.7 * o * exp(-d * d));
  }
  for (int i = 0; i < 2; i++) {
    vec4 v = uVis[i];
    if (v.x <= 0.002) continue;
    float y = v.y + 0.11 * sin(sp.x * 2.1 + v.z) + 0.045 * sin(sp.x * 5.3 - v.z * 1.7 + s1), d = (wsp.y - y) / (0.03 + 0.035 * uSoft);
    float core = exp(-d * d) * (0.6 + 0.4 * sin(sp.x * 3.0 - v.z * 2.3));
    c = lmix(c, mix(uTone[3], uTone[i + 1], v.w), 0.85 * min(1.0, v.x) * core);
    emit += 0.28 * min(1.0, v.x) * core * core;
  }

  // ---- the scene's form, grown out of the field ----
  if (uForm > 0.004) {
`;
const MAIN_C = `
  }

  // ---- the near fold: a swell across the foreground that the music leans
  // on. The kick runs along it as a hump, out both ways from under the
  // centre; the bass lifts and tilts it; the snare parts it on its side;
  // dust rides it. A soft body with a lit lip, never an outline. ----
  // (Only the part of the frame it can reach pays for it.)
  float bot = -0.5 / min(uAspect, 1.0);
  if (uFore > 0.004 && sp.y < bot + uFold.x + 0.42) {
    float x = sp.x;
    float h = bot + uFold.x + 0.07 * sin(x * 1.3 + uT * 0.11 + 1.0) + 0.035 * sin(x * 2.9 - uT * 0.17) + uFold.y * sin(x * 0.8 + 2.0 + uT * 0.04) + 0.02 * s2;
    float lit = 0.0;
    for (int i = 0; i < 2; i++) {
      vec4 k = uKick[i];
      if (k.y <= 0.0) continue;
      // (Its light is there at once; the hump takes a thirtieth of a second to rise.)
      float d = abs(x - uCentre.x) - 1.05 * k.x, a = k.y * exp(-k.x / 0.55), g = exp(-sq(d / (0.13 + 0.25 * k.x)));
      h += 0.085 * a * g * (1.0 - exp(-k.x / 0.035));
      lit += a * g * exp(-k.x / 0.16);
    }
    for (int i = 0; i < 2; i++) {
      vec4 s = uSnare[i];
      if (s.w <= 0.0) continue;
      h -= 0.06 * s.w * (1.0 - exp(-s.z / 0.03)) * exp(-s.z / 0.6) * exp(-sq((x - s.x) / 0.22));
    }
    float w = 0.03 + 0.06 * uSoft, up = sp.y - h;
    float m = smoothstep(w, -w, up) * uFore;
    float lip = exp(-sq(up / (1.5 * w))) * uFore;
    float run = 0.5 + 0.5 * sin(x * 2.3 - uT * 0.5 + 1.5 * sin(x * 0.9 + uT * 0.13));
    vec3 body = lmix(uTone[4], uTone[0], 0.5 + 0.5 * sin(x * 1.7 + up * 9.0 + uT * 0.1));
    body = lmix(body, uTone[2], 0.22 + 0.12 * s3);
    c = lmix(c, body, 0.82 * m);
    // (An inner stream under the lip, in the counter wash.)
    float lane = exp(-sq((up + 3.4 * w) / (1.7 * w)));
    c = lmix(c, uTone[2], 0.4 * lane * m * (0.6 + 0.4 * run));
    c = lmix(c, mix(uTone[1], uTone[3], 0.55), lip * (0.28 + 0.3 * run + 0.3 * min(1.0, lit)));
    emit = emit * (1.0 - 0.8 * m) + lip * (0.04 + 0.08 * run + 0.45 * lit);
    float fl = texture2DLodEXT(tFleck, vec2(x * 1.9 - uT * 0.06, up * 1.9 + 0.12 * sin(x * 2.0 + uT * 0.1)), 0.0).r;
    dustK *= 1.0 - 0.85 * m;
    dust2 = dust2 * (1.0 - m) + fl * (m + 0.5 * lip) * uDetail * (0.2 + 0.55 * lane + 1.6 * lit);
  }

  // ---- light: the heart's colour, added ----
  vec3 col = rgb(c);
  vec3 heart = rgb(uTone[3]);
  // The dust riding the currents, and the hats' catch-lights in it.
  float fleck = texture2D(tFleck, q * 2.6 + vec2(0.0, uT * 0.013)).r;
  float glint = 0.0;
  for (int i = 0; i < 4; i++) { vec4 h = uHat[i]; if (h.w > 0.0) { vec2 a = sp - h.xy; glint += h.w * exp(-h.z / 0.09) * exp(-dot(a, a) / 0.02); } }
  float dust = fleck * dustK * uDust * uDetail * (0.04 + 0.5 * glow + 0.25 * threads + 2.6 * glint) + dust2 * (0.5 + 2.0 * glint + 0.6 * uHeat);
  col += heart * (emit + dust + 0.32 * crest * (0.35 + 0.65 * wash) + 0.25 * glint * seam);
  col *= uGain;
  gl_FragColor = vec4(max(col, vec3(0.0)), 1.0);
}`;

const c01 = x => x < 0 ? 0 : x > 1 ? 1 : x;
const smooth = x => { x = c01(x); return x * x * (3 - 2 * x); };
const TAU = Math.PI * 2;

// Sixteen moods. Each: the deep ground, the wash, the counter wash, the
// luminous heart, the coloured shadow, as OKLCH (lightness, chroma, hue).
export const MOODS = [
  ['Saffron and indigo', [0.25, 0.08, 275], [0.56, 0.13, 70], [0.44, 0.14, 280], [0.88, 0.13, 85], [0.19, 0.07, 300]],
  ['Velvet dusk', [0.24, 0.07, 320], [0.50, 0.15, 305], [0.55, 0.12, 25], [0.87, 0.10, 60], [0.18, 0.06, 260]],
  ['Biolume reef', [0.23, 0.06, 230], [0.53, 0.11, 195], [0.48, 0.15, 300], [0.89, 0.13, 170], [0.18, 0.07, 280]],
  ['Copper lagoon', [0.24, 0.06, 215], [0.52, 0.10, 205], [0.55, 0.12, 50], [0.87, 0.11, 75], [0.19, 0.06, 20]],
  ['Rose and obsidian', [0.21, 0.04, 300], [0.53, 0.15, 5], [0.40, 0.09, 290], [0.88, 0.09, 30], [0.16, 0.04, 250]],
  ['Polar aurora', [0.23, 0.07, 255], [0.55, 0.14, 160], [0.48, 0.15, 300], [0.90, 0.12, 140], [0.18, 0.07, 270]],
  ['Moss and honey', [0.24, 0.05, 150], [0.50, 0.09, 135], [0.57, 0.12, 80], [0.89, 0.13, 90], [0.18, 0.05, 30]],
  ['Volcanic plum', [0.22, 0.07, 340], [0.46, 0.14, 335], [0.56, 0.16, 40], [0.87, 0.14, 65], [0.17, 0.06, 280]],
  ['Glacial apricot', [0.25, 0.06, 240], [0.56, 0.09, 220], [0.60, 0.11, 55], [0.90, 0.08, 70], [0.19, 0.06, 265]],
  ['Smoked emerald', [0.22, 0.05, 170], [0.49, 0.11, 160], [0.45, 0.08, 60], [0.87, 0.12, 120], [0.17, 0.05, 300]],
  ['Twilight terracotta', [0.24, 0.07, 280], [0.53, 0.12, 40], [0.46, 0.12, 265], [0.88, 0.11, 80], [0.18, 0.07, 310]],
  ['Abyssal amethyst', [0.22, 0.08, 285], [0.48, 0.16, 295], [0.53, 0.11, 210], [0.89, 0.10, 60], [0.17, 0.07, 250]],
  ['Solar crimson', [0.23, 0.07, 20], [0.52, 0.16, 30], [0.50, 0.13, 320], [0.89, 0.13, 85], [0.17, 0.06, 280]],
  ['Midnight mint', [0.22, 0.06, 250], [0.50, 0.12, 255], [0.56, 0.11, 170], [0.89, 0.10, 150], [0.17, 0.06, 300]],
  ['Mercury violet', [0.23, 0.04, 270], [0.55, 0.05, 250], [0.46, 0.15, 300], [0.90, 0.07, 200], [0.17, 0.06, 285]],
  ['Ember and teal', [0.23, 0.06, 200], [0.50, 0.11, 190], [0.54, 0.15, 35], [0.88, 0.13, 60], [0.17, 0.06, 330]],
];
// A genre is a gentle gravity, not a jail (the direction, section 6): the
// moods it leans to, and the scenes. Three times in four a track's mood
// is one of its genre's; a scene of its genre's is three times as likely
// as another. The genre is told by the world its preset used to have.
export const LEAN = {
  tape_cathedral: { moods: [0, 6, 10, 3, 9, 15], scenes: ['nave', 'veils', 'mirage', 'lens'] },
  zion_orbital: { moods: [9, 11, 3, 13, 5, 1], scenes: ['zion', 'veils', 'lens', 'canopy'] },
  abyssal_biolume: { moods: [2, 8, 5, 13, 1], scenes: ['canopy', 'veils', 'mirage'] },
  chromatic_pavilion: { moods: [4, 15, 13, 8, 12, 0], scenes: ['mirage', 'glass', 'bloom'] },
  ferrofluid_monolith: { moods: [14, 11, 12, 5, 7], scenes: ['ferro', 'glass', 'bloom', 'lens'] },
  hyperbolic_mycelium: { moods: [7, 2, 5, 12, 11], scenes: ['bloom', 'glass', 'canopy'] },
  kinetic_wireframe_city: { moods: [12, 13, 0, 4, 15], scenes: ['zion', 'mirage', 'veils', 'glass'] },
  gravity_well: { moods: [11, 14, 5, 3, 9, 1], scenes: ['lens', 'ferro', 'bloom'] },
  solar_sound_system: { moods: [12, 0, 10, 7, 15], scenes: ['mirage', 'nave', 'bloom'] },
  anechoic_lab: { moods: [14, 2, 8, 13], scenes: ['glass', 'ferro', 'bloom'] },
};

// The dust: a small picture of soft dots that tiles, made once.
function dustTexture(seed) {
  const N = 256, CELL = 16, G = N / CELL, data = new Uint8Array(N * N * 4);
  let s = (seed >>> 0) || 1;
  const rnd = () => { s |= 0; s = s + 0x6D2B79F5 | 0; let t = Math.imul(s ^ s >>> 15, 1 | s); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
  const dots = new Float32Array(G * G * 4);
  for (let i = 0; i < G * G; i++) { dots[i * 4] = rnd(); dots[i * 4 + 1] = rnd(); dots[i * 4 + 2] = rnd() < 0.45 ? 1.6 + 3.2 * rnd() * rnd() : 0; dots[i * 4 + 3] = 0.35 + 0.65 * rnd(); }
  for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) {
    const cx = Math.floor(x / CELL), cy = Math.floor(y / CELL);
    let r = 0;
    for (let j = -1; j <= 1; j++) for (let i = -1; i <= 1; i++) {
      const gx = cx + i, gy = cy + j, k = (((gy + G) % G) * G + (gx + G) % G) * 4, rad = dots[k + 2];
      if (!rad) continue;
      const dx = x - (gx + dots[k]) * CELL, dy = y - (gy + dots[k + 1]) * CELL, d2 = (dx * dx + dy * dy) / (rad * rad);
      if (d2 < 1) r = Math.max(r, dots[k + 3] * (1 - d2) * (1 - d2));
    }
    const o = (y * N + x) * 4;
    data[o] = data[o + 1] = data[o + 2] = Math.round(255 * r); data[o + 3] = 255;
  }
  const tex = new THREE.DataTexture(data, N, N, THREE.RGBAFormat, THREE.UnsignedByteType);
  tex.wrapS = tex.wrapT = THREE.RepeatWrapping;
  tex.minFilter = THREE.LinearMipmapLinearFilter; tex.magFilter = THREE.LinearFilter; tex.generateMipmaps = true;
  tex.needsUpdate = true;
  return tex;
}

// `only`: a scene's id, for a world that is that scene and no other; none
// for the journey through all of them.
function create(only) {
  const u = v => ({ value: v }), v4s = n => Array.from({ length: n }, () => new THREE.Vector4());
  const V = {
    tFleck: u(null), uT: u(0), uOrb: u(0), uForm: u(0), uSoft: u(0.5), uDetail: u(1), uGain: u(1), uWashK: u(0), uBal: u(0), uTilt: u(0), uShift: u(0),
    uChord: u(0), uLightAz: u(0), uDeep: u(0), uDust: u(1), uHeat: u(0), uTen: u(0), uBreath: u(0), uFore: u(0), uRingK: u(1), uPulse: u(0), uSnap: u(0),
    uCentre: u(new THREE.Vector2()), uDir: u(new THREE.Vector2(1, 0)), uFold: u(new THREE.Vector2(0.14, 0)), uTone: u(Array.from({ length: 5 }, () => new THREE.Vector3())),
    uKick: u(v4s(3)), uSnare: u(v4s(3)), uEcho: u(v4s(4)), uHat: u(v4s(4)), uVis: u(v4s(2)), uWave: u(new THREE.Vector4(0, 0, 0, 0)),
  };
  // Each scene's own state and uniforms (its names are its own).
  const scenes = SCENES.map(sc => { const o = sc.create(THREE); Object.assign(V, o.uniforms); return o; });
  const index = id => Math.max(0, SCENES.findIndex(s => s.id === id));
  // No canvas is kept (no `advect`): the view is the whole of it, one
  // shader for each scene over the same uniforms.
  const paint = { size: [2, 2], rate: 60, view: { fragments: SCENES.map(sc => HEAD + sc.decl + MAIN_A + sc.warp + MAIN_B + sc.form + MAIN_C), first: 0, uniforms: V } };
  let ctx = null, tw = '', sig = null, aspect = 1.6, dust = null, seed = 1, first = true, canvas = null;
  let flowT = 0, orb = 0, lightAz = 0, moodAt = -1, moodI = 0, shiftWas = 0;
  // The journey: the scene in view, the one wanted, and how many have been dealt.
  let cur = 0, next = 0, epoch = 0, sinceBar = 0, phWas = -1, bdWas = false, washWas = false, seedWas = 0;
  // What is followed from frame to frame: every pose, so none can jump.
  const pose = { form: 0, cx: 0, cy: 0.05, bal: 0, tilt: 0, shift: 0, deep: 0, gain: 1, washK: 0, heat: 0, visA: 0, visB: 0, fore: 0, foldY: 0.14, foldT: 0, ringK: 1, hue: 0 };
  const tones = new Float32Array(15), tonesT = new Float32Array(15);
  const NC = 14, comp = { at: -1, v: new Float32Array(NC) };
  const picks = { kick: [null, null, null], snare: [null, null, null], hat: [null, null, null, null], echo: [null, null, null, null] };
  // What a scene is handed each frame (one object, filled in place).
  const S = { fs: null, F: null, X: null, N: null, K: null, V, real: 0, snap: false, flowT: 0, orb: 0, ten: 0, breath: 0, dw: 0, ds: 1e9, live: 1, motion: 1, red: false, cv: comp.v, pose, cx: 0, cy: 0, aspect: 1.6, portrait: false, pulse: 0, crack: 0, lightAz: 0, form: 0, pace: 1, scale: 1, tw: '', hh: null, ease: null, picks };

  const hh = (n, k) => { const x = Math.sin((seed % 9973) * 0.731 + n * 127.1 + k * 311.7) * 43758.5453; return x - Math.floor(x); };
  S.hh = hh;
  // A follower for a scene's own poses: to its target by the time that
  // passed, or at once after a seek.
  S.ease = (o, k, to, tau) => { o[k] = S.snap || o[k] === undefined ? to : o[k] + (to - o[k]) * (1 - Math.exp(-S.real / tau)); return o[k]; };

  const lean = () => LEAN[sig && sig.world] || null;
  // The scene for the n-th deal: its genre's three times as likely, never
  // the one in view.
  function dealScene(n, not) {
    const L = lean();
    let total = 0;
    for (let i = 0; i < SCENES.length; i++) if (i !== not) total += L && L.scenes.indexOf(SCENES[i].id) >= 0 ? 3 : 1;
    let x = hh(n, 70) * total;
    for (let i = 0; i < SCENES.length; i++) { if (i === not) continue; x -= L && L.scenes.indexOf(SCENES[i].id) >= 0 ? 3 : 1; if (x <= 0) return i; }
    return not === 0 ? 1 : 0;
  }
  function init(c) {
    ctx = c; aspect = c.aspect || 1.6; seed = c.seed || 1; seedWas = seed;
    dust = dustTexture(7);
    V.tFleck.value = dust;
    applySignature(c.signature);
    const K = c.knobs || {};
    cur = only ? index(only) : K.move ? index(K.move) : dealScene(0, -1);
    next = cur; paint.view.first = cur; shiftWas = K.shift || 0;
  }
  function attach(c) { canvas = c; }
  function quality() {}
  function applySignature(s) { sig = s || { pace: 1, scale: 1, twist: '' }; tw = sig.twist || ''; }
  function resize(w, h) { aspect = w / h; }

  // The mood: the genre leans it, the track's seed deals it, and it is
  // glided to. SHIFT deals another.
  function mood(shift) {
    const key = seed + shift * 7919;
    if (moodAt === key) return;
    moodAt = key;
    const L = lean(), r = hh(shift, 60);
    moodI = L && hh(shift, 61) < 0.75 ? L.moods[Math.floor(r * L.moods.length) % L.moods.length] : Math.floor(r * MOODS.length) % MOODS.length;
    const m = MOODS[moodI];
    for (let i = 0; i < 5; i++) { const [L2, C, H] = m[i + 1], a = H * Math.PI / 180; const C2 = C * (i === 3 ? 1.15 : 1.5); tonesT[i * 3] = L2; tonesT[i * 3 + 1] = C2 * Math.cos(a); tonesT[i * 3 + 2] = C2 * Math.sin(a); }
  }
  // The arrangement, dealt for each phrase of sixteen bars and eased into
  // over its first four: where the centre sits, how the eye stands, which
  // way the strata lie, which wash leads, whether the phrase is a field or
  // a form, and six numbers more for a scene to read its own way.
  const dealt = (n, k) => {
    n = Math.max(0, n);
    switch (k) {
      case 0: return (hh(n, 0) - 0.5) * 0.62;                 // the centre, across
      case 1: return -0.04 + 0.2 * hh(n, 1);                 // and up
      case 2: return 0.13 + 0.17 * hh(n, 2);                 // the eye's height (an angle)
      case 3: return 7.4 + 2.6 * hh(n, 3);                   // how far
      case 4: return (hh(n, 4) - 0.5) * 0.5;                 // the roll
      case 5: { let a = hh(0, 5) * TAU; for (let i = 1; i <= n; i++) a += (hh(i, 5) - 0.5) * 2.2; return a; }   // which way the strata lie
      case 6: return (hh(n, 6) - 0.5) * 1.1;                 // which wash leads
      case 7: return n === 0 ? 1 : hh(n, 7) < (only ? 0.18 : 0.3) ? 0.12 : 1;   // field, or form
      default: return hh(n, k);
    }
  };
  function compose(barF, pin) {
    if (pin && comp.at >= 0) return;
    const ph = ctx.reduced ? 0 : Math.floor(Math.max(0, barF) / 16), t = ctx.reduced ? 1 : smooth((Math.max(0, barF) - ph * 16) / 4);
    for (let k = 0; k < NC; k++) { const a = dealt(ph - 1, k), b = dealt(ph, k); comp.v[k] = a + (b - a) * t; }
    comp.at = barF;
  }
  function pick(fs, voice, out, maxAge) {
    for (let i = 0; i < out.length; i++) out[i] = null;
    const E = fs.events;
    for (let i = 0; i < E.length; i++) {
      const e = E[i];
      if (!e.live || e.voice !== voice || e.v < 0.02 || e.age > maxAge || e.age < 0) continue;
      for (let j = 0; j < out.length; j++) if (!out[j] || e.age < out[j].age) { for (let k = out.length - 1; k > j; k--) out[k] = out[k - 1]; out[j] = e; break; }
    }
  }
  // Where a backbeat's bloom is: one side of the centre, then the other.
  const bloomX = (step, cx) => cx + (Math.floor(step / 8) % 2 ? 1 : -1) * (0.34 + 0.12 * hh(Math.floor(step / 16), 11));
  const bloomY = (step, cy) => cy - 0.12 + 0.3 * hh(Math.floor(step / 8), 12);

  function update(fs, dt, knobs, real) {
    const F = fs.future, X = fs.fx, N = fs.notes, Vs = F.visitors, red = ctx.reduced;
    const K = knobs || { motion: 1, detail: 1, soft: 0.5, pin: false };
    if (real === undefined) real = dt;
    if (fs.seed && fs.seed !== seed) seed = fs.seed;
    const motion = red ? 0.25 : K.motion, live = 1 - fs.standby, snap = first || fs.jump;
    // A follower: to its target by the time that passed, or at once after a seek.
    const fol = (k, to, tau) => { pose[k] = snap ? to : pose[k] + (to - pose[k]) * (1 - Math.exp(-real / tau)); return pose[k]; };
    const ten = smooth(F.buildTension), breath = F.preDropBreath, washed = Math.max(0, (F.washDissolve - 0.4) / 0.6);
    const ds = F.dropSecs, dw = ds < 60 ? F.dropW : 0, pace = sig.pace || 1;
    const shift = K.shift || 0;

    // ---- the colour ----
    mood(shift);
    const kc = snap ? 1 : 1 - Math.exp(-real / 2.5);
    for (let i = 0; i < 15; i++) tones[i] += (tonesT[i] - tones[i]) * kc;
    compose(fs.barF, K.pin);
    const cv = comp.v, portrait = aspect < 1;
    // The whole palette turns a little with the key, with the phrase and
    // with the minutes.
    const hue = (F.harmonicHue + (F.chordIndex % 3 - 1) * 5 + (cv[13] - 0.5) * 26) * Math.PI / 180 + 0.2 * Math.sin(fs.t * 0.021) + 0.1 * Math.sin(fs.t * 0.057 + 1.3);
    const ch = Math.cos(hue), sh = Math.sin(hue), night = 1 - 0.1 * X.cloudFreeze;
    for (let i = 0; i < 5; i++) {
      const a = tones[i * 3 + 1], b = tones[i * 3 + 2], sat = (i === 3 ? 1 : 1 + 0.25 * ten) * night;
      V.uTone.value[i].set(tones[i * 3] * (i === 3 ? 1 : 1 + 0.05 * F.major), (a * ch - b * sh) * sat, (a * sh + b * ch) * sat);
    }

    // ---- time: the flow's own, which the breath stops and a freeze holds ----
    const run = fs.speed * motion * (1 - 0.92 * breath) * (1 - 0.9 * X.cloudFreeze);
    flowT += real * run * pace * (0.8 + 0.5 * ten + 0.3 * F.peak);
    orb += real * run * pace * (0.5 + 1.4 * ten + 0.5 * F.peak);
    V.uT.value = flowT; V.uOrb.value = orb;

    // ---- the journey: which scene ----
    const ph = Math.floor(Math.max(0, fs.barF) / 16), bd = F.inBreakdown > 0.5 && ten < 0.05, wsh = washed > 0.3;
    if (!only && !K.pin && !K.move && canvas) {
      let trig = false;
      if (!snap) {
        // A breakdown, a wash, a new track, a phrase dealt as field, or
        // three phrases of the same thing: another scene is dealt.
        if (bd && !bdWas) trig = true;
        if (wsh && !washWas) trig = true;
        if (seed !== seedWas) trig = true;
        // (Never on the phrase a return opened: what the build gathered
        // and the return threw open is left to be looked at.)
        if (ph !== phWas && F.peak < 0.3 && ds > 30 && fs.barF - sinceBar > 20 && (dealt(ph, 7) < 0.5 || fs.barF - sinceBar > 44)) trig = true;
        if (shift !== shiftWas) trig = true;
      }
      if (trig && next === cur) { epoch++; next = dealScene(epoch, cur); canvas.prepare(next); }
    }
    phWas = ph; bdWas = bd; washWas = wsh; seedWas = seed; shiftWas = shift;
    const busy = ten > 0.05 || (dw > 0 && ds < 10);
    const leaving = next !== cur && !busy;

    // ---- field or form ----
    let formT = Math.max(cv[7], ten, smooth(F.peak * 1.5), dw > 0 && ds < 24 ? 1 : 0);
    formT *= (1 - 0.88 * F.inBreakdown * (1 - ten)) * (1 - washed) * (1 - F.airlockVoid) * (0.25 + 0.75 * live);
    // (A track begins as the field alone, and its first form grows as the groove settles.)
    if (!only) formT *= smooth((fs.barF - 3) / 8);
    if (leaving) formT = 0;
    if (K.form !== undefined && K.form >= 0) formT = K.form;
    fol('form', formT, leaving ? 0.9 : formT > pose.form ? 1.1 : 2.6);
    // The change itself, where every scene is the same picture.
    if (next !== cur && pose.form < 0.012 && canvas && canvas.use(next)) { cur = next; sinceBar = fs.barF; scenes[cur].fresh = true; }
    const sc = scenes[cur], def = SCENES[cur];
    V.uForm.value = pose.form;
    V.uTen.value = ten; V.uBreath.value = breath;

    // ---- the centre wanders: dealt for the phrase, and slowly of itself ----
    const wander = red ? 0 : (1 + ((def.wander === undefined ? 1 : def.wander) - 1) * pose.form) * motion;
    const cx = fol('cx', cv[0] * (portrait ? 0.35 : 1), 0.5) + wander * (0.1 * Math.sin(flowT * 0.047 + 1.0) + 0.045 * Math.sin(flowT * 0.113 + 2.2)) * (portrait ? 0.4 : 1);
    const cy = fol('cy', cv[1] + (portrait ? 0.12 : 0), 0.5) + wander * (0.06 * Math.sin(flowT * 0.039 + 0.4) + 0.03 * Math.cos(flowT * 0.097));
    V.uCentre.value.set(cx, cy);
    const want = (N.bassPitch - 0.5) * 2 + 0.6 * N.bassSlideLean;
    fol('shift', red ? 0 : want * motion, 0.1);
    fol('deep', N.bassHold * live, N.bassHold * live > pose.deep ? 0.05 : 0.5);
    const dirA = cv[5] * 0.35 + 0.006 * flowT;
    V.uDir.value.set(Math.cos(dirA), Math.sin(dirA));
    // The return changes the washes' places.
    V.uBal.value = fol('bal', cv[6] + (dw > 0 && ds < 24 ? 0.5 * dw : 0) - 0.3 * F.inBreakdown, 0.9);
    V.uTilt.value = fol('tilt', red ? 0 : 0.16 * pose.shift, 0.14);
    V.uShift.value = pose.shift; V.uDeep.value = pose.deep;

    // ---- the attacks, each by its age ----
    pick(fs, KICK, picks.kick, 1.8); pick(fs, SNARE, picks.snare, 2.6); pick(fs, HAT, picks.hat, 0.5); pick(fs, ECHO, picks.echo, 2.6);
    const half = 1 - 0.3 * F.half, kamp = live * half * (red ? 0.5 : 0.4 + 0.6 * motion);
    let pulse = 0, crack = 0;
    for (let i = 0; i < 3; i++) {
      const e = picks.kick[i];
      if (e) { V.uKick.value[i].set(e.age, e.v * kamp, red ? 0 : 0.95, 0); pulse += e.v * kamp * (1 - Math.exp(-e.age / 0.02)) * Math.exp(-e.age / 0.24); } else V.uKick.value[i].set(0, 0, 0, 0);
    }
    for (let i = 0; i < 3; i++) {
      const e = picks.snare[i];
      if (e) { V.uSnare.value[i].set(bloomX(e.step, cx), bloomY(e.step, cy), e.age, e.v * live * (tw === 'arcs' ? 1.25 : 1)); crack += e.v * live * (1 - Math.exp(-e.age / 0.015)) * Math.exp(-e.age / 0.3); } else V.uSnare.value[i].set(0, 0, 0, 0);
    }
    for (let i = 0; i < 4; i++) {
      const e = picks.hat[i];
      if (e) V.uHat.value[i].set((hh(e.step, 14) - 0.5) * 1.5 * Math.max(1, aspect), (hh(e.step, 15) - 0.5) * 0.9 / Math.min(1, aspect), e.age, e.v * live); else V.uHat.value[i].set(0, 0, 0, 0);
    }
    for (let i = 0; i < 4; i++) {
      const e = picks.echo[i];
      if (e && e.n > 0) {
        // From its hit's place toward the centre, a step each repeat.
        const k = 1 - Math.pow(0.7, e.n), x0 = bloomX(e.src, cx), y0 = bloomY(e.src, cy);
        V.uEcho.value[i].set(x0 + (cx - x0) * k + 0.1 * e.pan, y0 + (cy - y0) * k + 0.05 * e.n, e.n, Math.floor(100 * Math.min(2, e.v * live * 1.5)) + Math.min(0.999, e.age / 4));
      } else V.uEcho.value[i].set(0, 0, 0, 0);
    }
    V.uPulse.value = Math.min(1.5, pulse); V.uSnap.value = Math.min(1.5, crack);
    let chord = 0;
    for (let i = 0; i < fs.events.length; i++) { const e = fs.events[i]; if (e.live && e.voice === CHORD && e.age < 2) chord += e.v * Math.exp(-e.age / 0.45); }
    V.uChord.value = Math.min(1.2, 0.55 * chord * live + 0.4 * X.ghostThrow);
    // The light turns with the chord, the short way round and never at once.
    const lightT = hh(0, 13) * TAU + 0.01 * flowT + 1.9 * F.chordIndex - 1.3 * Math.pow(F.chordTurn, 3) + 0.03 * flowT;
    if (snap) lightAz = lightT;
    else { let d = (lightT - lightAz) % TAU; if (d > Math.PI) d -= TAU; if (d < -Math.PI) d += TAU; lightAz += d * (1 - Math.exp(-real / 0.3)); }
    V.uLightAz.value = lightAz;
    // The visitors: one from the left side's height, one from the right's.
    const va = Math.min(1.3, Vs.melodica + Vs.voice + 0.7 * Vs.sigh + X.micPresence + 0.8 * X.newsPresence) * live, vb = Math.min(1.3, Vs.horn + Vs.siren + 0.6 * Vs.perc + 0.6 * Vs.drone + 0.5 * X.swell) * live;
    V.uVis.value[0].set(fol('visA', va, va > pose.visA ? 0.25 : 0.8), cy + 0.2, flowT * 0.5 + 1.0, 0.25);
    V.uVis.value[1].set(fol('visB', vb, vb > pose.visB ? 0.25 : 0.8), cy - 0.24, -flowT * 0.42 + 4.0, 0.4);

    // ---- the return's wave, and the rest of the light ----
    V.uWave.value.set(ds < 6 ? ds : 0, red || ds >= 6 ? 0 : dw * (0.4 + 0.6 * motion), 0, 0);
    V.uHeat.value = fol('heat', 0.5 * dw * Math.exp(-ds / 1.5) + 0.25 * F.peak, 0.1);
    // Never to black: the breath dims the field, the airlock leaves its colour.
    V.uGain.value = fol('gain', (1 - 0.4 * F.arrive * F.arrive) * (1 - 0.3 * breath) * (1 - 0.55 * F.airlockVoid) * (1 - 0.25 * X.spaceChop) * (0.55 + 0.45 * live) * (0.58 + 0.17 * fs.dyn), 0.1);
    V.uWashK.value = fol('washK', Math.max(washed, 0.6 * X.smear, 0.5 * F.inBreakdown * (1 - ten)), 0.8);
    V.uDust.value = 1 - 0.5 * pose.washK;
    V.uSoft.value = K.soft; V.uDetail.value = Math.min(1.5, K.detail);

    // ---- the near fold: how much of it this scene has, lifted by a held
    // bass note and by the build, tilted by the note's pitch ----
    V.uFore.value = fol('fore', (def.fore || 0) * pose.form * (1 - 0.6 * washed), 0.6);
    V.uRingK.value = fol('ringK', 1 + ((def.ring === undefined ? 1 : def.ring) - 1) * pose.form, 0.5);
    V.uFold.value.set(fol('foldY', 0.13 + 0.045 * pose.deep + 0.05 * ten - 0.03 * breath + (portrait ? 0.05 : 0), 0.18), fol('foldT', red ? 0 : 0.05 * pose.shift, 0.14));

    // ---- the scene's own ----
    S.fs = fs; S.F = F; S.X = X; S.N = N; S.K = K; S.real = real; S.snap = snap || !!sc.fresh; S.flowT = flowT; S.orb = orb; S.ten = ten; S.breath = breath; S.dw = dw; S.ds = ds;
    S.live = live; S.motion = motion; S.red = red; S.cx = cx; S.cy = cy; S.aspect = aspect; S.portrait = portrait; S.pulse = pulse; S.crack = crack; S.lightAz = lightAz; S.form = pose.form;
    S.pace = pace; S.scale = sig.scale || 1; S.tw = tw; S.genre = sig.world || ''; S.washed = washed; S.chord = V.uChord.value;
    sc.update(S);
    sc.fresh = false;
    first = false;
  }
  function beforeStep() {}
  function afterSteps() {}

  return { paint, init, attach, applySignature, update, resize, quality, beforeStep, afterSteps,
    get moodName() { return moodAt < 0 ? '' : MOODS[moodI][0]; }, get sceneName() { return SCENES[cur].name; }, get sceneId() { return SCENES[cur].id; },
    dispose() { if (dust) dust.dispose(); } };
}

// direct: drawn once, at the pixels it is shown at. steady: the glass does
// not pump for it. looks: plain until one is chosen.
const world = (id, name, only) => ({ id, name, genre: 'All', painted: true, direct: true, steady: true, looks: 'clear', create: () => create(only) });
export default world('flow', 'Flow', null);
// A world that is one scene and no other.
export const scene = id => { const s = SCENES.find(x => x.id === id); return world('flow_' + id, s.name, id); };
export const SCENE_LIST = SCENES.map(s => ({ id: s.id, name: s.name }));
