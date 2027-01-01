// Flow: a field of colour that grows an aperture and lets it go again.
// VISUALIZER_CREATIVE_DIRECTION.md is the brief; this is its first slice:
// the Chromatic Tide (a pure field) and the Orbital Lens (the Well, in
// colour), and the way from one to the other, in ONE cheap shader.
//
// The first rule is the frame rate (Eli, 2027-01-01: "we could make
// everything else simpler but we absolutely can't sacrifice 60fps"). So
// there is nothing here that costs by what is on the screen:
//   - no ray is stepped. The lens is one smooth bent path, and where it
//     meets the disc's plane is three Newton steps, the same everywhere;
//   - nothing has an outline that is found: every form is a smooth
//     function of place, so there is no ledge, no crease and no branch
//     whose two sides disagree (the "person" behind the tide's hole was
//     one: a far side that was there for some rays and not for others);
//   - the broad colour is sums of sines, not a small texture magnified
//     (that was the tide's angular room). The one texture is the dust,
//     read near the size it was made at;
//   - no canvas is kept: what an attack does is a function of its age.
//
// Colour is the subject. Five tones (a deep ground, a wash, a counter
// wash, a luminous heart, a coloured shadow) from one of twelve moods the
// track's seed deals; they are mixed in OKLab with the chroma kept, so
// two far hues meet in a colour and not in grey-brown. Nothing is black.
//
// `form` goes from 0 (the field alone) to 1 (the lens): the field is what
// the aperture bends, so the aperture grows out of it and sinks back.
// It follows the music: quiet, breakdown and wash are field; a build
// gathers the lens, the return throws it open, and a phrase may keep it.
//
// What the music does:
//   kick      a ring of displaced colour runs out from the aperture's place
//   bass      its note slides and tilts the strata; a held note deepens the ground
//   snare     a bloom of the heart's colour, one side then the other, that heals
//   hats      small catch-lights in the dust
//   chord     a glaze pours in from the side the light is on, and the light turns
//   throw     the bloom again, smaller and cooler, stepping toward the aperture
//   visitor   a ribbon of its own colour across the field while it plays
//   build     the lens gathers and tightens; the breath stops the flow and dims all but the crescent
//   fake      a slit of light across the aperture, and shut
//   return    one wide wave thrown outward, and the washes change places
//
// Every pose (lens, eye, tilt, balance) is followed by the time that
// passed, so nothing jumps on a return; an attack is read by its age, so
// it is there on the frame it sounds. Nothing is allocated in update().
import * as THREE from '../three.js';
import { KICK, SNARE, HAT, CHORD, ECHO } from '../director.js';

const VIEW = `precision highp float; varying vec2 vUv;
uniform sampler2D tFleck;
uniform float uAspect, uT, uForm, uLens, uFov, uSoft, uDetail, uGain, uWashK, uBal, uTilt, uShift, uRing, uSlit, uChord, uLightAz, uTight, uDeep, uDust, uOrb, uHeat;
uniform vec3 uO, uFwd, uRight, uUp;
uniform vec2 uCentre, uDir;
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
void main(){
  vec2 sp = (vUv - 0.5) * vec2(uAspect, 1.0) / min(uAspect, 1.0);
  vec2 p = sp - uCentre;
  float rp = max(length(p), 1e-4);
  // ---- the kick's rings and the return's wave: the picture itself is pushed ----
  float crest = 0.0, push = 0.0;
  for (int i = 0; i < 3; i++) {
    vec4 k = uKick[i];
    if (k.y <= 0.0) continue;
    float R = 0.04 + k.z * k.x, w = 0.05 + 0.13 * k.x, g = exp(-sq((rp - R) / w)), a = k.y * exp(-k.x / 0.5);
    push += g * a; crest += g * a * (0.4 + 0.6 * exp(-k.x / 0.12));
    // (There on the frame it sounds: a pocket of light where it lands.)
    crest += 0.7 * k.y * exp(-k.x / 0.09) * exp(-sq(rp / 0.2));
  }
  if (uWave.y > 0.0) {
    float R = 0.05 + 1.1 * uWave.x, w = 0.09 + 0.16 * uWave.x, g = exp(-sq((rp - R) / w)), a = uWave.y * exp(-uWave.x / 1.3);
    push += 1.8 * g * a; crest += 1.3 * g * a + uWave.y * exp(-uWave.x / 0.12) * exp(-sq(rp / 0.3));
  }
  vec2 pd = p - p / rp * push * 0.05;

  // ---- the lens: one smooth bent path from the eye ----
  vec3 rd = normalize(uFwd + (pd.x * uRight + pd.y * uUp) * uFov);
  float tc = -dot(uO, rd);
  vec3 C = uO + rd * tc;
  float rho = max(length(C), 1e-3);
  float lens = uLens * uForm;
  // What is behind the aperture is seen from further in (a point lens).
  vec2 f = pd * (1.0 - 2.1 * lens / max(rho * rho, 0.35)) + uCentre;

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
  // (Where two washes meet the pigment pools a little.)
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
  float emit = 0.02 * threads, dustK = 0.5 + 0.5 * seam;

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

  // ---- the aperture and its disc ----
  float dust2 = 0.0;
  if (uForm > 0.004) {
    vec3 Ch = C / rho;
    float bend = lens / max(rho, 0.6) / (1.0 + 0.07 * rho * rho);
    // The path: straight, then turned toward the hole round its nearest
    // point, smoothly (no corner in it, so none in the picture).
    const float W = 0.55;
    float tP = rd.y < -1e-4 ? -uO.y / rd.y : 1e5;
    float sl = rd.y - bend * Ch.y, t, slope;
    if (tP <= tc) { t = tP; slope = rd.y; }
    else { slope = sl; t = tc + C.y / max(-sl, 1e-3); }
    float hit = smoothstep(0.0, 0.06, -slope);
    t = min(t, 80.0);
    for (int i = 0; i < 3; i++) {
      float s = t - tc, rt = sqrt(s * s + W * W);
      float y = uO.y + rd.y * t - bend * Ch.y * 0.5 * (s + rt), dy = rd.y - bend * Ch.y * 0.5 * (1.0 + s / rt);
      t = clamp(t - y / min(dy, -0.02), 0.05, 90.0);
    }
    float s = t - tc, g = 0.5 * (s + sqrt(s * s + W * W));
    vec2 P = uO.xz + rd.xz * t - bend * Ch.xz * g;
    float r = max(length(P), 1e-3), lr = log(r), th = atan(P.y, P.x);
    // The shadow, in the shadow's colour: what passes too near is not seen.
    float clearK = smoothstep(0.92, 1.12 + 0.34 * uSoft, rho);
    float behind = smoothstep(-0.6, 0.4, s);
    vec3 dark = vec3(uTone[4].x * 0.55, uTone[4].yz * 0.8);
    c = mix(c, dark, uForm * (1.0 - clearK));
    emit *= mix(1.0, clearK, uForm);
    // Five ribbons going round, each at its own pace, with lanes between.
    float seen = hit * uForm * mix(1.0, clearK, behind) * smoothstep(0.0, 0.5, t) * (1.0 - smoothstep(9.0, 13.0, r));
    float dop = 0.72 + 0.4 * cos(th - uLightAz);
    float sum = 0.0, hot = 0.0, wr = 0.11 + 0.1 * uSoft;
    for (int i = 0; i < 5; i++) {
      float fi = float(i), R = (1.75 + 0.55 * fi + 0.32 * fi * fi) * uTight, om = uOrb * pow(R, -1.5) * 1.6;
      float n = 2.0 + floor(fi * 0.75);
      float lw = lr + 0.07 * sin(3.0 * th - 2.0 * om * 1.0 + fi * 2.1 + uT * 0.07) - log(R);
      float I = exp(-sq(lw / (wr * (1.0 + 0.25 * fi))));
      I *= 0.5 + 0.5 * sin(n * (th - om) + fi * 1.7 + 1.4 * sin(th + fi + uT * 0.05));
      float a = 1.5 * I * seen * dop * (1.0 - 0.1 * fi);
      vec3 tone = i == 0 ? mix(uTone[3], uTone[1], 0.35) : (i == 1 || i == 3) ? uTone[1] : i == 2 ? uTone[2] : mix(uTone[2], uTone[3], 0.3);
      tone.x += 0.1;
      c = lmix(c, tone, min(1.0, a));
      sum += a; if (i == 0) hot = a;
    }
    // The lanes between: the shadow's tint, never black.
    float disc = smoothstep(1.3, 2.0, r) * (1.0 - smoothstep(5.5, 9.5, r));
    c = lmix(c, uTone[4], 0.4 * seen * disc * (1.0 - min(1.0, sum)));
    emit += hot * (0.3 + 0.5 * uRing + 0.5 * uHeat) + sum * (0.1 + 0.2 * uHeat);
    // The dust on the ribbons, carried round (faded where it would be
    // close to the eye and large).
    vec2 rot = vec2(cos(uOrb * 0.25), sin(uOrb * 0.25));
    dust2 = texture2D(tFleck, vec2(rot.x * P.x + rot.y * P.y, -rot.y * P.x + rot.x * P.y) * 0.42).r * min(1.0, sum) * smoothstep(2.5, 6.0, t) * uDetail;
    // The crescent: the aperture's own light, on the side the light is.
    vec2 cs = vec2(dot(C, uRight), dot(C, uUp));
    float sd2 = 0.5 + 0.5 * cos(atan(cs.y, cs.x) - uLightAz * 0.5 - 0.6);
    float rg = (rho - 1.1) / (0.1 + 0.18 * uSoft);
    emit += uForm * uRing * exp(-rg * rg) * (0.25 + 1.2 * pow(sd2, 2.4)) * (1.0 + uChord);
    // The fake's slit: light across the aperture, and shut.
    emit += uForm * 1.4 * uSlit * exp(-sq((p.y - 0.03 * sin(p.x * 5.0 + 1.0)) / (0.02 + 0.03 * uSoft))) * exp(-sq(p.x / 0.55));
    dustK *= mix(1.0, clearK, uForm);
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

// Twelve moods. Each: the deep ground, the wash, the counter wash, the
// luminous heart, the coloured shadow, as OKLCH (lightness, chroma, hue).
const MOODS = [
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
];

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

function create() {
  const u = v => ({ value: v }), v4s = n => Array.from({ length: n }, () => new THREE.Vector4()), v3s = n => Array.from({ length: n }, () => new THREE.Vector3());
  const V = {
    tFleck: u(null), uT: u(0), uForm: u(0), uLens: u(1), uFov: u(0.93), uSoft: u(0.5), uDetail: u(1), uGain: u(1), uWashK: u(0), uBal: u(0), uTilt: u(0), uShift: u(0),
    uRing: u(0.5), uSlit: u(0), uChord: u(0), uLightAz: u(0), uTight: u(1), uDeep: u(0), uDust: u(1), uOrb: u(0), uHeat: u(0),
    uO: u(new THREE.Vector3(9, 2, 0)), uFwd: u(new THREE.Vector3(-1, 0, 0)), uRight: u(new THREE.Vector3(0, 0, 1)), uUp: u(new THREE.Vector3(0, 1, 0)),
    uCentre: u(new THREE.Vector2()), uDir: u(new THREE.Vector2(1, 0)), uTone: u(v3s(5)),
    uKick: u(v4s(3)), uSnare: u(v4s(3)), uEcho: u(v4s(4)), uHat: u(v4s(4)), uVis: u(v4s(2)), uWave: u(new THREE.Vector4(0, 0, 0, 0)),
  };
  // No canvas is kept (no `advect`): the view is the whole of it.
  const paint = { size: [2, 2], rate: 60, view: { fragment: VIEW, uniforms: V } };
  let ctx = null, tw = '', sig = null, aspect = 1.6, dust = null, seed = 1, first = true;
  let flowT = 0, orb = 0, lightAz = 0, moodAt = -1;
  // What is followed from frame to frame: every pose, so none can jump.
  const pose = { form: 0, lens: 1, tight: 1, el: 0.2, dist: 9.5, roll: 0, cx: 0, cy: 0.05, dirA: 0, bal: 0, tilt: 0, shift: 0, deep: 0, gain: 1, ring: 0.5, washK: 0, heat: 0, visA: 0, visB: 0 };
  const tones = new Float32Array(15), tonesT = new Float32Array(15);
  const comp = { at: -1, v: new Float32Array(8) };
  const picks = { kick: [null, null, null], snare: [null, null, null], hat: [null, null, null, null], echo: [null, null, null, null] };

  function init(c) {
    ctx = c; aspect = c.aspect || 1.6; seed = c.seed || 1;
    dust = dustTexture(7);
    V.tFleck.value = dust;
    applySignature(c.signature);
  }
  function quality() {}
  function applySignature(s) { sig = s || { pace: 1, scale: 1, twist: '' }; tw = sig.twist || ''; }
  function resize(w, h) { aspect = w / h; }

  const hh = (n, k) => { const x = Math.sin((seed % 9973) * 0.731 + n * 127.1 + k * 311.7) * 43758.5453; return x - Math.floor(x); };
  // The mood: the track's seed deals it, and it is glided to.
  function mood() {
    if (moodAt === seed) return;
    moodAt = seed;
    const m = MOODS[Math.floor(hh(0, 60) * MOODS.length) % MOODS.length];
    for (let i = 0; i < 5; i++) { const [L, C, H] = m[i + 1], a = H * Math.PI / 180; const C2 = C * (i === 3 ? 1.15 : 1.5); tonesT[i * 3] = L; tonesT[i * 3 + 1] = C2 * Math.cos(a); tonesT[i * 3 + 2] = C2 * Math.sin(a); }
  }
  // The arrangement, dealt for each phrase of sixteen bars and eased into
  // over its first four: where the aperture sits, how the eye stands, which
  // way the strata lie, which wash leads, and whether the phrase is a
  // field or a lens.
  const dealt = (n, k) => {
    n = Math.max(0, n);
    switch (k) {
      case 0: return (hh(n, 0) - 0.5) * 0.62;                 // the aperture, across
      case 1: return -0.04 + 0.2 * hh(n, 1);                 // and up
      case 2: return 0.13 + 0.17 * hh(n, 2);                 // the eye's height over the disc (an angle)
      case 3: return 7.4 + 2.6 * hh(n, 3);                   // how far
      case 4: return (hh(n, 4) - 0.5) * 0.5;                 // the roll
      case 5: { let a = hh(0, 5) * TAU; for (let i = 1; i <= n; i++) a += (hh(i, 5) - 0.5) * 2.2; return a; }   // which way the strata lie
      case 6: return (hh(n, 6) - 0.5) * 1.1;                 // which wash leads
      default: return n === 0 ? 0 : hh(n, 7) < 0.42 ? 0.12 : 1;   // field, or lens
    }
  };
  function compose(barF, pin) {
    if (pin && comp.at >= 0) return;
    const ph = ctx.reduced ? 0 : Math.floor(Math.max(0, barF) / 16), t = ctx.reduced ? 1 : smooth((Math.max(0, barF) - ph * 16) / 4);
    for (let k = 0; k < 8; k++) { const a = dealt(ph - 1, k), b = dealt(ph, k); comp.v[k] = a + (b - a) * t; }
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
  // Where a backbeat's bloom is: one side of the aperture, then the other.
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

    // ---- the colour ----
    mood();
    const kc = snap ? 1 : 1 - Math.exp(-real / 2.5);
    for (let i = 0; i < 15; i++) tones[i] += (tonesT[i] - tones[i]) * kc;
    // The whole palette turns a little with the key and with the minutes.
    const hue = (F.harmonicHue + (F.chordIndex % 3 - 1) * 5) * Math.PI / 180 + 0.2 * Math.sin(fs.t * 0.021) + 0.1 * Math.sin(fs.t * 0.057 + 1.3);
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

    // ---- field or lens ----
    compose(fs.barF, K.pin);
    const cv = comp.v, portrait = aspect < 1;
    let formT = Math.max(cv[7], ten, smooth(F.peak * 1.5), dw > 0 && ds < 24 ? 1 : 0);
    formT *= (1 - 0.88 * F.inBreakdown * (1 - ten)) * (1 - washed) * (1 - F.airlockVoid) * (0.25 + 0.75 * live);
    if (K.form !== undefined && K.form >= 0) formT = K.form;
    fol('form', formT, formT > pose.form ? 1.1 : 2.6);
    V.uForm.value = pose.form;
    V.uLens.value = fol('lens', 1 + 0.45 * ten, 0.2);
    V.uTight.value = fol('tight', 1 - 0.16 * ten + 0.12 * dw * Math.exp(-ds / 2.5), 0.22);

    // ---- where the eye stands ----
    const want = (N.bassPitch - 0.5) * 2 + 0.6 * N.bassSlideLean;
    fol('shift', red ? 0 : want * motion, 0.1);
    fol('deep', N.bassHold * live, N.bassHold * live > pose.deep ? 0.05 : 0.5);
    const el = fol('el', Math.max(0.07, cv[2] - 0.07 * ten), 0.25), dist = fol('dist', cv[3] * (portrait ? 1.5 : 1) * ((sig.scale || 1) > 1.2 ? 1.2 : 1), 0.4);
    const az = hh(0, 13) * TAU + (red ? 0 : 0.01 * flowT), roll = fol('roll', red ? 0 : cv[4] + 0.09 * pose.shift, 0.18);
    const ce = Math.cos(el), ox = dist * Math.cos(az) * ce, oy = dist * Math.sin(el), oz = dist * Math.sin(az) * ce;
    V.uO.value.set(ox, oy, oz);
    const fx = -ox / dist, fy = -oy / dist, fz = -oz / dist;
    V.uFwd.value.set(fx, fy, fz);
    // right = forward x up (of the world), up = right x forward; then the roll.
    const rl = Math.hypot(fz, fx), rx = -fz / rl, rz = fx / rl, ux = -rz * fy, uy = rz * fx - rx * fz, uz = rx * fy;
    const cr = Math.cos(roll), sr = Math.sin(roll);
    V.uRight.value.set(rx * cr + ux * sr, uy * sr, rz * cr + uz * sr);
    V.uUp.value.set(ux * cr - rx * sr, uy * cr, uz * cr - rz * sr);
    const cx = fol('cx', cv[0] * (portrait ? 0.35 : 1), 0.5) + 0.012 * Math.sin(flowT * 0.09), cy = fol('cy', cv[1] + (portrait ? 0.12 : 0), 0.5) + 0.01 * Math.cos(flowT * 0.07);
    V.uCentre.value.set(cx, cy);
    const dirA = cv[5] * 0.35 + 0.006 * flowT;
    V.uDir.value.set(Math.cos(dirA), Math.sin(dirA));
    // The return changes the washes' places.
    V.uBal.value = fol('bal', cv[6] + (dw > 0 && ds < 24 ? 0.5 * dw : 0) - 0.3 * F.inBreakdown, 0.9);
    V.uTilt.value = fol('tilt', red ? 0 : 0.16 * pose.shift, 0.14);
    V.uShift.value = pose.shift; V.uDeep.value = pose.deep;

    // ---- the attacks, each by its age ----
    pick(fs, KICK, picks.kick, 1.8); pick(fs, SNARE, picks.snare, 2.6); pick(fs, HAT, picks.hat, 0.5); pick(fs, ECHO, picks.echo, 2.6);
    const half = 1 - 0.3 * F.half, kamp = live * half * (red ? 0.5 : 0.4 + 0.6 * motion);
    for (let i = 0; i < 3; i++) {
      const e = picks.kick[i];
      if (e) V.uKick.value[i].set(e.age, e.v * kamp, red ? 0 : 0.95, 0); else V.uKick.value[i].set(0, 0, 0, 0);
    }
    for (let i = 0; i < 3; i++) {
      const e = picks.snare[i];
      if (e) V.uSnare.value[i].set(bloomX(e.step, cx), bloomY(e.step, cy), e.age, e.v * live * (tw === 'arcs' ? 1.25 : 1)); else V.uSnare.value[i].set(0, 0, 0, 0);
    }
    for (let i = 0; i < 4; i++) {
      const e = picks.hat[i];
      if (e) V.uHat.value[i].set((hh(e.step, 14) - 0.5) * 1.5 * Math.max(1, aspect), (hh(e.step, 15) - 0.5) * 0.9 / Math.min(1, aspect), e.age, e.v * live); else V.uHat.value[i].set(0, 0, 0, 0);
    }
    for (let i = 0; i < 4; i++) {
      const e = picks.echo[i];
      if (e && e.n > 0) {
        // From its hit's place toward the aperture, a step each repeat.
        const k = 1 - Math.pow(0.7, e.n), x0 = bloomX(e.src, cx), y0 = bloomY(e.src, cy);
        V.uEcho.value[i].set(x0 + (cx - x0) * k + 0.1 * e.pan, y0 + (cy - y0) * k + 0.05 * e.n, e.n, Math.floor(100 * Math.min(2, e.v * live * 1.5)) + Math.min(0.999, e.age / 4));
      } else V.uEcho.value[i].set(0, 0, 0, 0);
    }
    let chord = 0;
    for (let i = 0; i < fs.events.length; i++) { const e = fs.events[i]; if (e.live && e.voice === CHORD && e.age < 2) chord += e.v * Math.exp(-e.age / 0.45); }
    V.uChord.value = Math.min(1.2, 0.55 * chord * live + 0.4 * X.ghostThrow);
    // The light turns with the chord, the short way round and never at once.
    const lightT = az + 1.9 * F.chordIndex - 1.3 * Math.pow(F.chordTurn, 3) + 0.03 * flowT;
    if (snap) lightAz = lightT;
    else { let d = (lightT - lightAz) % TAU; if (d > Math.PI) d -= TAU; if (d < -Math.PI) d += TAU; lightAz += d * (1 - Math.exp(-real / 0.3)); }
    V.uLightAz.value = lightAz;
    // The visitors: one from the left side's height, one from the right's.
    const va = Math.min(1.3, Vs.melodica + Vs.voice + 0.7 * Vs.sigh + X.micPresence + 0.8 * X.newsPresence) * live, vb = Math.min(1.3, Vs.horn + Vs.siren + 0.6 * Vs.perc + 0.6 * Vs.drone + 0.5 * X.swell) * live;
    V.uVis.value[0].set(fol('visA', va, va > pose.visA ? 0.25 : 0.8), cy + 0.2, flowT * 0.5 + 1.0, 0.25);
    V.uVis.value[1].set(fol('visB', vb, vb > pose.visB ? 0.25 : 0.8), cy - 0.24, -flowT * 0.42 + 4.0, 0.4);

    // ---- the return's wave, the fake's slit, and the rest of the light ----
    V.uWave.value.set(ds < 6 ? ds : 0, red || ds >= 6 ? 0 : dw * (0.4 + 0.6 * motion), 0, 0);
    const fsec = F.fakeSecs;
    V.uSlit.value = fsec < 4 ? (1 - Math.exp(-fsec / 0.03)) * Math.exp(-fsec / 0.3) : 0;
    V.uRing.value = fol('ring', (0.4 + 0.5 * ten + 0.9 * breath) * (1 - 0.5 * washed), 0.12);
    V.uHeat.value = fol('heat', 0.5 * dw * Math.exp(-ds / 1.5) + 0.25 * F.peak, 0.1);
    // Never to black: the breath dims the field, the airlock leaves its colour.
    V.uGain.value = fol('gain', (1 - 0.4 * F.arrive * F.arrive) * (1 - 0.3 * breath) * (1 - 0.55 * F.airlockVoid) * (1 - 0.25 * X.spaceChop) * (0.55 + 0.45 * live) * (0.58 + 0.17 * fs.dyn), 0.1);
    V.uWashK.value = fol('washK', Math.max(washed, 0.6 * X.smear, 0.5 * F.inBreakdown * (1 - ten)), 0.8);
    V.uDust.value = 1 - 0.5 * pose.washK;
    V.uSoft.value = K.soft; V.uDetail.value = Math.min(1.5, K.detail);
    first = false;
  }
  function beforeStep() {}
  function afterSteps() {}

  return { paint, init, applySignature, update, resize, quality, beforeStep, afterSteps, get moodName() { return moodAt < 0 ? '' : MOODS[Math.floor(hh(0, 60) * MOODS.length) % MOODS.length][0]; }, dispose() { if (dust) dust.dispose(); } };
}

// direct: drawn once, at the pixels it is shown at. steady: the glass does
// not pump for it. looks: plain until one is chosen.
export default { id: 'flow', name: 'Flow (field and lens)', genre: 'All', painted: true, direct: true, steady: true, looks: 'clear', create };
