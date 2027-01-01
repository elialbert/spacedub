// The Optical Desk: a dub mixing desk for light.
// VISUALIZER_OPTICAL_DESK_SPEC.md is the brief, and
// VISUALIZER_OPTICAL_DESK_V2_SPEC.md what his first sight of it asked for
// ("too static it should actually flow sort of lava lamp style", the
// melodies "way too subtle", the hats' flashing "too distracting", the
// bass "a hole in the center"). Four things:
//
//   THE TRACK PLATE (the dry tape). When a riddim begins, two small draws
//   paint a picture of that track and nothing else: its colour (tPlate,
//   OKLab) and its lie of the land (tField: which way its currents run,
//   how near each place is, where two washes meet). Both come from the
//   score: the seed, the root and mode, the chord's intervals, the bass
//   line's own contour, the skeleton, the tempo and how busy it is.
//
//   THE LIQUID. The plate is never seen still. Three slow swells cross it;
//   six bodies of heat drift in it as a lamp's wax does (warm ones rise,
//   cool at the top, sink), each a soft lens that carries the paint under
//   it along. Nothing of them is drawn on top: they are the painting,
//   bent and warmed. How fast it all turns is the melody's: the chords,
//   the visitors, the middle of the sound.
//
//   THE WET RETURN (canvas.js, at its own sixty steps a second). Only
//   what has time in it is laid there: the snare's bloom, an echo's
//   repeats, a visitor's ink, a faint trace of the kick's crest. It is
//   carried along the plate's currents and by the bodies, cools, and fades.
//
//   THE SPARKS (one draw over the picture). The hats, the hand drums, a
//   struck spring and a return throw small soft lights that float above
//   the liquid. Nothing flashes the painting itself.
//
//   The desk, a channel at a time:
//     bass     the two heavy bodies swell and ride its pitch; the plate bends along its currents
//     kick     every body heaves at once, and a soft ring leaves the heaviest (wherever it has drifted)
//     snare    a short curved shear on its side, and a bloom into the wet
//     hat      rain on the liquid: each one a ring spreading from where it fell, a dot of ink in the wet and a
//              few sparks; they fall along a figure that the track's section chooses (so the pattern is seen
//              as a pattern); an open one is wider and slower; and the whole surface shivers finely with them
//     stab     a glaze of the heart's light across the relief and the bodies, and heat into two of them
//     skank    chroma along the seams and the bodies' rims, left then right
//     organ    a glow inside the bodies
//     echo     the wet itself: repeats stepping inward, and how long it stays
//     spring   a fine ripple, like a struck tray of water, and a scatter of sparks
//     chamber  the wet spreads to mist; a freeze holds it, frosted
//     visitors each its own ink in the wet, and each takes hold of a body
//   A channel that is out does nothing: the desk's own fader and cut say
//   so at once (fs.live.gate), and a hit is never waited on a meter for.
//
//   PITCH is a place and a colour. Across the frame by the circle of
//   fifths from the track's root (the root in the middle, a fifth a step
//   to the right), up the frame by how high. The bass's heavy body goes to
//   each note's place as it sounds, and the second follows to where the
//   last one was; the two chord bodies go to the chord's; the lead's go up
//   and down with the tune as it is heard (fs.audio: the browser version
//   only), and each new note of it is a mote and a dot of ink at its
//   height, across the frame by where the bar is. Each body's colour is
//   turned by its note.
//
//   THE TRACK'S SECTIONS move it (his: "it also just goes sort of in a
//   circle"). Each block of the plan looks at another part of the plate
//   (a glide, quick at a return), a little nearer or further; its bodies
//   have other homes; its current is a turn or none and a strain whose
//   axis every change of chord swings a quarter round; and its hats fall
//   along another figure. And every hit shoves the bodies: the snare away
//   from its side, the kick outward, a stab along the chord's light, a
//   skank side to side.
//
// The frame rate is the first rule. The view is a handful of texture
// reads, one loop of six with no texture in it and none longer; the plate
// is painted once a track; nothing is stepped, nothing is allocated in
// update().
import * as THREE from '../three.js';
import { KICK, SNARE, HAT, CHORD, ECHO, BASS, tail } from '../director.js';
import { MOODS, LEAN } from './11_flow.js';

const ASP = 16 / 9, TAU = Math.PI * 2;
const c01 = x => x < 0 ? 0 : x > 1 ? 1 : x;
const smooth = x => { x = c01(x); return x * x * (3 - 2 * x); };

const VERT = 'varying vec2 vUv; void main(){ vUv = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }';
const LAB = `
#define TAU 6.2831853
#define PI 3.14159265
#define ASP 1.7777778
float sq(float x){ return x * x; }
vec3 rgb(vec3 c){
  vec3 lms = vec3(c.x + 0.3963377774 * c.y + 0.2158037573 * c.z, c.x - 0.1055613458 * c.y - 0.0638541728 * c.z, c.x - 0.0894841775 * c.y - 1.2914855480 * c.z);
  lms = lms * lms * lms;
  return max(vec3(4.0767416621 * lms.x - 3.3077115913 * lms.y + 0.2309699292 * lms.z, -1.2684380046 * lms.x + 2.6097574011 * lms.y - 0.3413193965 * lms.z, -0.0041960863 * lms.x - 0.7034186147 * lms.y + 1.7076147010 * lms.z), vec3(0.0));
}
// A phone held upright sees the plate turned a quarter, so that it has as
// much of the painting as a wide screen has (it had a sliver, magnified).
// toP: the frame's directions into the plate's; fromP: the plate's into the frame's.
uniform float uTurn;
vec2 toP(vec2 s){ return uTurn > 0.5 ? vec2(s.y, -s.x) : s; }
vec2 fromP(vec2 v){ return uTurn > 0.5 ? vec2(-v.y, v.x) : v; }
vec3 lmix(vec3 a, vec3 b, float t){
  vec3 c = mix(a, b, t);
  float want = mix(length(a.yz), length(b.yz), t), got = length(c.yz);
  c.yz *= mix(1.0, want / max(got, 0.03), 0.65 * step(0.0, want - got));
  return c;
}
`;

// ---- the plate: painted once a track ----
// Every archetype is a chart (T along the currents, S across the strata)
// that closes on itself over the plate, so the plate has no edge: the desk
// may look at any part of it. uPass 0 writes the colour (OKLab, the heart's
// share in alpha); 1 writes the field (the current, the nearness, the seam).
const BAKE = `precision highp float; varying vec2 vUv;
uniform sampler2D tPhrase;
uniform vec3 uTone[5];
uniform vec4 uHarm, uN, uPh, uBassK, uDna;
uniform vec2 uFocal, uDirI, uPx;
uniform float uArch, uAsym, uPass, uBal;
${LAB}
// The bass line, read smoothly and round its loop.
float contour(float x){ return texture2D(tPhrase, vec2(x, 0.5)).r; }
void plate(vec2 uv, out vec3 c, out float depth, out float seam, out float heart){
  float S, T, fPool = 0.0, fGlow = 0.0, fTrough = 0.0, fNear = 0.0, fVeil = 0.0, cross = 0.0;
  float sinu = uBassK.z, amp = 0.12 + 0.12 * uBassK.w, calm = 1.0;
  if (uArch < 0.5) {
    // The stratified horizon: wide washes, a deep lower basin, a veiled light above.
    float x = uv.x + 0.05 * sin(TAU * uv.y + uPh.z);
    S = uv.y + amp * (contour(x + uAsym) - 0.5) + (0.02 + 0.05 * sinu) * sin(TAU * (2.0 * uv.x + uv.y) + uPh.y);
    T = uv.x + (0.04 + 0.08 * sinu) * sin(TAU * uv.y * 2.0 + uPh.w);
    float hz = exp(-sq(sin(PI * (S - uFocal.y - 0.16)) / 0.2));
    float bs = exp(-sq(sin(PI * (S - uFocal.y + 0.22)) / 0.34));
    fGlow = 0.75 * hz; fPool = 0.55 * bs; fNear = 0.22 * hz - 0.28 * bs;
  } else if (uArch < 1.5) {
    // The tidal eddy: currents winding in toward an eye off centre, one arm
    // of it lit and one in shade. (It was a basin with a dark pool at its
    // middle: "the bass being a hole in the center" was partly this.)
    // (Round as far as the eye goes, and still closing on itself at the plate's edge.)
    vec2 d = fract(uv - uFocal + 0.5) - 0.5, ad = abs(d);
    vec2 over = max(ad - 0.3, vec2(0.0));
    vec2 g = sign(d) * (ad - over * over / 0.4);
    vec2 e1 = vec2(g.x * ASP, g.y), e2 = vec2(sin(TAU * d.x) * ASP, sin(TAU * d.y)) / TAU;
    vec2 e = mix(e1, e2, smoothstep(0.28, 0.47, max(ad.x, ad.y)));
    float R = length(e1);
    float ang = atan(e.y, e.x) / TAU;
    float sw = (0.6 + 1.2 * sinu) * (uAsym > 0.5 ? 1.0 : -1.0);
    T = ang + sw * R;
    S = 1.25 * R + ang + amp * (contour(ang + 0.5 * sw * R) - 0.5) + 0.04 * sin(TAU * 2.0 * ang + uPh.y + 5.0 * R);
    float arm = sin(TAU * (ang - 0.9 * R) + uPh.z);
    fGlow = 0.5 * smoothstep(0.1, 0.9, arm) * exp(-sq((R - 0.22) / 0.16));
    fPool = 0.5 * smoothstep(0.2, 0.95, -arm) * exp(-sq((R - 0.3) / 0.14));
    fTrough = 0.45 * smoothstep(0.3, 1.0, -arm) * exp(-sq((R - 0.42) / 0.1));
    fNear = 0.16 * arm * exp(-sq((R - 0.25) / 0.2));
    // (Its eye is one calm lit wash: every colour met there at a point.
    // The waves die away into it, so the currents do not spin there either.)
    float eye = exp(-sq(R / 0.13));
    calm = 1.0 - eye; cross = 1.6 * eye; fGlow += 0.12 * eye; fNear += 0.28 * eye;
  } else if (uArch < 2.5) {
    // The braided currents: two families of bands folding across each other.
    float a = dot(uv, uDirI), b = dot(uv, vec2(-uDirI.y, uDirI.x));
    S = a + (0.09 + 0.1 * sinu) * sin(TAU * b + uPh.y + 1.2 * sin(TAU * a + uPh.z)) + amp * (contour(b + uAsym) - 0.5);
    T = b + 0.12 * sin(TAU * a + uPh.w);
    float w2 = sin(TAU * T + 1.4 * sin(TAU * S + uPh.x));
    cross = 0.55 * w2; fGlow = 0.4 * smoothstep(0.3, 1.0, w2) * smoothstep(0.0, 1.0, sin(TAU * S + uPh.y));
    fNear = 0.12 * w2;
  } else {
    // The layered veils: arcs of thin colour over one another, and curtains on the slant.
    S = uv.y + 0.2 * sin(TAU * (uv.x + 0.12 * sin(TAU * uv.y + uPh.z)) + uPh.y) + amp * (contour(uv.x + uAsym) - 0.5);
    T = uv.x + uv.y + 0.16 * sin(TAU * (uv.y + 0.1 * sin(TAU * uv.x)) + uPh.w);
    for (int i = 0; i < 3; i++) {
      float fi = float(i);
      fVeil += (0.5 - 0.1 * fi) * exp(-sq(sin(PI * (S - 0.31 * fi - uAsym + 0.13 * sin(TAU * T + 2.1 * fi + uPh.x))) / (0.16 + 0.05 * fi)));
    }
    fNear = 0.16 * (fVeil - 0.4); fGlow = 0.25 * smoothstep(0.5, 1.1, fVeil);
  }
  // The chord's intervals set how far one wave bends another.
  float h1 = 0.5 + 0.7 * (uHarm.y - 1.0), h2 = 0.7 + 0.9 * (uHarm.z - 1.0), busy = 1.0 - uDna.w;
  float s1 = sin(TAU * uN.x * S + uPh.x + h1 * sin(TAU * uN.y * T + uPh.y));
  float s2 = sin(TAU * uN.y * T + uPh.z + h2 * sin(TAU * uN.x * S + uPh.w) + 0.6 * sin(TAU * (T + S) + uPh.x));
  float s3 = sin(TAU * (uN.z * T - uN.x * S) + 1.2 * s1 + 1.7 * uPh.y);
  float s4 = sin(TAU * uN.w * T + 2.0 * s2 + 2.3 * uPh.z) * sin(TAU * (uN.w + 1.0) * S + 2.0 * s1 + 1.3 * uPh.w);
  s1 *= calm; s2 *= calm; s3 *= calm; s4 *= calm;
  float wd = 0.3;
  float wash = smoothstep(-wd, wd, s1 + (0.2 + 0.25 * busy) * s3 + 0.12 * busy * s4 + cross + uBal);
  float pool = smoothstep(0.1, 0.1 + 2.0 * wd, s2 * 0.75 + 0.3 * s1 * s3 - 0.12 * s4 + uDna.x);
  pool = 1.0 - (1.0 - 0.8 * pool) * (1.0 - fPool);
  float trough = smoothstep(0.25, 0.25 + 1.6 * wd, -s2 * 0.8 + 0.3 * s3);
  trough = 1.0 - (1.0 - 0.8 * trough) * (1.0 - fTrough);
  float glow = smoothstep(0.55, 1.0, 0.5 + 0.5 * s1 * s2 + 0.2 * s4);
  glow = 1.0 - (1.0 - glow) * (1.0 - fGlow);
  float sm = 1.0 - abs(2.0 * wash - 1.0);
  c = lmix(uTone[2], uTone[1], wash);
  c = lmix(c, uTone[0], pool * 0.82);
  c = lmix(c, uTone[4], trough * 0.55);
  c = lmix(c, mix(uTone[1], uTone[3], 0.5), 0.4 * min(1.0, fVeil));
  c = lmix(c, uTone[3], glow * 0.32);
  // Where two washes meet the pigment pools, and the hue splits a little.
  float edge = smoothstep(0.35, 1.0, sm) * smoothstep(0.5, 0.0, wash);
  c.x *= 1.0 - 0.16 * edge + 0.05 * s4;
  c.yz *= 1.0 + 0.3 * edge + 0.12 * s3;
  float ir = uDna.z * sm * sm * (wash - 0.5) * 2.2, ci = cos(ir), si = sin(ir);
  c.yz = vec2(c.y * ci - c.z * si, c.y * si + c.z * ci);
  // Marbled sediment.
  float sed = sin(TAU * 3.0 * uN.w * T + 3.0 * s3 + 2.0 * s2) * sin(TAU * (2.0 * uN.w + 1.0) * S + 3.0 * s1);
  c.x *= 1.0 + 0.07 * uDna.y * sed * (0.4 + sm) * calm;
  float dz = 0.26 * s1 + 0.1 * s3 - 0.3 * pool + 0.18 * glow + 0.1 * wash - 0.12 * trough + fNear + 0.1;
  depth = 0.5 + 0.5 * dz / (0.55 + abs(dz));
  seam = max(smoothstep(0.25, 0.95, sm), 0.6 * (1.0 - abs(2.0 * pool - 1.0)));
  heart = glow;
}
void main(){
  vec3 c, c2; float dp, sm, ht, dx, dy, t1, t2;
  plate(vUv, c, dp, sm, ht);
  if (uPass < 0.5) { gl_FragColor = vec4(c.x, c.yz + 0.5, ht); return; }
  plate(vUv + vec2(uPx.x, 0.0), c2, dx, t1, t2);
  plate(vUv + vec2(0.0, uPx.y), c2, dy, t1, t2);
  // The current runs along the contours of nearness.
  vec2 g = vec2((dx - dp) / (uPx.x * ASP), (dy - dp) / uPx.y);
  vec2 v = vec2(g.y, -g.x) * 0.3;
  v /= max(1.0, length(v));
  gl_FragColor = vec4(0.5 + 0.5 * v, dp, sm);
}`;

// A picture from outside (setPlateTexture): its colour into OKLab, then
// its field found from that: the blurred lightness is the nearness, the
// current runs along it, and the seams are where the lightness turns.
const DERIVE = `precision highp float; varying vec2 vUv;
uniform sampler2D tSrc; uniform vec2 uPx; uniform float uPass;
vec3 lab(vec3 c){
  vec3 lms = vec3(0.4122214708 * c.r + 0.5363325363 * c.g + 0.0514459929 * c.b, 0.2119034982 * c.r + 0.6806995451 * c.g + 0.1073969566 * c.b, 0.0883024619 * c.r + 0.2817188376 * c.g + 0.6299787005 * c.b);
  lms = pow(max(lms, vec3(0.0)), vec3(1.0 / 3.0));
  return vec3(0.2104542553 * lms.x + 0.7936177850 * lms.y - 0.0040720468 * lms.z, 1.9779984951 * lms.x - 2.4285922050 * lms.y + 0.4505937099 * lms.z, 0.0259040371 * lms.x + 0.7827717662 * lms.y - 0.8086757660 * lms.z);
}
float L(vec2 uv){ return texture2D(tSrc, uv).r; }
float wide(vec2 uv, float r){ vec2 o = uPx * r; return 0.2 * (L(uv) + L(uv + vec2(o.x, 0.0)) + L(uv - vec2(o.x, 0.0)) + L(uv + vec2(0.0, o.y)) + L(uv - vec2(0.0, o.y))); }
void main(){
  if (uPass < 0.5) {
    vec3 c = lab(pow(texture2D(tSrc, vUv).rgb, vec3(2.2)));
    gl_FragColor = vec4(c.x, c.yz + 0.5, smoothstep(0.62, 0.9, c.x)); return;
  }
  float r = 5.0, e = wide(vUv, r);
  vec2 g = vec2(wide(vUv + vec2(uPx.x * r, 0.0), r) - wide(vUv - vec2(uPx.x * r, 0.0), r), wide(vUv + vec2(0.0, uPx.y * r), r) - wide(vUv - vec2(0.0, uPx.y * r), r));
  vec2 v = vec2(g.y, -g.x) * 6.0; v /= max(1.0, length(v));
  vec2 f = vec2(L(vUv + vec2(uPx.x * 1.5, 0.0)) - L(vUv - vec2(uPx.x * 1.5, 0.0)), L(vUv + vec2(0.0, uPx.y * 1.5)) - L(vUv - vec2(0.0, uPx.y * 1.5)));
  gl_FragColor = vec4(0.5 + 0.5 * v, smoothstep(0.15, 0.85, e), smoothstep(0.02, 0.16, length(f)));
}`;

// ---- the wet return: one step of it ----
const ADVECT = `precision highp float; varying vec2 vUv;
uniform sampler2D tPrev, tFieldA, tFieldB;
uniform vec2 uTexel, uCentre, uOrigin;
uniform float uDt, uFloor, uAsp, uMix, uZoom, uVel, uCurl, uKeep, uDiff, uCoolK, uClear, uT, uPercSeed, uCarry, uTunnel;
uniform vec2 uPanV;
uniform vec4 uCrop, uDep[8], uRing[3], uBlob[6], uBlobV[6], uVisP[6];
uniform vec3 uCool, uDepC[8], uVisC[6], uHeartC;
uniform float uVis[6];
${LAB}
float hash(vec2 p){ return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
void main(){
  vec2 ext = vec2(uAsp, 1.0) / min(uAsp, 1.0);
  vec2 sp = (vUv - 0.5) * ext, p = sp - uCentre;
  float rp = max(length(p), 1e-4), rk = length(sp - uOrigin);
  vec2 puv = uCrop.xy + toP(uCentre + p / uZoom) * uCrop.zw;
  vec4 f = texture2D(tFieldA, puv);
  if (uMix > 0.001) f = mix(f, texture2D(tFieldB, puv), uMix);
  // Carried along the plate's own current, and by the bodies of heat as
  // they drift; a runaway adds a slow turn.
  vec2 carry = vec2(0.0);
  for (int i = 0; i < 6; i++) { vec2 q = sp - uBlob[i].xy; carry += uBlobV[i].xy * exp(-dot(q, q) * uBlob[i].z); }
  // (And with the plate as the view crosses it; the tunnel draws it all slowly inward.)
  vec2 vel = fromP(f.rg * 2.0 - 1.0) * uVel + carry * uCarry + uCurl * vec2(-p.y, p.x) * exp(-rp * 1.2) + uPanV - uTunnel * p;
  vec2 src = vUv - vel * uDt / ext;
  vec4 c = texture2D(tPrev, src);
  if (uDiff > 0.001) {
    vec2 o = uTexel * 1.5;
    c = mix(c, 0.25 * (texture2D(tPrev, src + vec2(o.x, 0.0)) + texture2D(tPrev, src - vec2(o.x, 0.0)) + texture2D(tPrev, src + vec2(0.0, o.y)) + texture2D(tPrev, src - vec2(0.0, o.y))), uDiff);
  }
  // (Nothing is carried in from beyond the frame.)
  c *= smoothstep(-0.01, 0.05, src.x) * smoothstep(1.01, 0.95, src.x) * smoothstep(-0.01, 0.05, src.y) * smoothstep(1.01, 0.95, src.y) * 0.02 + 0.98;
  c.rgb *= uKeep;
  // Old pigment cools toward the counter wash, and what is too bright
  // deepens and does not burn out.
  float m = max(c.r, max(c.g, c.b));
  c.rgb = mix(c.rgb, m * uCool, uCoolK);
  c.rgb /= 1.0 + 0.07 * max(m - 0.7, 0.0);
  vec3 add = vec3(0.0);
  for (int i = 0; i < 8; i++) {
    vec4 d = uDep[i];
    if (d.w <= 0.0) continue;
    vec2 a = sp - d.xy;
    add += uDepC[i] * (d.w * exp(-dot(a, a) / (d.z * d.z)));
  }
  // The faint trace of the brightest crests: the kick's ring, the return's wave.
  for (int i = 0; i < 3; i++) {
    vec4 k = uRing[i];
    if (k.y <= 0.0) continue;
    add += uHeartC * (k.y * exp(-sq((rk - 0.03 - k.z * k.x) / (0.1 + 1.3 * k.w * k.x))));
  }
  // The visitors, each its own ink, each where the desk has put it (uVisP).
  // The melodica: a ribbon across the frame, at the height the sound's brightness holds it.
  if (uVis[0] > 0.0) { float y0 = uVisP[0].y + 0.11 * sin(sp.x * 2.1 + uT * 0.5) + 0.045 * sin(sp.x * 5.3 - uT * 0.85); add += uVisC[0] * (uVis[0] * exp(-sq((sp.y - y0) / uVisP[0].z)) * (0.6 + 0.4 * sin(sp.x * 3.0 - uT * 1.15))); }
  // The horn: a broad warm swell, inside the frame on its side.
  if (uVis[1] > 0.0) { vec2 a = (sp - uVisP[1].xy) * vec2(0.7, 1.15); add += uVisC[1] * (uVis[1] * exp(-dot(a, a) / 0.11)); }
  // The siren: a soft light going round, and its wake.
  if (uVis[2] > 0.0) { vec2 a = sp - uVisP[2].xy; add += uVisC[2] * (uVis[2] * exp(-dot(a, a) / 0.02)); }
  if (uVis[3] > 0.0) { vec2 g = sp * 11.0, cell = floor(g); float h = hash(cell + uPercSeed); vec2 a = g - cell - 0.25 - 0.5 * vec2(hash(cell + 3.1 + uPercSeed), hash(cell + 7.7 + uPercSeed)); add += uVisC[3] * (uVis[3] * step(0.8, h) * f.a * exp(-dot(a, a) / 0.03)); }
  // The sigh and the drone: a veil across the middle of the frame, rising.
  if (uVis[4] > 0.0) add += uVisC[4] * (uVis[4] * exp(-sq((sp.y - uVisP[4].y) / 0.3)) * (0.6 + 0.4 * sin(sp.x * 1.7 + uT * 0.2)));
  // The voice: rings leaving one place.
  if (uVis[5] > 0.0) { float r = length(sp - uVisP[5].xy), r1 = fract(uT * 0.3) * 0.7, r2 = fract(uT * 0.3 + 0.5) * 0.7; add += uVisC[5] * (uVis[5] * ((1.0 - r1 / 0.7) * exp(-sq((r - r1) / 0.04)) + (1.0 - r2 / 0.7) * exp(-sq((r - r2) / 0.04)))); }
  c.rgb = max(c.rgb + add - uFloor, vec3(0.0)) * (1.0 - uClear);
  gl_FragColor = vec4(c.rgb, 1.0);
}`;

// ---- the desk ----
const VIEW = `precision highp float; varying vec2 vUv;
uniform sampler2D tCanvas, tPlateA, tPlateB, tFieldA, tFieldB, tGrain;
uniform float uAspect, uMix, uZoom, uLod, uGain, uDry, uWet, uSat, uRelief, uSweep, uBreath, uFake, uFrost, uHeart, uResid, uVel, uCurl, uStab, uGran, uDeepen, uOuter, uMove, uReese;
uniform float uHeave, uLurch, uPhase, uSpan, uBody, uBlobH[6], uDropK[8];
uniform vec4 uCrop, uBass, uKick[3], uSnare[3], uWave, uBlob[6], uBlobV[6], uWarp[3], uDrop[8];
uniform vec3 uFine; uniform vec2 uIrid, uRingK;
uniform vec3 uTone[5], uHeartC, uSkank, uOrgan, uSpring, uChop, uWarpP, uOrganC;
uniform vec2 uCentre, uOrigin, uLight, uHue;
${LAB}
void main(){
  vec2 ext = vec2(uAspect, 1.0) / min(uAspect, 1.0);
  vec2 sp = (vUv - 0.5) * ext, p = sp - uCentre;
  float rp = max(length(p), 1e-4);
  vec2 uv0 = uCrop.xy + toP(uCentre + p / uZoom) * uCrop.zw;
  vec4 f0 = texture2D(tFieldA, uv0);
  if (uMix > 0.001) f0 = mix(f0, texture2D(tFieldB, uv0), uMix);
  vec2 fl = fromP(f0.rg * 2.0 - 1.0);
  float near = 0.45 + 0.9 * f0.b;

  // ---- the liquid: three slow swells crossing the plate ----
  vec2 sw = uWarp[0].zw * sin(dot(uWarp[0].xy, sp) + uWarpP.x) + uWarp[1].zw * sin(dot(uWarp[1].xy, sp) + uWarpP.y) + uWarp[2].zw * sin(dot(uWarp[2].xy, sp) + uWarpP.z);
  // ---- and six bodies of heat in it (seen through the same swell, so none is ever round) ----
  // Each is a soft lens on the plate, and carries what is under it along.
  vec2 sb = sp + 1.6 * sw, lens = vec2(0.0), carry = vec2(0.0), gM = vec2(0.0);
  float M = 0.0, heat = 0.0, note = 0.0;
  for (int i = 0; i < 6; i++) {
    vec4 b = uBlob[i], bv = uBlobV[i];
    vec2 q = sb - b.xy; q.x *= bv.w;
    float c = exp(-dot(q, q) * b.z);
    M += c; heat += c * b.w; note += c * uBlobH[i];
    lens -= q * (c * bv.z); carry += bv.xy * c; gM -= q * (c * b.z);
  }
  vec2 d = sw + lens * (1.0 + uHeave);

  // ---- kick: the whole relief heaves at once (above), and a soft ring leaves the heaviest body ----
  vec2 po = sp - uOrigin; float ro = max(length(po), 1e-4);
  float push = 0.0, crest = 0.0;
  for (int i = 0; i < 3; i++) {
    vec4 k = uKick[i];
    if (k.y <= 0.0) continue;
    float g = exp(-sq((ro - 0.03 - k.z * k.x) / (0.09 + 0.14 * k.x))), a = k.y * exp(-k.x / 0.45);
    push += g * a;
    crest += g * a * (0.35 + 0.65 * exp(-k.x / 0.24));
  }
  if (uWave.y > 0.0) {
    float g = exp(-sq((ro - 0.05 - 1.1 * uWave.x) / (0.1 + 0.16 * uWave.x))), a = uWave.y * exp(-uWave.x / 1.3);
    push += 1.7 * g * a; crest += 0.8 * g * a;
  }
  d -= po / ro * (push * 0.04 * near * smoothstep(0.0, 0.12, ro));
  // (Across the strata: what is near comes nearer.)
  d += vec2(-fl.y, fl.x) * (uLurch * (f0.b - 0.45));
  // ---- bass: the plate bends along its own currents ----
  d += fl * ((uBass.x + uBass.w * sin(TAU * (uv0.x + uv0.y) + uReese)) * near) + vec2(uBass.z * f0.b, uBass.y * (0.4 + 0.6 * f0.b));
  // ---- snare: a short shear along the current, on its side ----
  float sheen = 0.0;
  for (int i = 0; i < 3; i++) {
    vec4 s = uSnare[i];
    if (s.w == 0.0) continue;
    vec2 a = sp - s.xy;
    float g = exp(-dot(a, a) / 0.32);
    d += fl * (s.w * (1.0 - exp(-s.z / 0.02)) * exp(-s.z / 0.28) * g * 0.05);
    sheen += abs(s.w) * g * (1.0 - exp(-s.z / 0.03)) * exp(-s.z / 0.28);
  }
  // ---- spring: a fine ripple across the tray ----
  float rip = 0.0;
  if (uSpring.x > 0.002) { rip = sin(rp * 46.0 - uSpring.y) * exp(-rp * 1.3); d += p / rp * (uSpring.x * 0.006 * rip); }
  // ---- hats: rain on the liquid. Each a ring spreading from where it fell (an open one wider and slower),
  // and the surface shivering finely under all of them ----
  float rain = 0.0;
  for (int i = 0; i < 8; i++) {
    vec4 h = uDrop[i];
    if (h.w <= 0.0) continue;
    vec2 a = sp - h.xy; float ra = max(length(a), 1e-4), op = uDropK[i];
    float g = exp(-sq((ra - (0.3 - 0.08 * op) * h.z) / (0.04 + 0.05 * op + 0.1 * h.z)));
    float en = h.w * (1.0 - exp(-h.z / 0.025)) * exp(-h.z / (0.3 + 0.45 * op)) * g;
    d += a / ra * (en * (0.026 + 0.012 * op) * smoothstep(0.0, 0.03, ra));
    rain += en;
  }
  d += uFine.x * vec2(sin(dot(vec2(17.0, 9.0), sp) + uFine.y), sin(dot(vec2(-11.0, 15.0), sp) - 1.3 * uFine.y));
  d.y -= 0.03 * uSweep * (1.0 - f0.b);
  d *= uMove;

  vec2 uv1 = uv0 + toP(d) * uCrop.zw;
  // The paint moves with the liquid: two readings of the plate, each
  // carried a while and let go as the other takes over, so it flows on
  // and is never smeared. (One reading where nothing carries it.)
  vec2 adv = toP(carry * (uSpan * uMove)) * uCrop.zw;
  float wA = 1.0 - abs(2.0 * uPhase - 1.0); wA = wA * wA * (3.0 - 2.0 * wA);
  vec2 uvA = uv1 - adv * (uPhase - 0.5), uvB = uv1 - adv * (fract(uPhase + 0.5) - 0.5);
  vec4 pc = mix(texture2DLodEXT(tPlateA, uvB, uLod), texture2DLodEXT(tPlateA, uvA, uLod), wA), f1 = texture2D(tFieldA, uv1);
  if (uMix > 0.001) { pc = mix(pc, mix(texture2DLodEXT(tPlateB, uvB, uLod), texture2DLodEXT(tPlateB, uvA, uLod), wA), uMix); f1 = mix(f1, texture2D(tFieldB, uv1), uMix); }
  vec3 c = vec3(pc.x, pc.yz - 0.5);
  float B = f1.b, seam = f1.a;
  vec2 grd = fromP(vec2(0.5 - f1.g, f1.r - 0.5) * 2.0);
  // The pigment's grain rides the plate.
  vec4 gn = texture2D(tGrain, uv1 * vec2(ASP, 1.0) * 6.0);
  float gran = uGran * (gn.g - 0.5);
  c.x *= 1.0 + gran * (0.5 + 0.9 * seam);
  c.yz *= 1.0 + 0.6 * gran * seam;

  // ---- the bodies, in the painting's own colours: the warm toward its heart, the cool toward its counter wash ----
  float body = smoothstep(0.3, 0.95, M), rim = smoothstep(0.2, 0.55, M) * smoothstep(1.05, 0.55, M);
  float ht = heat / max(M, 0.08);
  vec2 gn2 = gM / max(length(gM), 1e-3);
  c = lmix(c, mix(uTone[2], mix(uTone[1], uTone[3], 0.35), ht), uBody * 0.24 * body);
  c.x += uBody * 0.045 * body * (ht - 0.5);
  c.yz *= 1.0 + 0.24 * uBody * rim;
  // (Each body's colour turned by the note it has: the bass's, the chord's, the tune's. And the chorus and
  // the phaser: the colour along the rims drifting round and back.)
  { float an = uBody * body * note / max(M, 0.08) + uIrid.x * rim * sin(TAU * (uv1.x - uv1.y) * 2.0 + uIrid.y), ca = cos(an), sa = sin(an); c.yz = vec2(c.y * ca - c.z * sa, c.y * sa + c.z * ca); }

  // ---- stab: a glaze of the heart's light across the relief and the bodies, from the chord's side ----
  float shade = dot(grd, uLight), shade2 = dot(gn2, uLight) * rim;
  c.x *= 1.0 + 0.1 * uRelief * shade + 0.07 * uBody * shade2;
  float gz = uStab * smoothstep(-0.7, 0.9, 0.8 * dot(sp, uLight) + 0.5 * shade + 0.3) * max(0.0, 0.55 + 0.6 * shade + 0.5 * shade2);
  c = lmix(c, uTone[3], min(0.75, 0.42 * gz));
  c.x += 0.04 * gz;
  // ---- skank: chroma lifts along the seams and the bodies' rims, one side then the other ----
  float sk = uSkank.x * max(seam, 0.85 * rim) * smoothstep(-0.3, 0.3, sp.x * uSkank.y + 0.08);
  c = lmix(c, mix(uTone[2], uTone[3], uSkank.z), 0.36 * sk);
  c.yz *= 1.0 + 0.9 * sk;
  c.x += 0.035 * sk;
  // ---- organ: a glow inside the bodies and the middle depths, in a tone a step round from the wash ----
  float ob = uOrgan.x * max(0.9 * body, smoothstep(0.2, 0.4, B) * smoothstep(0.8, 0.6, B) * (0.55 + 0.45 * sin(TAU * (2.0 * uv1.x + uv1.y) + uOrgan.y)));
  c = lmix(c, uOrganC, 0.42 * ob);
  c.x += 0.04 * ob;
  // A held bass note deepens the colour of the low ground (it used to darken it); the sweep lifts it to air.
  c.yz *= 1.0 + 0.3 * uDeepen * (1.0 - B);
  c.x *= 1.0 - 0.06 * uDeepen * (1.0 - B);
  c.x += 0.1 * uSweep * (1.0 - B);
  c.yz *= (1.0 - 0.25 * uSweep * (1.0 - B)) * uSat;
  c.yz = vec2(c.y * uHue.x - c.z * uHue.y, c.y * uHue.y + c.z * uHue.x);
  vec3 col = rgb(c) * (uDry * (1.0 - uOuter * smoothstep(0.1, 0.75, rp)));

  // ---- light: the heart's colour, added. (Nothing here comes and goes in under a quarter of a second
  // but the crack of a fakeout: the hats are sparks over the picture now.) ----
  float emit = 0.2 * crest * (0.4 + 0.6 * B) + 0.1 * sheen * (0.3 + seam)
    + uSpring.x * 0.16 * (0.5 + 0.5 * rip) * seam
    + uFine.z * rain * (0.35 + 0.65 * B)
    + uHeart * pc.a * 0.35
    + uBreath * (0.22 * seam + 0.5 * pc.a) * exp(-sq(rp / 0.4)) * 0.55
    + uFake * exp(-sq((sp.y - uCentre.y) / 0.1) - sq((sp.x - uCentre.x) / 0.4));
  col += uHeartC * emit;

  // ---- the wet return, carried the part of a step its canvas is behind ----
  vec2 wv = fl * uVel + uCurl * vec2(-p.y, p.x) * exp(-rp * 1.2);
  vec3 wet = texture2D(tCanvas, vUv + (0.6 * d - wv * uResid) / ext).rgb;
  float cover = min(1.0, max(wet.r, max(wet.g, wet.b)));
  wet += uHeartC * (uFrost * cover * (0.08 + 0.5 * gn.r));
  // The chopped space: soft bands breathing across the wet (the plate is left alone).
  float chop = uChop.x * smoothstep(-0.5, 0.5, sin(sp.y * 7.0 + 2.5 * fl.x + uChop.y));
  // (The ring and the resonator: the wet stands in soft rings round the centre.)
  col += wet * (uWet * (1.0 - 0.4 * chop) * (1.0 + uRingK.x * sin(rp * 34.0 - uRingK.y)));
  gl_FragColor = vec4(max(col * uGain, vec3(0.0)), 1.0);
}`;

// ---- the sparks: small soft lights over the picture, all in one draw ----
// iPos: where (the frame's own units), how big, how turned. iCol: its
// light. iShp: which kind (0 a mote, 1 a disc out of focus, 2 a petal),
// and how far a petal has turned its edge to the eye.
const SPARK_V = `attribute vec4 iPos, iCol; attribute vec2 iShp; uniform vec2 uExt; varying vec2 vQ; varying vec3 vCol; varying float vKind;
void main(){
  vec2 q = position.xy, o = q;
  if (iShp.x > 1.5) { o = vec2(q.x * 1.7, q.y * iShp.y); float c = cos(iPos.w), s = sin(iPos.w); o = vec2(o.x * c - o.y * s, o.x * s + o.y * c); }
  vQ = q; vCol = iCol.rgb; vKind = iShp.x;
  gl_Position = vec4((iPos.xy + o * iPos.z) / (0.5 * uExt), 0.0, 1.0);
}`;
const SPARK_F = `precision highp float; varying vec2 vQ; varying vec3 vCol; varying float vKind;
void main(){
  float r2 = dot(vQ, vQ), r = sqrt(r2), a;
  if (vKind < 0.5) a = (exp(-r2 * 4.5) + 0.7 * exp(-r2 * 38.0)) * smoothstep(1.0, 0.7, r);
  else if (vKind < 1.5) a = 0.5 * smoothstep(1.0, 0.78, r) * (0.5 + 0.5 * smoothstep(0.35, 0.92, r));
  else a = 0.8 * smoothstep(1.0, 0.3, r);
  gl_FragColor = vec4(vCol * a, 1.0);
}`;

// The grain: soft dots (r), a fine noise (g) and a broad one (b), tiling.
function grainTexture() {
  const N = 256, CELL = 16, G = N / CELL, data = new Uint8Array(N * N * 4);
  let s = 7;
  const rnd = () => { s |= 0; s = s + 0x6D2B79F5 | 0; let t = Math.imul(s ^ s >>> 15, 1 | s); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
  const dots = new Float32Array(G * G * 4);
  for (let i = 0; i < G * G; i++) { dots[i * 4] = rnd(); dots[i * 4 + 1] = rnd(); dots[i * 4 + 2] = rnd() < 0.45 ? 1.6 + 3.2 * rnd() * rnd() : 0; dots[i * 4 + 3] = 0.35 + 0.65 * rnd(); }
  const lat = (n) => { const a = new Float32Array(n * n); for (let i = 0; i < n * n; i++) a[i] = rnd(); return a; };
  const fine = lat(64), broad = lat(16);
  const noise = (a, n, x, y) => {
    const fx = x * n / N, fy = y * n / N, ix = Math.floor(fx), iy = Math.floor(fy);
    let tx = fx - ix, ty = fy - iy; tx = tx * tx * (3 - 2 * tx); ty = ty * ty * (3 - 2 * ty);
    const at = (i, j) => a[((j + n) % n) * n + (i + n) % n];
    return (at(ix, iy) * (1 - tx) + at(ix + 1, iy) * tx) * (1 - ty) + (at(ix, iy + 1) * (1 - tx) + at(ix + 1, iy + 1) * tx) * ty;
  };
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
    data[o] = Math.round(255 * r); data[o + 1] = Math.round(255 * (0.65 * noise(fine, 64, x, y) + 0.35 * noise(broad, 16, x, y))); data[o + 2] = Math.round(255 * noise(broad, 16, x, y)); data[o + 3] = 255;
  }
  const tex = new THREE.DataTexture(data, N, N, THREE.RGBAFormat, THREE.UnsignedByteType);
  tex.wrapS = tex.wrapT = THREE.RepeatWrapping;
  tex.minFilter = THREE.LinearMipmapLinearFilter; tex.magFilter = THREE.LinearFilter; tex.generateMipmaps = true;
  tex.needsUpdate = true;
  return tex;
}

// OKLab to linear light, into out[o..o+2].
function labRgb(L, a, b, out, o) {
  let l = L + 0.3963377774 * a + 0.2158037573 * b, m = L - 0.1055613458 * a - 0.0638541728 * b, s = L - 0.0894841775 * a - 1.2914855480 * b;
  l = l * l * l; m = m * m * m; s = s * s * s;
  out[o] = Math.max(0, 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s);
  out[o + 1] = Math.max(0, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s);
  out[o + 2] = Math.max(0, -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s);
}

export const ARCHETYPES = ['Stratified horizon', 'Tidal eddy', 'Braided currents', 'Layered veils'];
// A visitor's own hue (OKLCH), mixed half with the plate's heart.
const VIS_HUE = [[0.86, 0.15, 125], [0.8, 0.16, 55], [0.78, 0.17, 25], [0.9, 0.1, 95], [0.7, 0.09, 250], [0.82, 0.13, 70]];
const DEPS = 8, FADE = 1.8;
// The bodies of heat: two heavy ones that are the bass's, two the lead's
// (whichever visitor is playing), two that the chords warm. And how long
// the paint is carried before it is let go (seconds).
const NB = 6, SPAN = 4;
const BODY_R = [0.3, 0.26, 0.2, 0.18, 0.23, 0.21];
const SPARKS = 240, SPARKS_LOW = 144, DROPS = 8;
// The figures the hats fall along: how many times across and how many up and down in two bars.
const FIG = [[1, 2], [2, 1], [3, 2], [2, 3], [1, 3], [3, 1]];
// A pitch's place across the frame: by fifths from the track's root, -1 to 1 (the root 0, a fifth 1/6, a fourth -1/6).
const fifths = semi => { const f = ((((Math.round(semi) % 12) + 12) % 12) * 7) % 12; return ((f + 6) % 12 - 6) / 6; };

function create() {
  const u = v => ({ value: v }), v4s = n => Array.from({ length: n }, () => new THREE.Vector4()), v3s = n => Array.from({ length: n }, () => new THREE.Vector3());
  const crop = new THREE.Vector4(0.5, 0.5, 0.4, 0.7), centre = new THREE.Vector2(), heartC = new THREE.Vector3(1, 1, 1);
  const blobU = v4s(NB), blobV = v4s(NB), origin = new THREE.Vector2();
  const shared = { tFieldA: u(null), tFieldB: u(null), uMix: u(0), uZoom: u(1), uCrop: u(crop), uCentre: u(centre), uVel: u(0), uCurl: u(0), uHeartC: u(heartC), uTurn: u(0), uBlob: u(blobU), uBlobV: u(blobV), uOrigin: u(origin) };
  const V = Object.assign({
    tPlateA: u(null), tPlateB: u(null), tGrain: u(null), uLod: u(0), uGain: u(1), uDry: u(1), uWet: u(1), uSat: u(1), uRelief: u(1), uSweep: u(0),
    uBreath: u(0), uFake: u(0), uFrost: u(0), uHeart: u(0), uResid: u(0), uStab: u(0), uGran: u(0.1), uDeepen: u(0), uOuter: u(0), uMove: u(1), uReese: u(0),
    uHeave: u(0), uLurch: u(0), uPhase: u(0), uSpan: u(SPAN), uBody: u(1),
    uDrop: u(v4s(DROPS)), uDropK: u(new Array(DROPS).fill(0)), uBlobH: u(new Array(NB).fill(0)), uFine: u(new THREE.Vector3()), uIrid: u(new THREE.Vector2()), uRingK: u(new THREE.Vector2()),
    uBass: u(new THREE.Vector4()), uKick: u(v4s(3)), uSnare: u(v4s(3)), uWave: u(new THREE.Vector4()), uWarp: u(v4s(3)), uWarpP: u(new THREE.Vector3()),
    uTone: u(v3s(5)), uSkank: u(new THREE.Vector3()), uOrgan: u(new THREE.Vector3()), uSpring: u(new THREE.Vector3()), uChop: u(new THREE.Vector3()), uOrganC: u(new THREE.Vector3(0.7, 0, 0)),
    uLight: u(new THREE.Vector2(1, 0)), uHue: u(new THREE.Vector2(1, 0)),
  }, shared);
  const A = Object.assign({
    uAsp: u(ASP), uKeep: u(0.98), uDiff: u(0), uCoolK: u(0), uClear: u(1), uT: u(0), uPercSeed: u(0), uCarry: u(0.8), uTunnel: u(0), uPanV: u(new THREE.Vector2()),
    uDep: u(v4s(DEPS)), uRing: u(v4s(3)), uVisP: u(v4s(6)), uCool: u(new THREE.Vector3(1, 1, 1)), uDepC: u(v3s(DEPS)), uVisC: u(v3s(6)), uVis: u([0, 0, 0, 0, 0, 0]),
  }, shared);
  const paint = { size: [640, 360], rate: 60, advect: { fragment: ADVECT, uniforms: A }, view: { fragment: VIEW, uniforms: V } };

  // What the plate is painted from (one object, filled in place).
  const B = {
    tPhrase: u(null), uTone: u(v3s(5)), uHarm: u(new THREE.Vector4(1, 1.2, 1.5, 1.8)), uN: u(new THREE.Vector4(1, 1, 2, 5)), uPh: u(new THREE.Vector4()),
    uBassK: u(new THREE.Vector4()), uDna: u(new THREE.Vector4()), uFocal: u(new THREE.Vector2(0.5, 0.47)), uDirI: u(new THREE.Vector2(1, 1)), uPx: u(new THREE.Vector2()),
    uArch: u(0), uAsym: u(0), uPass: u(0), uBal: u(0),
  };
  const DV = { tSrc: u(null), uPx: u(new THREE.Vector2()), uPass: u(0) };

  let ctx = null, renderer = null, sig = null, aspect = 1.6, canvas = null, low = false, half = false, seed = 1, first = true, reseed = true;
  let grain = null, phrase = null, phraseData = null, mBake = null, mDerive = null, quad = null, qs = null, cam = null;
  const plates = [null, null];
  let cur = 0, mixT = 0, fading = false, baked = false, external = null, arch = 0, moodI = 0, lightSpread = 0, bakes = 0;
  // The track whose plate is up.
  const id = { seed: -1, root: -1, mode: '', skel: '', chords: -1, shift: -1, genre: '' };
  const tones = new Float32Array(15), tonesT = new Float32Array(15), tmp = new Float32Array(3);
  const pose = { gain: 1, dry: 1, wet: 1, sat: 1, relief: 1, sweep: 0, frost: 0, heart: 0, outer: 0, chop: 0, hold: 0, grav: 0, lean: 0, reese: 0, zoomA: 1, zoom: 1, stab: 0, skank: 0, skSide: 1, organ: 0, spring: 0, crouch: 0, cx: 0, cy: 0, hue: 0, vis0: 0, vis1: 0, vis2: 0, vis3: 0, vis4: 0, vis5: 0, diff: 0,
    mel: 0, lift: 0, ox: 0, oy: 0, heave: 0, melY: 0.1, turn: 1, body: 1, smear: 0,
    panX: 0, panY: 0, secZoom: 1, strainA: 0, hat: 0, irid: 0, ring: 0, tunnel: 0, hollow: 0, lim: 0, busy: 0.5 };
  // The aux strips only: a send is there all the time, so its meter can be
  // believed. (Every other channel goes by the desk's own fader and cut,
  // fs.live.gate: a stab every four seconds was choked waiting on a meter.)
  const pres = { echo: 0.6, spring: 0, chamber: 0.3 };
  const picks = { kick: [null, null, null], snare: [null, null, null], hat: new Array(DROPS).fill(null) };
  // The bodies: where, how fast (in the liquid's own time), how big now, how warm.
  // (And beside that slow drift, in the music's own time: gx, gy, gw, gt the place its note asks it to,
  // how far it goes there and how quickly; nx, ny how far it has gone; jx, jy what the hits have shoved
  // it, and sx, sy that shove as it is seen; hue, the turn of its colour.)
  const bodies = Array.from({ length: NB }, () => ({ x: 0, y: 0, vx: 0, vy: 0, r: 0.2, heat: 0.5, tx: 0, ty: 0, tk: 0, gx: 0, gy: 0, gw: 0, gt: 0.1, nx: 0, ny: 0, jx: 0, jy: 0, sx: 0, sy: 0, hue: 0, hueTo: 0 }));
  // The section of the track the picture is in: where on the plate it looks, how near, its current, its
  // hats' figure, and its bodies' homes (-0.5..0.5 of the frame each way).
  const sec = { i: -9, panX: 0, panY: 0, zoom: 1, rot: 0, strain: 0.03, strainA: 0, la: 1, lb: 2, p1: 0, p2: 0 }, homes = new Float32Array(NB * 2);
  // How busy the bass is in each of its phrases (notes a bar, 0..1), and two drops for hats nobody scored.
  const phraseBusy = new Float32Array(16), airDrops = [{ x: 0, y: 0, age: 9, amp: 0 }, { x: 0, y: 0, age: 9, amp: 0 }], noteC = new Float32Array(3);
  let bassStepWas = -2, bassSemiWas = 0, curBX = 0, curBY = -0.3, prevBX = 0, prevBY = -0.3, panWasX = 0, panWasY = 0, noteN = 0, airN = 0;
  let warpT = 0, phase = 0, circ = 1, seeded = false, secSeed = 0, fineT = 0, fineTo = 0;
  // The sparks.
  let sparkMesh = null, sparkScene = null, sparkGeo = null, sparkMat = null, sparkN = SPARKS, sparkNext = 0, sparkLive = 0;
  const sp = { x: new Float32Array(SPARKS), y: new Float32Array(SPARKS), vx: new Float32Array(SPARKS), vy: new Float32Array(SPARKS), age: new Float32Array(SPARKS), life: new Float32Array(SPARKS),
    size: new Float32Array(SPARKS), kind: new Float32Array(SPARKS), spin: new Float32Array(SPARKS), w: new Float32Array(SPARKS), cr: new Float32Array(SPARKS), cg: new Float32Array(SPARKS), cb: new Float32Array(SPARKS), ph: new Float32Array(SPARKS) };
  const iPos = new Float32Array(SPARKS * 4), iCol = new Float32Array(SPARKS * 4), iShp = new Float32Array(SPARKS * 2), sparkC = new Float32Array(15);
  let sprWas = 0, dropWas = 1e9, airAt = 9, melAt = 9, percAt = 9, rnd = 1;
  const rand = () => { rnd = (Math.imul(rnd, 1664525) + 1013904223) | 0; return (rnd >>> 0) / 4294967296; };
  const slots = Array.from({ length: DEPS }, () => ({ id: -1, x: 0, y: 0, r: 0.1, amt: 0, cr: 0, cg: 0, cb: 0 }));
  const vis = [0, 0, 0, 0, 0, 0], rings = [[0, 0], [0, 0], [0, 0]];
  let hx = 0.89, hy = 0.5;
  let flowT = 0, driftT = 0, lightAz = 0, snapNow = true, realNow = 0, focalX = 0.5, focalY = 0.47, driftA = 0;

  const hh = (n, k) => { const x = Math.sin((seed % 9973) * 0.731 + n * 127.1 + k * 311.7) * 43758.5453; return x - Math.floor(x); };
  const fol = (k, to, tau) => { pose[k] = snapNow ? to : pose[k] + (to - pose[k]) * (1 - Math.exp(-realNow / tau)); return pose[k]; };

  function target(w, h, float) {
    const t = new THREE.WebGLRenderTarget(w, h, { type: float && half ? THREE.HalfFloatType : THREE.UnsignedByteType, format: THREE.RGBAFormat, depthBuffer: false, stencilBuffer: false, minFilter: float ? THREE.LinearMipmapLinearFilter : THREE.LinearFilter, magFilter: THREE.LinearFilter, generateMipmaps: !!float });
    t.texture.wrapS = t.texture.wrapT = THREE.RepeatWrapping;
    return t;
  }
  const plateSize = () => low ? [768, 432, 384, 216] : [1024, 576, 512, 288];
  function makePlates() {
    const [w, h, fw, fh] = plateSize();
    for (let i = 0; i < 2; i++) {
      if (plates[i]) { plates[i].color.dispose(); plates[i].field.dispose(); }
      plates[i] = { color: target(w, h, true), field: target(fw, fh, false) };
    }
  }
  function bind() {
    const a = plates[cur], b = plates[1 - cur];
    V.tPlateA.value = a.color.texture; V.tPlateB.value = b.color.texture;
    shared.tFieldA.value = a.field.texture; shared.tFieldB.value = b.field.texture;
    shared.uMix.value = fading ? smooth(mixT) : 0;
  }
  function draw(mat, rt) { quad.material = mat; renderer.setRenderTarget(rt); renderer.render(qs, cam); }
  // Two small draws: the colour, and the field.
  function bakeInto(i) {
    const p = plates[i];
    if (external) {
      DV.tSrc.value = external; DV.uPass.value = 0; draw(mDerive, p.color);
      DV.tSrc.value = p.color.texture; DV.uPx.value.set(1 / p.field.width, 1 / p.field.height); DV.uPass.value = 1; draw(mDerive, p.field);
    } else {
      B.uPx.value.set(2 / p.field.width, 2 / p.field.height);
      B.uPass.value = 0; draw(mBake, p.color);
      B.uPass.value = 1; draw(mBake, p.field);
    }
    renderer.setRenderTarget(null);
    bakes++;
  }

  // ---- the track's fingerprint: its own material, into the plate's uniforms ----
  const pitch = new Float32Array(32), sounding = new Float32Array(32), tmp32 = new Float32Array(32);
  const blur = a => { for (let n = 0; n < 9; n++) { for (let i = 0; i < 32; i++) tmp32[i] = 0.25 * a[(i + 31) % 32] + 0.5 * a[i] + 0.25 * a[(i + 1) % 32]; a.set(tmp32); } };
  const count = pat => { let n = 0, bars = 0; if (pat) for (const b of pat) { bars++; if (b) n += b.length; } return bars ? n / bars : 0; };
  function fingerprint(score, fs, shift) {
    const sc = score || {}, D = fs ? fs.dna : { deep: 0.65, crunch: 0.5, synth: 0.3, acid: 0, reese: 0, sparse: 0.65 };
    const genre = sig && sig.world || '', P = sc.pat || {}, h = (n) => hh(n + shift * 31, 40);
    // The bass line, as a contour round its loop: how high, and whether a note sounds.
    const ph = P.bass && P.bass[0] && P.bass[0].length ? P.bass[0] : null;
    let lo = 1e9, hi = -1e9, notes = 0, slides = 0, rest = 0.3;
    if (ph) {
      const total = ph.length * 16;
      for (const bar of ph) for (const n of bar || []) { if (n[1] < lo) lo = n[1]; if (n[1] > hi) hi = n[1]; notes++; if (n[4]) slides++; }
      let on = 0;
      for (let i = 0; i < 32; i++) {
        const st = (i + 0.5) / 32 * total;
        let best = null, bestD = 1e9;
        for (let b = 0; b < ph.length; b++) for (const n of ph[b] || []) { let d = st - (b * 16 + n[0]); if (d < 0) d += total; if (d < bestD) { bestD = d; best = n; } }
        pitch[i] = best && hi > lo ? (best[1] - lo) / (hi - lo) : 0.5;
        sounding[i] = best && bestD < (best[2] || 1) ? 1 : 0; on += sounding[i];
      }
      rest = 1 - on / 32;
    } else { for (let i = 0; i < 32; i++) { pitch[i] = 0.5 + 0.3 * Math.sin(i / 32 * TAU + h(1) * TAU); sounding[i] = 1; } lo = 0; hi = 7; notes = 4; }
    blur(pitch); blur(sounding);
    const chords = sc.chords && sc.chords.length ? sc.chords : [[0, 3, 7, 10]], cb = sc.chord_bars && sc.chord_bars.length ? sc.chord_bars : [0];
    for (let i = 0; i < 32; i++) {
      const ch = chords[cb[Math.floor(i / 32 * cb.length)] % chords.length] || chords[0];
      phraseData[i * 4] = Math.round(255 * c01(pitch[i])); phraseData[i * 4 + 1] = Math.round(255 * c01(sounding[i]));
      phraseData[i * 4 + 2] = Math.round(255 * ((((ch[0] || 0) % 12) + 12) % 12) / 11); phraseData[i * 4 + 3] = 255;
    }
    phrase.needsUpdate = true;
    phraseBusy.fill(0.5);
    if (P.bass) for (let k = 0; k < Math.min(16, P.bass.length); k++) { const q = P.bass[k]; let nn = 0; if (q) for (const bar of q) nn += bar ? bar.length : 0; phraseBusy[k] = c01(nn / Math.max(1, q ? q.length : 1) / 8); }
    const bars = ph ? ph.length : 1, dens = c01(notes / bars / 8), drums = c01((count(P.kick) + count(P.snare) + count(P.hat)) / 20);
    const chordy = c01((count(P.stab) + count(P.skank) + count(P.organ)) / 8);
    const sparse = c01(D.sparse), busy = c01(0.5 * (1 - sparse) + 0.45 * dens + 0.25 * drums);
    B.uBassK.value.set(dens, rest, c01(notes ? slides / notes * 2.5 : 0), c01((hi - lo) / 12));
    // The chord: its intervals as ratios, and as the counts of the waves.
    const ch = chords[cb[0] % chords.length] || chords[0], iv = k => ch[k] === undefined ? [0, 4, 7, 11][k] : ch[k];
    const ratio = k => Math.pow(2, ((iv(k) % 12) + 12) % 12 / 12);
    B.uHarm.value.set(ratio(0), ratio(1), ratio(2), ratio(3));
    B.uN.value.set(1 + (busy > 0.5 ? 1 : 0) + (busy > 0.72 && iv(1) % 2 === 0 ? 1 : 0), 1 + (Math.abs(iv(2)) % 2) + (dens > 0.6 ? 1 : 0), 2 + chords.length % 3, 4 + Math.abs(iv(3)) % 4);
    B.uPh.value.set(TAU * ((ratio(1) * 7.31 + h(2)) % 1), TAU * ((ratio(2) * 5.17 + h(3)) % 1), TAU * ((ratio(3) * 3.71 + h(4)) % 1), TAU * (((sc.root || 0) / 12 + h(5)) % 1));
    // The school it is painted in: the skeleton, the tempo and the genre lean, the seed decides.
    const bpm = sc.bpm || 120, sk = sc.skeleton || '', major = sc.mode === 'ionian' || sc.mode === 'mixolydian';
    const score4 = [
      (sk === 'onedrop' ? 1.2 : 0) + (bpm < 100 ? 0.8 : 0) + 0.8 * sparse + (genre === 'abyssal_biolume' || genre === 'tape_cathedral' ? 0.5 : 0),
      (sk === 'steppers' ? 0.7 : 0) + (genre === 'gravity_well' ? 1.2 : genre === 'ferrofluid_monolith' ? 0.5 : genre === 'zion_orbital' ? 0.4 : 0) + 0.5 * c01(D.deep) + 0.5 * c01(D.reese),
      (sk === 'rockers' ? 1.2 : 0) + (bpm > 140 ? 1 : 0) + (genre === 'kinetic_wireframe_city' ? 1 : genre === 'hyperbolic_mycelium' ? 0.6 : 0) + 0.6 * drums,
      chordy + (genre === 'chromatic_pavilion' ? 1 : genre === 'solar_sound_system' ? 0.4 : 0) + (major ? 0.3 : 0) + (chords.length > 2 ? 0.4 : 0),
    ];
    arch = 0; let best = -1;
    for (let i = 0; i < 4; i++) { const v = score4[i] + 1.3 * h(10 + i); if (v > best) { best = v; arch = i; } }
    B.uArch.value = arch;
    focalX = 0.5 + (h(6) - 0.5) * 0.24; focalY = 0.47 + (h(7) - 0.5) * 0.14;
    B.uFocal.value.set(focalX, focalY);
    B.uDirI.value.set(1, h(8) < 0.5 ? 1 : -1);
    B.uAsym.value = h(9); B.uBal.value = (h(14) - 0.5) * 0.7;
    driftA = h(15) * TAU;
    const fog = sig && sig.fog !== undefined ? sig.fog : 0.5, grainK = sig && sig.grain !== undefined ? sig.grain : 0.3;
    B.uDna.value.set(-0.3 + 0.32 * c01(D.deep) + 0.2 * fog + 0.25 * rest, 0.4 + 0.8 * c01(D.crunch) + 0.6 * grainK, 0.25 + 0.5 * c01(Math.max(D.synth, D.acid, D.reese)), c01(sparse * 1.1 - 0.25 * dens));
    V.uGran.value = 0.06 + 0.1 * c01(D.crunch) + 0.08 * grainK;
    lightSpread = (iv(3) - iv(1)) / 12;
    // The five tones: the genre leans the mood and the seed deals it; the
    // root turns the hue by the circle of fifths; the mode sets the contrast.
    const L = LEAN[genre] || null, r = h(20);
    moodI = L && h(21) < 0.75 ? L.moods[Math.floor(r * L.moods.length) % L.moods.length] : Math.floor(r * MOODS.length) % MOODS.length;
    const m = MOODS[moodI], turn = ((((sc.root || 0) * 7) % 12 + 12) % 12 / 11 - 0.5) * 36, mode = sc.mode || '';
    for (let i = 0; i < 5; i++) {
      let [L2, C, H] = m[i + 1];
      H += turn; C *= i === 3 ? 1.15 : 1.5;
      if (mode === 'phrygian') { if (i === 0 || i === 4) L2 -= 0.025; if (i === 3) C *= 1.18; }
      else if (major) { if (i === 1 || i === 2) L2 += 0.04; if (i === 1) H += (80 - H) * 0.12; }
      else if (mode === 'aeolian') { if (i !== 3) L2 -= 0.02; if (i === 1 || i === 2) H += (265 - H) * 0.08; }
      const a = H * Math.PI / 180;
      tonesT[i * 3] = L2; tonesT[i * 3 + 1] = C * Math.cos(a); tonesT[i * 3 + 2] = C * Math.sin(a);
      B.uTone.value[i].set(tonesT[i * 3], tonesT[i * 3 + 1], tonesT[i * 3 + 2]);
    }
  }

  // Is the track the one whose plate is up? (Never the revision: Build Now
  // and a bent tempo leave the painting alone.)
  function sameTrack(sc, shift) {
    const g = sig && sig.world || '';
    return sc.seed === id.seed && sc.root === id.root && sc.mode === id.mode && sc.skeleton === id.skel && (sc.chords ? sc.chords.length : 0) === id.chords && shift === id.shift && g === id.genre;
  }
  function paintTrack(sc, fs, shift, snap) {
    id.seed = sc.seed; id.root = sc.root; id.mode = sc.mode; id.skel = sc.skeleton; id.chords = sc.chords ? sc.chords.length : 0; id.shift = shift; id.genre = sig && sig.world || '';
    seed = sc.seed || 1; external = null;
    fingerprint(sc, fs, shift);
    if (snap || !baked) { bakeInto(cur); fading = false; mixT = 0; tones.set(tonesT); }
    else { bakeInto(1 - cur); fading = true; mixT = 0; }
    baked = true; bind();
  }

  function init(c) {
    ctx = c; renderer = c.renderer; aspect = c.aspect || 1.6; seed = c.seed || 1; sig = c.signature || {};
    const gl = renderer.getContext();
    half = !!(gl.getExtension('EXT_color_buffer_float') || gl.getExtension('EXT_color_buffer_half_float'));
    low = !!(c.tier && c.tier.name === 'LOW');
    grain = grainTexture(); V.tGrain.value = grain;
    phraseData = new Uint8Array(32 * 4);
    phrase = new THREE.DataTexture(phraseData, 32, 1, THREE.RGBAFormat, THREE.UnsignedByteType);
    phrase.wrapS = THREE.RepeatWrapping; phrase.minFilter = phrase.magFilter = THREE.LinearFilter;
    B.tPhrase.value = phrase;
    const mat = (frag, un) => new THREE.ShaderMaterial({ vertexShader: VERT, fragmentShader: frag, uniforms: un, depthTest: false, depthWrite: false });
    mBake = mat(BAKE, B); mDerive = mat(DERIVE, DV);
    const tri = new THREE.BufferGeometry();
    tri.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), 3));
    tri.setAttribute('uv', new THREE.BufferAttribute(new Float32Array([0, 0, 2, 0, 0, 2]), 2));
    quad = new THREE.Mesh(tri, mBake); quad.frustumCulled = false;
    qs = new THREE.Scene(); qs.add(quad);
    cam = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
    makePlates();
    size();
    // The sparks: one square drawn as many times as there are of them.
    sparkN = low ? SPARKS_LOW : SPARKS;
    sparkGeo = new THREE.InstancedBufferGeometry();
    sparkGeo.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, -1, 0, 1, 1, 0, -1, 1, 0]), 3));
    for (const [name, arr, n] of [['iPos', iPos, 4], ['iCol', iCol, 4], ['iShp', iShp, 2]]) { const a = new THREE.InstancedBufferAttribute(arr, n); a.setUsage(THREE.DynamicDrawUsage); sparkGeo.setAttribute(name, a); }
    sparkGeo.instanceCount = 0;
    sparkMat = new THREE.ShaderMaterial({ vertexShader: SPARK_V, fragmentShader: SPARK_F, uniforms: { uExt: u(new THREE.Vector2(ASP, 1)) }, depthTest: false, depthWrite: false, transparent: true, blending: THREE.CustomBlending, blendEquation: THREE.AddEquation, blendSrc: THREE.OneFactor, blendDst: THREE.OneFactor });
    sparkMesh = new THREE.Mesh(sparkGeo, sparkMat); sparkMesh.frustumCulled = false;
    sparkScene = new THREE.Scene(); sparkScene.add(sparkMesh);
    // (Compiled now, on the black frame, and not on the first hat.)
    try { renderer.compile(sparkScene, cam); } catch (e) {}
    // A plate now, on the black frame (and both painters compiled there):
    // the track's own if the score is here already.
    const sc = c.getScore && c.getScore();
    DV.tSrc.value = grain; draw(mDerive, plates[1].field);
    paintTrack(sc || { seed, root: 0, mode: '', skeleton: '', chords: [] }, null, c.knobs && c.knobs.shift || 0, true);
    if (!sc) id.seed = -1;
  }
  function size() { const s = low ? [448, 252] : [640, 360]; paint.size = aspect < 1 ? [s[1], s[0]] : s; }
  function attach(c) { canvas = c; }
  function applySignature(s) { sig = s || {}; }
  function resize(w, h) {
    aspect = w / h; size();
    if (canvas && (canvas.width !== paint.size[0] || canvas.height !== paint.size[1])) canvas.resize(paint.size[0], paint.size[1]);
  }
  // A change of quality as it stands: the plates are painted again at
  // their new size (the same picture, from the same numbers), and the wet
  // keeps what is on it.
  function quality(T, cv) {
    const was = low;
    low = !!(T && T.name === 'LOW');
    if (was === low) return;
    sparkN = low ? SPARKS_LOW : SPARKS;
    size();
    if (cv) cv.resize(paint.size[0], paint.size[1]);
    const [w, h, fw, fh] = plateSize();
    for (const p of plates) { p.color.setSize(w, h); p.field.setSize(fw, fh); }
    fading = false; mixT = 0; bakeInto(cur); bind();
  }
  // A context that came back: nothing is in the plates. (A fade in flight
  // ends on the new one.)
  function lost() { if (fading) { cur = 1 - cur; fading = false; mixT = 0; tones.set(tonesT); } bakeInto(cur); bind(); reseed = true; }
  // Approach B's way in: any picture as the plate, its field found from it.
  function setPlateTexture(tex) {
    if (!tex) { external = null; id.seed = -1; return; }
    external = tex;
    bakeInto(1 - cur); fading = true; mixT = 0; bind();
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
  // Something laid into the wet: kept until the canvas's next step takes it.
  function deposit(key, x, y, r, amt, cr, cg, cb) {
    if (!(amt > 1e-5)) return;
    let s = null;
    for (let i = 0; i < DEPS; i++) if (slots[i].amt > 0 && slots[i].id === key) { s = slots[i]; break; }
    if (!s) for (let i = 0; i < DEPS; i++) if (slots[i].amt <= 0) { s = slots[i]; s.amt = 0; break; }
    if (!s) return;
    s.id = key; s.x = x; s.y = y; s.r = r; s.amt += amt; s.cr = cr; s.cg = cg; s.cb = cb;
  }
  // Where a backbeat lands: one side of the centre, then the other.
  const side = step => Math.floor(step / 8) % 2 ? 1 : -1;
  const hitX = (step, cx, ex) => cx + side(step) * (0.3 + 0.1 * hh(Math.floor(step / 16), 11)) * Math.min(1, ex / 1.4);
  const hitY = (step, cy) => cy - 0.1 + 0.26 * hh(Math.floor(step / 8), 12);

  // The bodies, where the track's seed puts them.
  function seedBodies() {
    for (let i = 0; i < NB; i++) {
      const b = bodies[i];
      b.x = (hh(i, 50) - 0.5) * 1.5 * hx; b.y = (i < 2 ? -0.45 + 0.3 * hh(i, 51) : (hh(i, 51) - 0.5) * 1.5) * hy;
      b.vx = b.vy = 0; b.heat = i < 2 ? 0.35 : hh(i, 52); b.r = BODY_R[i];
      b.nx = b.ny = b.jx = b.jy = b.sx = b.sy = b.hue = 0;
    }
    rnd = (seed | 0) || 1; seeded = true;
  }
  // A body is drawn toward a place, as hard as k.
  const steer = (i, x, y, k) => { const b = bodies[i]; if (k > b.tk) { b.tx = x; b.ty = y; b.tk = k; } };
  // A body is asked to a place by its note (w of the way, in tau seconds), and shoved by a hit.
  const call = (i, x, y, w, tau, hue) => { const b = bodies[i]; b.gx = x; b.gy = y; b.gw = w; b.gt = tau; b.hueTo = hue; };
  let shoveK = 1;
  const shove = (i, jx, jy) => { const b = bodies[i]; b.jx += jx * shoveK; b.jy += jy * shoveK; };
  // A new section of the track: the seed and the block's number decide all of it.
  function newSection(i, dyn) {
    sec.i = i;
    // (How far it may go: anywhere on a plate that closes on itself
    // smoothly. The eddy's chart meets at a point at the plate's corners,
    // so it is kept near its eye and looked at nearer or further instead;
    // a picture from outside has an edge, and is not crossed at all.)
    const far = i > 0 ? (external ? 0 : arch === 1 ? 0.22 : 1) : 0;
    sec.panX = far * (hh(i, 80) - 0.5) * 0.5; sec.panY = far * (hh(i, 81) - 0.5) * 0.34;
    sec.zoom = arch === 1 || external ? 1 + 0.3 * hh(i, 90) + 0.1 * Math.max(0, dyn - 0.8) : 1 + 0.16 * (hh(i, 90) - 0.35) + 0.15 * (dyn - 0.8);
    sec.rot = [-1, 0, 1, 0][Math.floor(hh(i, 82) * 4) % 4] * 0.04;
    sec.strain = 0.025 + 0.03 * hh(i, 83); sec.strainA = hh(i, 84) * Math.PI;
    const f = FIG[Math.floor(hh(i, 85) * FIG.length) % FIG.length];
    sec.la = f[0]; sec.lb = f[1]; sec.p1 = TAU * hh(i, 86); sec.p2 = TAU * hh(i, 87);
    for (let j = 0; j < NB; j++) { homes[j * 2] = hh(i * NB + j, 88) - 0.5; homes[j * 2 + 1] = hh(i * NB + j, 89) - 0.5; }
  }
  // Where a hat falls: along the section's figure, by where it is in two bars.
  const walkX = st => 0.8 * hx * Math.sin(TAU * sec.la * ((st % 32) / 32) + sec.p1);
  const walkY = st => 0.74 * hy * Math.sin(TAU * sec.lb * ((st % 32) / 32) + sec.p2);
  // One spark. kind: 0 a mote, 1 a disc out of focus, 2 a petal. tint: which of the four lights.
  function spark(x, y, vx, vy, size, life, kind, tint, gain) {
    const i = sparkNext; sparkNext = (sparkNext + 1) % sparkN;
    sp.x[i] = x; sp.y[i] = y; sp.vx[i] = vx; sp.vy[i] = vy; sp.age[i] = 0; sp.life[i] = life; sp.size[i] = size; sp.kind[i] = kind;
    sp.spin[i] = rand() * TAU; sp.w[i] = (rand() - 0.5) * 5; sp.ph[i] = rand() * TAU;
    sp.cr[i] = sparkC[tint * 3] * gain; sp.cg[i] = sparkC[tint * 3 + 1] * gain; sp.cb[i] = sparkC[tint * 3 + 2] * gain;
  }
  // What a hit throws, by what he has chosen to see (the `spark` knob):
  // `soft` is what a closed hat or a glint asks for, and not soft (an open
  // hat, a hand drum, a return) asks for something that drifts.
  function throwSparks(n, x, y, spread, soft, tint, gain, mode, up) {
    if (mode === 'off') return;
    for (let j = 0; j < n; j++) {
      const kind = mode === 'motes' ? 0 : mode === 'bokeh' ? 1 : mode === 'petals' ? 2 : soft ? 0 : 2;
      const a = rand() * TAU, rr = spread * Math.sqrt(rand()), sx = x + rr * Math.cos(a), sy = y + rr * Math.sin(a);
      const big = soft ? 1 : 1.6;
      if (kind === 0) spark(sx, sy, 0.03 * (rand() - 0.5), 0.012 + 0.03 * rand() + up, (0.028 + 0.028 * rand()) * big, (0.55 + 0.4 * rand()) * big, 0, tint, gain * (soft ? 0.8 : 1));
      else if (kind === 1) spark(sx, sy, 0.02 * (rand() - 0.5), 0.008 + 0.02 * rand() + up, (0.034 + 0.03 * rand()) * big, (0.8 + 0.5 * rand()) * big, 1, tint, gain * 0.55);
      else spark(sx, sy, 0.11 * (rand() - 0.5), 0.02 + 0.06 * rand() + up, 0.013 + 0.011 * rand(), soft ? 0.7 + 0.4 * rand() : 1.1 + 0.8 * rand(), 2, tint, gain * 0.6);
    }
  }

  function update(fs, dt, knobs, real) {
    const F = fs.future, X = fs.fx, N = fs.notes, Vs = F.visitors, L = fs.live, D = fs.dna, Au = fs.audio, G = L.gate, S = L.strip, red = !!ctx.reduced;
    const K = knobs || { motion: 1, detail: 1, soft: 0.5, pin: false };
    if (real === undefined) real = dt;
    snapNow = first || !!fs.jump; realNow = real;
    const live = 1 - fs.standby, motion = red ? 0 : K.motion, shift = K.shift || 0;
    const ten = smooth(F.buildTension), breath = F.preDropBreath, washed = Math.max(0, (F.washDissolve - 0.4) / 0.6);
    const ds = F.dropSecs, dw = ds < 60 ? F.dropW : 0, third = fs.thirdF;
    const ex = aspect / Math.min(aspect, 1), ey = 1 / Math.min(aspect, 1), portrait = aspect < 1;
    hx = ex / 2; hy = ey / 2;

    // ---- the track: a new one is painted into the other plate and faded to ----
    const sc = ctx.getScore ? ctx.getScore() : null;
    if (sc && !external && !fading && !(K.pin && id.seed >= 0) && !sameTrack(sc, shift)) paintTrack(sc, fs, shift, first || id.seed < 0);
    if (fading) {
      mixT += real / FADE;
      if (mixT >= 1) { cur = 1 - cur; fading = false; mixT = 0; bind(); }
      else shared.uMix.value = smooth(mixT);
    }
    if (!seeded) seedBodies();
    // ---- the section of the track: another part of the plate, other homes, another current, another figure ----
    const Bk = fs.block;
    if (sec.i < -1 || (!K.pin && (Bk.i !== sec.i || secSeed !== seed))) { newSection(Bk.i, Bk.dyn); secSeed = seed; }
    const kc = snapNow ? 1 : 1 - Math.exp(-real / 0.8);
    for (let i = 0; i < 15; i++) tones[i] += (tonesT[i] - tones[i]) * kc;
    for (let i = 0; i < 5; i++) V.uTone.value[i].set(tones[i * 3], tones[i * 3 + 1], tones[i * 3 + 2]);

    // ---- the sends: with meters each is as loud as its strip; without, the score is believed ----
    const fresh = L.fresh > 0.5;
    for (const n in pres) {
      const to = fresh ? Math.min(1.35, S[n] / 0.5) : n === 'spring' ? 0 : n === 'echo' ? 0.6 : 0.3;
      pres[n] = snapNow ? to : pres[n] + (to - pres[n]) * (1 - Math.exp(-real / (to > pres[n] ? 0.03 : 0.7)));
    }
    // A strip that is sounding now, whether or not the score knew (a hand
    // on a visitor's key, a loaded tape): 0 with no meters.
    const now = n => fresh ? c01(S[n] * 2.5) : 0;
    // A visitor: as the score reveals it, breathing with its own strip where there are meters; or played by hand.
    const vlv = n => Math.min(1.3, Math.max(Vs[n] * (fresh ? 0.45 + 0.55 * now(n) : 1), now(n))) * live;

    // ---- the colour's slow turn: the key, the chord, the thirds, each return ----
    let returns = 0;
    if (sc && sc.builds) for (let i = 0; i < sc.builds.length; i++) if (sc.builds[i].to + (sc.builds[i].fake || 0) <= fs.stepF) returns++;
    const chF = fifths(F.chordRoot - F.keySemi);
    const hue = fol('hue', (F.harmonicHue * 0.7 + (F.chordIndex % 3 - 1) * 5 + 12 * chF + 5 * F.chordTurn) * Math.PI / 180 + 0.09 * third + (returns % 2) * 0.2 + (K.pin ? 0 : 0.1 * Math.sin(TAU * fs.phrase8Phase)), 0.9);
    const chh = Math.cos(hue), shh = Math.sin(hue);
    V.uHue.value.set(chh, shh);
    labRgb(tones[9], tones[10] * chh - tones[11] * shh, tones[10] * shh + tones[11] * chh, tmp, 0); heartC.set(tmp[0], tmp[1], tmp[2]);
    {
      const a = 1.5 * tones[10] + 0.6 * tones[4], b = 1.5 * tones[11] + 0.6 * tones[5];
      labRgb(0.74, a * chh - b * shh, a * shh + b * chh, tmp, 0);
    }
    const hr = tmp[0], hg = tmp[1], hb = tmp[2];
    labRgb(tones[6], tones[7] * chh - tones[8] * shh, tones[7] * shh + tones[8] * chh, tmp, 0);
    const cr = tmp[0], cg = tmp[1], cb = tmp[2], cm = Math.max(cr, cg, cb, 1e-3);
    A.uCool.value.set(cr / cm, cg / cm, cb / cm);
    for (let i = 0; i < 6; i++) {
      const [vl, vc, vh] = VIS_HUE[i], a = vh * Math.PI / 180 + hue;
      labRgb(0.5 * (vl + tones[9]), 0.5 * (vc * Math.cos(a) + tones[10] * chh - tones[11] * shh), 0.5 * (vc * Math.sin(a) + tones[10] * shh + tones[11] * chh), tmp, 0);
      A.uVisC.value[i].set(tmp[0], tmp[1], tmp[2]);
    }
    // The organ's tone: the wash, a step round the wheel and lighter, so it is never the wash it lies on.
    { const a = 0.61, ca = Math.cos(a), sa = Math.sin(a); V.uOrganC.value.set(Math.min(0.86, tones[3] + 0.12), 1.15 * (tones[4] * ca - tones[5] * sa), 1.15 * (tones[4] * sa + tones[5] * ca)); }
    // The sparks' four lights: the heart, the two washes made light, and a warm one.
    sparkC[0] = heartC.x; sparkC[1] = heartC.y; sparkC[2] = heartC.z;
    labRgb(0.86, 0.75 * (tones[4] * chh - tones[5] * shh), 0.75 * (tones[4] * shh + tones[5] * chh), sparkC, 3);
    labRgb(0.86, 0.75 * (tones[7] * chh - tones[8] * shh), 0.75 * (tones[7] * shh + tones[8] * chh), sparkC, 6);
    labRgb(0.84, 0.03 + 0.4 * tones[10], 0.11 + 0.4 * tones[11], sparkC, 9);

    // ---- who is playing the tune, and how hard the liquid is driven by it ----
    const lvMel = vlv('melodica'), lvHorn = vlv('horn'), lvSiren = vlv('siren');
    const lvSigh = Math.min(1.3, vlv('sigh') + vlv('drone') + 0.5 * X.swell * live);
    const lvVoice = Math.min(1.3, Math.max(Vs.voice, X.micPresence, 0.8 * X.newsPresence, now('mic'), now('news')) * live);
    const tapeMel = Math.max(now('tvocals'), now('tother'), now('tape')) * live;
    const lead = Math.min(1.3, Math.max(lvMel, lvHorn, lvSiren, lvVoice, 0.7 * lvSigh, 0.8 * tapeMel));
    const chordE = Math.min(1, pose.stab + 0.8 * pose.skank + pose.organ);
    const melTo = c01(0.8 * lead + 0.55 * chordE + (Au.has ? 0.3 * Au.mid + 0.25 * Au.pres + 0.3 * Au.melFlux : 0)) * live;
    const mel = fol('mel', melTo, melTo > pose.mel ? 0.18 : 0.9);

    // ---- time, and the part of the plate in view ----
    // (The dial past its middle makes every hit and note move the picture
    // further, and the liquid's own idling hardly faster: all the way up
    // was "too busy", and it was the idling that was.)
    const mA = Math.min(motion, 1 + 0.2 * (motion - 1)), run = fs.speed * mA;
    shoveK = red ? 0 : K.motion * live;
    flowT += real * run; A.uT.value = flowT;
    // The liquid's own time: it idles, and the tune, a held bass note, the hats and a busy bass phrase hurry it.
    const busy = fol('busy', phraseBusy[Math.min(15, Math.max(0, Bk.bass))], 1.5);
    const rate = 0.45 + 1.6 * mel + 0.35 * pose.hold + 0.25 * pose.hat + 0.3 * (busy - 0.5);
    warpT += real * run * rate;
    phase = (phase + real * run / SPAN) % 1;
    V.uPhase.value = phase;
    if (!K.pin) driftT += real * fs.speed * (red ? 0.25 : Math.max(0.25, K.motion));
    // (A phone held upright has the plate turned a quarter: see toP in the shader.)
    const k = (portrait ? 0.8 : 0.72) / (portrait ? Math.max(ey / ASP, ex) : Math.max(ex / ASP, ey)), kx = k / ASP, wx = portrait ? 0.4 : 1;
    shared.uTurn.value = portrait ? 1 : 0;
    // (The plate's centre wanders the frame, and each third of the track
    // takes it further along the track's own way.)
    const far = 0.13 * third;
    const cx = fol('cx', wx * (0.2 * Math.sin(driftT * 0.031 + driftA) + 0.08 * Math.sin(driftT * 0.083 + 2 * driftA) + far * Math.cos(driftA) + (K.pin ? 0 : 0.03 * Math.sin(TAU * fs.phrase8Phase))), 0.6);
    const cy = fol('cy', 0.09 * Math.sin(driftT * 0.027 + 1.7 * driftA) + 0.04 * Math.cos(driftT * 0.071) + 0.6 * far * Math.sin(driftA), 0.6);
    centre.set(cx, cy);
    // (Each section looks at another part of the plate: glided to, quickly at a return. The wet goes with it.)
    const panTau = ds < 4 ? 0.7 : 2.4;
    const panX = fol('panX', sec.panX, panTau), panY = fol('panY', sec.panY, panTau);
    const fX = focalX + panX, fY = focalY + panY;
    {
      const dxp = snapNow || real <= 0 ? 0 : (panX - panWasX) / real, dyp = snapNow || real <= 0 ? 0 : (panY - panWasY) / real;
      panWasX = panX; panWasY = panY;
      // (The plate's own units into the frame's: what is painted moves the other way to the eye.)
      if (portrait) A.uPanV.value.set(-dyp / k, dxp / kx); else A.uPanV.value.set(-dxp / kx, -dyp / k);
    }
    if (portrait) crop.set(fX - cy * kx, fY + cx * k, kx, k); else crop.set(fX - cx * kx, fY - cy * k, kx, k);
    // The build draws in; the return lets go over a fifth of a second, by
    // two followers, so neither the place nor its pace jumps.
    fol('zoomA', 1 + (red ? 0 : 0.18 * ten * Math.min(1, K.motion)), ten > 0.01 ? 0.25 : 0.06);
    shared.uZoom.value = fol('zoom', pose.zoomA * fol('secZoom', sec.zoom, 2.4), 0.06);

    // ---- the swells: three, each its own way across, the track's seed choosing the ways ----
    const wAmp = Math.min(1.1, mA) * (0.7 + 0.45 * mel + 0.3 * pose.hold) * (1 - 0.5 * X.cloudFreeze);
    for (let i = 0; i < 3; i++) {
      const th = driftA + [0.9, 2.75, 4.5][i] + 0.6 * hh(i, 60), kk = [2.5, 3.6, 5.2][i], am = [0.036, 0.027, 0.018][i] * wAmp, dir = th + 1.15;
      V.uWarp.value[i].set(kk * Math.cos(th), kk * Math.sin(th), am * Math.cos(dir), am * Math.sin(dir));
    }
    V.uWarpP.value.set(0.9 * warpT + TAU * hh(1, 61), -0.72 * warpT + TAU * hh(2, 61), 1.13 * warpT + TAU * hh(3, 61));

    // ---- bass: the bend, and the weight of the two heavy bodies ----
    const bassK = G.bass * live, holdTo = Math.min(1.3, Math.max(N.bassHold * bassK, 0.8 * now('tbass') * live) * (Au.has ? 0.8 + 0.4 * Au.sub : fresh ? 0.8 + 0.4 * L.subRms : 1));
    const hold = fol('hold', holdTo, holdTo > pose.hold ? 0.05 : 0.45);
    const growl = Math.max(now('growl'), now('mid')) * live;
    V.uBass.value.set(0.03 * hold * K.motion, fol('grav', (N.bassPitch - 0.5) * 0.045 * bassK * K.motion, 0.12), fol('lean', 0.03 * N.bassSlideLean * bassK * K.motion, 0.1), fol('reese', 0.013 * Math.max(Math.max(D.reese, 0.6 * D.acid) * hold, growl) * K.motion, 0.3));
    V.uReese.value = TAU * fs.barF * 2;
    V.uDeepen.value = hold;

    // ---- kick, snare: each by its age ----
    pick(fs, KICK, picks.kick, 1.6); pick(fs, SNARE, picks.snare, 1.6);
    const kamp = G.kick * live * (1 - 0.3 * F.half) * (red ? 0.6 : 0.4 + 0.6 * K.motion);
    let kickNow = 0;
    for (let i = 0; i < 3; i++) {
      const e = picks.kick[i];
      if (e) { V.uKick.value[i].set(e.age, e.v * kamp, 0.95, 0); kickNow += e.v * kamp * (1 - Math.exp(-e.age / 0.012)) * Math.exp(-e.age / 0.2); } else V.uKick.value[i].set(0, 0, 0, 0);
      if (i < 2) { rings[i][0] = e ? e.age : 0; rings[i][1] = e ? 0.26 * e.v * kamp * Math.exp(-e.age / 0.3) : 0; }
    }
    // Every body heaves on the kick and draws in a little just before it.
    const crouch = fol('crouch', 0.5 * N.kickAnticipate * G.kick * live, 0.03);
    kickNow = Math.min(1.4, kickNow + (ds < 2 ? 1.2 * dw * Math.exp(-ds / 0.4) : 0));
    V.uHeave.value = 0.5 * kickNow - 0.35 * crouch;
    V.uLurch.value = 0.03 * kickNow * K.motion;
    V.uWave.value.set(ds < 6 ? ds : 0, ds >= 6 ? 0 : dw * (0.4 + 0.6 * Math.min(1, K.motion)), 0, 0);
    rings[2][0] = ds < 6 ? ds : 0; rings[2][1] = ds < 6 ? 0.9 * dw * Math.exp(-ds / 0.8) : 0;
    const snK = G.snare * live;
    for (let i = 0; i < 3; i++) {
      const e = picks.snare[i];
      if (e) V.uSnare.value[i].set(hitX(e.step, cx, ex), hitY(e.step, cy), e.age, e.v * snK * side(e.step)); else V.uSnare.value[i].set(0, 0, 0, 0);
    }

    // ---- the chords, each instrument its own; what goes into the wet; and the sparks the hats throw ----
    let stab = 0, skank = 0, organ = 0, skS = pose.skSide, skAge = 9, stabNew = 0, hat = 0;
    const lx = V.uLight.value.x, ly = V.uLight.value.y;
    const echoK = live * (fresh ? Math.max(0.25, pres.echo) : 1), E = fs.events;
    const mode = K.spark || 'mix', dens = red ? 0.5 * K.detail : K.detail;
    airAt += real; melAt += real; percAt += real;
    for (let i = 0; i < E.length; i++) {
      const e = E[i];
      if (!e.live || e.v < 0.01 || e.age < 0) continue;
      // (Heard for the first time on this frame: nothing is thrown for a hit first seen already old.)
      const born = e.a0 === 0 && e.age < 0.12 && !snapNow;
      if (e.voice === CHORD) {
        if (e.sub === 0) {
          stab += e.v * Math.exp(-e.age / 0.9);
          // (A stab shoves the bodies along its light, the chord's two the furthest.)
          if (born) { stabNew += e.v; const j = 0.07 * e.v * G.stab; for (let b = 0; b < NB; b++) shove(b, lx * j * (b >= 4 ? 1 : 0.35), ly * j * (b >= 4 ? 1 : 0.35)); }
        } else if (e.sub === 1) {
          skank += e.v * (1 - Math.exp(-e.age / 0.01)) * Math.exp(-e.age / 0.22);
          const sd = Math.floor(e.step / 4) % 2 ? 1 : -1;
          if (e.age < skAge) { skAge = e.age; skS = sd; }
          // (A skank rocks the chord's two bodies, one way and then the other.)
          if (born) { const j = 0.045 * e.v * G.skank * sd; shove(4, j, 0.3 * j); shove(5, j, -0.3 * j); shove(2, 0.4 * j, 0); }
        } else organ += e.v * Math.exp(-e.age / 0.7);
      } else if (e.voice === SNARE) {
        // The bloom, in the heart's colour: what its tail laid down since the last frame.
        const sx = hitX(e.step, cx, ex), sy = hitY(e.step, cy);
        deposit(e.id, sx, sy, 0.16, 3.6 * tail(e.v * snK, 0.14, e.a0, e.age), hr, hg, hb);
        // (And the bodies are shoved away from where it landed.)
        if (born) for (let b = 0; b < NB; b++) { const o = bodies[b], dx = o.x - sx, dy = o.y - sy, dd = Math.sqrt(dx * dx + dy * dy) + 0.05, j = 0.085 * e.v * snK * Math.exp(-dd * dd / 1.2) / dd; shove(b, dx * j, dy * j); }
      } else if (e.voice === KICK) {
        // (The kick: every body but the heaviest outward from it, and the heaviest down.)
        if (born) { const j0 = 0.05 * e.v * G.kick * (1 - 0.3 * F.half); shove(0, 0, -0.6 * j0); for (let b = 1; b < NB; b++) { const o = bodies[b], dx = o.x - bodies[0].x, dy = o.y - bodies[0].y, dd = Math.sqrt(dx * dx + dy * dy) + 0.05; shove(b, dx / dd * j0, dy / dd * j0); } }
      } else if (e.voice === BASS) {
        // (A new note of the bass: the two lead bodies give way a little from where it is going.)
        if (born) { const j = 0.03 * e.v * bassK * (e.pitch >= bassSemiWas ? 1 : -1); bassSemiWas = e.pitch; shove(2, 0, j); shove(3, 0, j); }
      } else if (e.voice === ECHO) {
        // A repeat: smaller, cooler, a step nearer the centre, on its side.
        const q = 1 - Math.pow(0.7, e.n), x0 = hitX(e.src, cx, ex), y0 = hitY(e.src, cy), t = Math.min(1, 0.22 * e.n);
        deposit(e.id, x0 + (cx - x0) * q + 0.1 * e.pan, y0 + (cy - y0) * q + 0.04 * e.n, 0.14 * Math.pow(0.86, e.n), 3.6 * tail(e.v * echoK, 0.12, e.a0, e.age), hr + (cr - hr) * t, hg + (cg - hg) * t, hb + (cb - hb) * t);
      } else if (e.voice === HAT) {
        // A hat falls on the liquid, at its place on the section's figure:
        // a ring in the painting (uDrop, below), a dot of light ink into
        // the wet, and sparks off it. A closed one a small dot and two or
        // three motes; an open one (its decay long) wider, and a drift of petals.
        const hv = e.v * G.hat * live, open = e.dur >= 0.35, x = walkX(e.step), y = walkY(e.step), tint = Math.floor(e.step / 2) % 3;
        hat += hv * (1 - Math.exp(-e.age / 0.01)) * Math.exp(-e.age / 0.2);
        if (hv > 0.03) deposit(e.id, x, y, open ? 0.1 : 0.06, (open ? 9 : 11) * tail(hv, 0.09, e.a0, e.age), sparkC[tint * 3], sparkC[tint * 3 + 1], sparkC[tint * 3 + 2]);
        if (born) {
          if (hv > 0.03) throwSparks(Math.round((open ? 7 : 3.6) * dens * (0.5 + hv)), x, y, open ? 0.12 : 0.06, !open, tint, 0.7 + 0.5 * hv, mode, 0);
          fineTo += 1.3;
          airAt = 0;
        }
      }
    }
    // The rain itself: the eight newest hats, each by its age; and the fine shiver under them.
    const hatLv = fol('hat', Math.min(1.2, hat), hat > pose.hat ? 0.03 : 0.3), dropA = G.hat * live * (red ? 0.5 : 0.35 + 0.65 * K.motion);
    pick(fs, HAT, picks.hat, 1.4);
    let spare = 0;
    for (let i = 0; i < DROPS; i++) {
      const e = picks.hat[i], dv = V.uDrop.value[i];
      if (e) { dv.set(walkX(e.step), walkY(e.step), e.age, (0.45 + 0.8 * e.v) * dropA); V.uDropK.value[i] = smooth((e.dur - 0.15) / 0.4); }
      else {
        // (A hat nobody scored, heard in the sound itself: see the sparks, below.)
        const a = spare < 2 ? airDrops[spare++] : null;
        if (a && a.age < 1.2 && a.amp > 0) { dv.set(a.x, a.y, a.age, a.amp * live * (0.35 + 0.65 * K.motion)); V.uDropK.value[i] = 0.2; } else dv.set(0, 0, 0, 0);
      }
    }
    airDrops[0].age += real; airDrops[1].age += real;
    // (The shiver goes on a step with each hat, and idles between.)
    fineTo += real * 1.5 * (1 - 0.9 * X.cloudFreeze);
    fineT = snapNow ? fineTo : fineT + (fineTo - fineT) * (1 - Math.exp(-real / 0.07));
    if (fineTo > 1e4) { fineTo -= 1e4 - (1e4 % TAU); fineT = fineTo; }
    V.uFine.value.set(0.006 * hatLv * Math.min(1.5, K.motion), fineT, 0.22 * Math.min(1.2, 0.3 + 0.7 * K.detail));
    const stabV = fol('stab', Math.min(1.3, stab * G.stab * live + 0.3 * X.ghostThrow), 0.04);
    V.uStab.value = stabV;
    pose.skSide = skS; pose.skank = Math.min(1.3, skank * G.skank * live);
    V.uSkank.value.set(pose.skank, skS, 0.5 + 0.3 * skS);
    V.uOrgan.value.set(fol('organ', Math.min(1.2, organ * G.organ * live), 0.12), flowT * 0.8, 0);
    // The light turns with the chord, the short way round.
    const lightT = hh(0, 13) * TAU + 1.9 * F.chordIndex + 1.5 * lightSpread + 0.02 * flowT;
    if (snapNow) lightAz = lightT;
    else { let d = (lightT - lightAz) % TAU; if (d > Math.PI) d -= TAU; if (d < -Math.PI) d += TAU; lightAz += d * (1 - Math.exp(-real / 0.3)); }
    V.uLight.value.set(Math.cos(lightAz), Math.sin(lightAz));

    // ---- where each visitor is, in the wet and for the bodies it takes hold of ----
    const lift = fol('lift', c01(0.5 * lvSigh + 0.6 * X.sweep + (Au.has ? 0.5 * (Au.centroid - 0.45) * (0.4 + 0.6 * lead) : 0.25 * (N.bassPitch - 0.5)) + 0.25 * ten) - 0.15 * breath, 0.5);
    // The tune's height: its pitch where the sound can be heard and a tone stands out of it; else how bright the middle is.
    const heard = Au.has > 0 && Au.conf > 0.25, yOf = semi => Math.max(-0.8, Math.min(0.8, -0.9 + 2.2 * semi / 39)) * hy;
    const melY = fol('melY', heard ? yOf(Au.semi) : cy + (0.16 + (Au.has ? 0.7 * (Au.centroid - 0.5) : 0.12 * Math.sin(flowT * 0.21))) * Math.min(1, hy / 0.5), heard ? 0.07 : 0.18);
    const P = A.uVisP.value, hornS = hh(3, 70) < 0.5 ? -1 : 1, sa = flowT * 1.1, orb = Math.min(0.33, 0.7 * hx);
    P[0].set(0, melY, 0.062, 0);
    P[1].set(cx + hornS * 0.4 * hx, cy - 0.05 + 0.08 * Math.sin(flowT * 0.3), 0, 0);
    P[2].set(cx + orb * Math.cos(sa), cy + orb * Math.sin(sa) * Math.min(1.6, hy / 0.5), 0, 0);
    P[4].set(0, cy - 0.12 * hy + 0.4 * hy * Math.sin(flowT * 0.11), 0, 0);
    P[5].set(cx - 0.55 * hx * hornS * 0.6, cy + 0.1, 0, 0);

    // ---- the bodies: a lamp's wax ----
    // Warm below the line and cooling above it, so they rise and sink and
    // never settle; drawn a little round the frame; kept apart where two
    // would sit on each other; and each visitor takes hold of one or two.
    for (let i = 0; i < NB; i++) bodies[i].tk = 0;
    const mx = Math.sin(flowT * 0.31);
    if (lvMel > 0.02) { steer(2, cx + 0.62 * hx * mx, melY, 1.5 * lvMel); steer(3, cx + 0.62 * hx * Math.sin(flowT * 0.31 + 2.3), melY - 0.1, 1.1 * lvMel); }
    if (lvSiren > 0.02) steer(3, P[2].x, P[2].y, 1.8 * lvSiren);
    if (lvHorn > 0.02) steer(4, P[1].x - hornS * 0.1, P[1].y, 1.3 * lvHorn);
    if (lvVoice > 0.02) steer(5, P[5].x, P[5].y, 1.1 * lvVoice);
    if (tapeMel > 0.02) steer(2, cx + 0.5 * hx * mx, cy + 0.2 * hy, tapeMel);
    // (A chord's turn turns the drift; a flip turns it back the other way.)
    const turnTo = (F.flip > 0.5 ? -1 : 1) * (1 + 1.6 * F.chordTurn + 0.6 * F.chordApproach);
    circ = fol('turn', turnTo, 0.4);
    // The section's current: a turn or none, and a strain (in along one
    // axis, out along the other) whose axis each change of chord swings a
    // quarter round. (It was one slow turn for the whole track.)
    const sA = fol('strainA', sec.strainA + 0.5 * Math.PI * (F.chordIndex % 2) + 0.4 * F.chordTurn, 0.6), c2 = Math.cos(2 * sA), s2 = Math.sin(2 * sA), rotK = sec.rot * circ;
    // ---- pitch: each body's note calls it to a place, and turns its colour ----
    const hold1 = c01(hold), kN = red ? 0 : Math.min(1.2, 0.4 + 0.6 * K.motion), bF = fifths(N.bassSemi);
    const bx = 0.8 * hx * bF, by = hy * (-0.74 + 1.05 * N.bassPitch);
    if (N.bassStep !== bassStepWas) { bassStepWas = N.bassStep; prevBX = curBX; prevBY = curBY; }
    curBX = bx; curBY = by;
    call(0, bx, by, 0.85 * hold1 * kN, 0.13, 0.9 * bF * hold1);
    call(1, prevBX, prevBY, 0.5 * hold1 * kN, 0.3, 0.5 * bF * hold1);
    const root12 = sc ? sc.root || 0 : 0, leadW = heard ? c01(1.4 * lead) * c01(2 * Au.conf) : 0, tuneHue = heard ? 0.9 * fifths(Au.note + 9 - root12) * c01(0.3 + lead) : 0;
    call(2, bodies[2].x, melY, 0.8 * leadW * kN, 0.08, tuneHue);
    call(3, bodies[3].x, melY - 0.12 * hy, 0.5 * leadW * kN, 0.3, 0.7 * tuneHue);
    const crt = ((Math.round(F.chordRoot) % 12) + 12) % 12, cF = fifths(F.chordRoot), chordW = (0.35 + 0.3 * chordE) * kN;
    call(4, 0.62 * hx * cF + 0.12 * hx, hy * (-0.08 + 0.6 * crt / 11), chordW, 0.5, 0.75 * cF);
    call(5, 0.62 * hx * fifths(F.chordRoot + F.chordSpan) - 0.12 * hx, hy * (0.22 + 0.5 * crt / 11), chordW, 0.7, 0.75 * fifths(F.chordRoot + F.chordSpan));
    const hollow = fol('hollow', F.hollow, 0.5);
    const dtb = red ? 0 : Math.min(0.05, real) * run * rate;
    const burst = Math.min(1, stabNew) * G.stab * live;
    for (let i = 0; i < NB; i++) {
      const b = bodies[i], heavy = i < 2;
      if (snapNow) { b.vx = b.vy = 0; }
      // The line it floats at: the heavy ones low, riding the bass's pitch; all of them up with the lift.
      const eq = hy * ((heavy ? -0.5 + 0.7 * (N.bassPitch - 0.5) * bassK : 0.05) + 0.7 * lift);
      const want = c01(0.5 - (b.y - eq) / (0.55 * hy));
      let ax = 0, ay = 0;
      b.heat += (want - b.heat) * (1 - Math.exp(-dtb * (heavy ? 0.28 : 0.42)));
      // What the music warms: a stab two of them, the organ all a little, a visitor the ones it holds.
      if (i >= 4) b.heat = Math.min(1, b.heat + 0.55 * burst);
      const warm = Math.min(1, b.tk) * 0.9 + 0.25 * pose.organ;
      if (warm > b.heat) b.heat += (warm - b.heat) * (1 - Math.exp(-real * 2));
      ay += (b.heat - 0.5) * (heavy ? 0.12 : 0.2);
      const ux = b.x / Math.max(0.5, hx), uy = b.y / Math.max(0.5, hy);
      ax += -uy * rotK + (c2 * ux + s2 * uy) * sec.strain; ay += ux * rotK + (s2 * ux - c2 * uy) * sec.strain;
      // (Its home in this section: the next one has another.)
      ax -= (b.x - homes[i * 2] * 1.45 * hx) * 0.075;
      if (!heavy) ay -= (b.y - homes[i * 2 + 1] * 1.3 * hy) * 0.04;
      if (b.tk > 0) { ax += (b.tx - b.x) * 0.9 * b.tk; ay += (b.ty - b.y) * 0.9 * b.tk; }
      for (let j = 0; j < NB; j++) {
        if (j === i) continue;
        const o = bodies[j], dx = b.x - o.x, dy = b.y - o.y, dd = Math.sqrt(dx * dx + dy * dy) + 1e-4, reach = 0.75 * (b.r + o.r);
        if (dd < reach) { const f = 0.22 * (1 - dd / reach) / dd; ax += dx * f; ay += dy * f; }
      }
      const wxl = hx + 0.1, wyl = hy + 0.12;
      if (b.x > wxl) ax -= (b.x - wxl) * 3; else if (b.x < -wxl) ax -= (b.x + wxl) * 3;
      if (b.y > wyl) ay -= (b.y - wyl) * 3; else if (b.y < -wyl) ay -= (b.y + wyl) * 3;
      b.vx += ax * dtb; b.vy += ay * dtb;
      const dmp = Math.exp(-dtb * (1.1 + 1.2 * Math.min(1, b.tk)));
      b.vx *= dmp; b.vy *= dmp;
      b.x += b.vx * dtb; b.y += b.vy * dtb;
      // How big: the heavy ones swell with the held bass; every one heaves on the kick.
      const rTo = BODY_R[i] * (1 + (heavy ? 0.3 * hold : 0.1 * mel + 0.12 * Math.min(1, b.tk)) + 0.1 * lvSigh) * (1 - 0.3 * hollow);
      b.r += (rTo - b.r) * (snapNow ? 1 : 1 - Math.exp(-real / 0.12));
      const r = b.r * (1 + 0.1 * kickNow - 0.05 * crouch), app = run * rate;
      // In the music's own time: toward its note's place, and what the hits have shoved it (which it comes back from).
      {
        const gw = b.gw * (1 - 0.7 * Math.min(1, b.tk)), kn = snapNow ? 1 : 1 - Math.exp(-real / b.gt), kj = snapNow ? 0 : Math.exp(-real / 0.42), ks = snapNow ? 1 : 1 - Math.exp(-real / 0.055);
        b.nx += ((b.gx - b.x) * gw - b.nx) * kn; b.ny += ((b.gy - b.y) * gw - b.ny) * kn;
        b.jx = Math.max(-0.25, Math.min(0.25, b.jx * kj)); b.jy = Math.max(-0.25, Math.min(0.25, b.jy * kj));
        b.sx += (b.jx - b.sx) * ks; b.sy += (b.jy - b.sy) * ks;
        b.hue += (b.hueTo - b.hue) * (snapNow ? 1 : 1 - Math.exp(-real / 0.15));
      }
      blobU[i].set(b.x + b.nx + b.sx, b.y + b.ny + b.sy, 1 / (r * r), b.heat);
      V.uBlobH.value[i] = b.hue;
      // (What it carries, as fast as it is seen to go; its lens; and drawn out tall as it rises.)
      blobV[i].set(b.vx * app, b.vy * app, (heavy ? 0.3 + 0.14 * hold : 0.27 + 0.1 * Math.min(1, b.tk)) * Math.min(1.2, 0.4 + 0.6 * K.motion), 1 + Math.min(0.45, 4 * Math.abs(b.vy) * app));
    }
    // The kick's ring leaves the heaviest body, wherever it has drifted to
    // (followed slowly: a ring does not slide). Never a fixed place.
    origin.set(fol('ox', bodies[0].x, 0.8), fol('oy', bodies[0].y, 0.8));
    V.uBody.value = fol('body', (0.75 + 0.35 * mel) * (1 - 0.4 * washed) * (1 - 0.35 * hollow), 0.5);

    // ---- spring, and the master strip ----
    const spr = Math.max(X.springStrike, fresh ? c01((S.spring - 0.3) * 1.6) : 0) * live;
    V.uSpring.value.set(fol('spring', spr, spr > pose.spring ? 0.01 : 0.25), flowT * 26 + fs.rel * 8, 0);
    V.uSweep.value = fol('sweep', X.sweep, 0.12);
    V.uFrost.value = fol('frost', X.cloudFreeze, 0.3);
    // (The chop gates on the sixteenth, eight times a second at 120: followed slowly, it breathes.)
    V.uChop.value.set(fol('chop', X.spaceChop, 0.09), flowT * 0.7, 0);
    V.uBreath.value = breath; V.uOuter.value = fol('outer', 0.55 * breath + 0.3 * F.fakeHold, 0.12);
    V.uFake.value = F.fakeHold > 0 && F.fakeSecs < 4 ? 0.9 * (1 - Math.exp(-F.fakeSecs / 0.02)) * Math.exp(-F.fakeSecs / 0.35) : 0;
    // (The limiter working: the whole picture a little hotter.)
    const lim = fol('lim', L.limiterGr, 0.2);
    V.uHeart.value = fol('heart', 0.6 * ten + 0.25 * F.peak + 0.3 * dw * Math.exp(-ds / 1.5) + 0.05 * mel + 0.12 * lim, 0.1);
    V.uSat.value = fol('sat', (1 - 0.18 * F.inBreakdown * (1 - ten)) * (1 + 0.2 * ten) * (1 - 0.4 * washed) * (1 - 0.3 * F.airlockVoid) * (1 - 0.15 * X.recede) * (1 + 0.18 * lim), 0.4);
    V.uRelief.value = fol('relief', (1 - 0.6 * F.inBreakdown * (1 - ten)) * (1 - 0.5 * washed) + 0.5 * ten, 0.4);
    // The ghost throw mutes the dry and leaves the wet; the return opens the wet.
    V.uDry.value = fol('dry', (1 - 0.35 * X.ghostThrow) * (1 - 0.05 * third) * (1 - 0.25 * washed) * (1 - 0.12 * X.recede), 0.08);
    V.uWet.value = fol('wet', (0.78 + 0.2 * third + 0.5 * X.ghostThrow + 0.35 * dw * Math.exp(-ds / 4) + 0.3 * washed) * (fresh ? 0.5 + 0.6 * Math.min(1, pres.echo + pres.chamber) : 1), 0.1);
    // Never to black: the breath dims the plate, the airlock leaves its colour.
    V.uGain.value = fol('gain', (1 - 0.4 * F.arrive * F.arrive) * (1 - 0.25 * breath) * (1 - 0.55 * F.airlockVoid) * (0.55 + 0.45 * live) * (0.6 + 0.17 * fs.dyn), 0.1);
    V.uLod.value = 3.2 * Math.max(0, K.soft - 0.4) + 1.2 * washed + 0.6 * F.inBreakdown * (1 - ten);
    V.uMove.value = red ? 0 : 1;
    // The desk's own effects: the chorus and the phaser drift the colour along the rims; the ring and the
    // resonator stand the wet in soft rings; the tunnel draws the wet inward.
    V.uIrid.value.set(fol('irid', 0.55 * D.chorus, 0.4), flowT * 1.1);
    V.uRingK.value.set(fol('ring', 0.3 * Math.max(D.ring, 0.7 * D.metal), 0.4), flowT * 4);

    // ---- the wet's physics: how fast it is carried, how long it stays, how far it spreads ----
    const frz = X.cloudFreeze, runaway = X.runaway, smear = fol('smear', X.smear, 0.3);
    shared.uVel.value = 0.11 * run * (1 + 0.8 * ten + 0.3 * F.peak + 0.9 * smear + 0.5 * mel) * (1 - 0.95 * frz);
    shared.uCurl.value = 0.5 * runaway * run * (1 - frz);
    A.uCarry.value = 0.8 * (1 - 0.95 * frz);
    A.uTunnel.value = fol('tunnel', 0.2 * D.tunnel, 0.5) * run * (1 - frz);
    // (How long it stays: the echo's own feedback, where the desk says; 1 at its resting 0.55.)
    const stay = 1 / ((1.0 + 0.5 * third + (fresh ? 1.6 * Math.min(1, pres.echo) : 0.8 * X.echoThrow)) * (0.6 + 0.73 * D.echoFb));
    const keepRate = (stay + (1 / 24.5 - stay) * c01(runaway)) * (1 - 0.6 * washed) * (1 - 0.97 * frz) * (1 - 0.7 * breath);
    A.uKeep.value = Math.exp(-keepRate / paint.rate);
    A.uDiff.value = fol('diff', c01(0.04 + 0.1 * K.soft + 0.35 * Math.min(1, pres.chamber) * (fresh ? 1 : 0.4) + 0.3 * D.cloud + 0.45 * washed + 0.35 * F.inBreakdown * (1 - ten) + 0.3 * smear) * (1 - frz), 0.3);
    A.uCoolK.value = (1 - Math.exp(-1 / 1.5 / paint.rate)) * (1 - frz);
    A.uAsp.value = aspect;
    // The visitors' ink (brighter where the sound itself is bright just now).
    const pr = Au.has ? 0.75 + 0.5 * Au.pres : 1;
    vis[0] = fol('vis0', lvMel * pr, 0.12); vis[1] = fol('vis1', lvHorn * pr, 0.15); vis[2] = fol('vis2', lvSiren * pr, 0.12);
    const lvPerc = Math.max(Vs.perc * (0.3 + 0.7 * N.hatShimmer), now('perc')) * live;
    vis[3] = fol('vis3', lvPerc, 0.05); vis[4] = fol('vis4', lvSigh, 0.4);
    vis[5] = fol('vis5', lvVoice, 0.2);
    A.uPercSeed.value = Math.floor(fs.stepF / 2) % 64;

    // ---- the sparks the rest of the music throws ----
    if (!snapNow && live > 0.3) {
      // The hand drums: warm motes rising off the heavy body, on the hats' own pulse.
      if (lvPerc > 0.25 && percAt > 0.11 && (N.hatShimmer > 0.85 || now('perc') > 0.6)) { percAt = 0; throwSparks(Math.round(2 * dens), bodies[1].x, bodies[1].y + 0.5 * bodies[1].r, 0.16, false, 3, 0.8, mode, 0.05); }
      // A struck spring: a scatter of small ones across the middle.
      if (spr > 0.5 && sprWas <= 0.5) for (let j = 0; j < Math.round(9 * dens); j++) throwSparks(1, (rand() - 0.5) * 1.6 * hx, cy + (rand() - 0.5) * 0.7 * hy, 0.02, true, 0, 0.7, mode === 'mix' ? 'motes' : mode, 0);
      // The return: a slow veil of them, rising and spreading. (Not a burst.)
      if (ds < 0.25 && dropWas >= 0.25 && dw > 0.3) for (let j = 0; j < Math.round(20 * dens * dw); j++) throwSparks(1, origin.x + (rand() - 0.5) * 1.4 * hx, origin.y + (rand() - 0.5) * 0.9 * hy, 0.03, false, j % 4, 0.75, mode, 0.03);
      // What the score did not know of, heard in the sound itself: something
      // bright at the top with no hat scored for it, and a new note in the middle.
      // (The first falls as a hat does, where the figure is now.)
      if (Au.has && Au.airFlux > 0.8 && Au.air > 0.45 && airAt > 0.14) {
        airAt = 0;
        const x = walkX(fs.stepF), y = walkY(fs.stepF), a = airDrops[airN++ % 2];
        a.x = x; a.y = y; a.age = 0; a.amp = 0.85 * G.hat;
        throwSparks(Math.round(2 * dens), x, y, 0.045, true, 1, 0.6, mode, 0);
      }
      // A new note of the tune, heard: a mote and a dot of ink at its
      // height, across the frame by where the two bars are, in its own colour.
      if (heard && Au.noteAge === 0 && melAt > 0.07) {
        melAt = 0;
        const x = 0.8 * hx * (2 * ((fs.barF / 2) % 1) - 1), y = yOf(Au.note), an = Math.atan2(tones[11], tones[10]) + hue + 1.1 * fifths(Au.note + 9 - root12), g = 0.45 + 0.55 * c01(lead + 0.5 * chordE);
        labRgb(0.82, 0.15 * Math.cos(an), 0.15 * Math.sin(an), noteC, 0);
        sparkC[12] = noteC[0]; sparkC[13] = noteC[1]; sparkC[14] = noteC[2];
        deposit(3000000 + (noteN++ % 64), x, y, 0.075, 0.6 * g, noteC[0], noteC[1], noteC[2]);
        throwSparks(Math.max(1, Math.round(1.6 * dens)), x, y, 0.03, false, 4, 1.1 * g, mode === 'mix' ? 'motes' : mode, 0.01);
      } else if (Au.has && !heard && Au.melFlux > 0.78 && lead > 0.2 && melAt > 0.2) { melAt = 0; throwSparks(Math.round(2 * dens), cx + (rand() - 0.5) * 1.5 * hx, lvMel > 0.1 ? melY + 0.05 * (rand() - 0.5) : bodies[2].y, 0.05, true, 0, 0.75, mode, 0.02); }
    }
    sprWas = spr; dropWas = ds;
    // Each as old as it is: up quickly (never at once), then away; drifting
    // with the body it is nearest; held in the air by a freeze, let sink by the brake.
    const dtp = Math.min(0.05, real) * (1 - 0.97 * frz) * (1 - 0.8 * X.tapeBrake) * (0.25 + 0.75 * Math.min(1, fs.speed / 0.5 + fs.standby));
    sparkLive = 0;
    if (snapNow) for (let i = 0; i < SPARKS; i++) sp.life[i] = 0;
    for (let i = 0; i < sparkN; i++) {
      const o4 = i * 4;
      if (!(sp.life[i] > 0)) { iPos[o4 + 2] = 0; iCol[o4] = iCol[o4 + 1] = iCol[o4 + 2] = 0; continue; }
      sp.age[i] += dtp;
      const t = sp.age[i] / sp.life[i];
      if (t >= 1) { sp.life[i] = 0; iPos[o4 + 2] = 0; iCol[o4] = iCol[o4 + 1] = iCol[o4 + 2] = 0; continue; }
      const kind = sp.kind[i];
      if (!red) {
        const b = bodies[i % NB], dx = sp.x[i] - b.x, dy = sp.y[i] - b.y, near = Math.exp(-(dx * dx + dy * dy) / (2.5 * b.r * b.r));
        sp.vy[i] -= (kind === 2 ? 0.045 : 0.012) * dtp + 0.12 * X.tapeBrake * dtp;
        sp.x[i] += (sp.vx[i] + 0.6 * near * blobV[i % NB].x + (kind === 2 ? 0.03 * Math.sin(sp.spin[i]) : 0)) * dtp;
        sp.y[i] += (sp.vy[i] + 0.6 * near * blobV[i % NB].y) * dtp;
        sp.spin[i] += sp.w[i] * dtp;
      }
      const env = (1 - Math.exp(-sp.age[i] / (red ? 0.12 : 0.035))) * (1 - t) * (1 - t) * (kind === 2 ? 1 : 0.8 + 0.2 * Math.sin(sp.ph[i] + sp.age[i] * 11));
      iPos[o4] = sp.x[i]; iPos[o4 + 1] = sp.y[i]; iPos[o4 + 2] = sp.size[i] * (kind === 1 ? 0.7 + 0.3 * t : 1); iPos[o4 + 3] = sp.spin[i];
      const flut = kind === 2 ? 0.3 + 0.7 * Math.abs(Math.cos(1.7 * sp.spin[i] + sp.ph[i])) : 1, g = env * live * (kind === 2 ? 0.55 + 0.45 * flut : 1);
      iCol[o4] = sp.cr[i] * g; iCol[o4 + 1] = sp.cg[i] * g; iCol[o4 + 2] = sp.cb[i] * g;
      iShp[i * 2] = kind; iShp[i * 2 + 1] = flut;
      sparkLive++;
    }
    sparkMat.uniforms.uExt.value.set(ex, ey);
    if (fs.jump || first) reseed = true;
    first = false;
  }

  // Over the picture, into the same pixels: every spark in one draw, and none when there is none.
  function overlay(target) {
    if (!sparkLive || !sparkMesh) { if (sparkGeo) sparkGeo.instanceCount = 0; return; }
    sparkGeo.instanceCount = sparkN;
    sparkGeo.attributes.iPos.needsUpdate = true; sparkGeo.attributes.iCol.needsUpdate = true; sparkGeo.attributes.iShp.needsUpdate = true;
    renderer.setRenderTarget(target);
    renderer.render(sparkScene, cam);
  }

  // (How much of each visitor's ink a second: the melodica twice what it was, and wider.)
  const VIS_RATE = [1.6, 0.6, 1.7, 3.0, 0.4, 0.7];
  // Before a step of the canvas: what waited goes into the first step
  // after it; a visitor's ink and the crests' trace into every one.
  function beforeStep(i, h) {
    for (let j = 0; j < DEPS; j++) {
      const s = slots[j];
      if (i === 0 && s.amt > 0) { A.uDep.value[j].set(s.x, s.y, s.r, s.amt); A.uDepC.value[j].set(s.cr, s.cg, s.cb); s.amt = 0; s.id = -1; }
      else A.uDep.value[j].w = 0;
    }
    for (let j = 0; j < 6; j++) A.uVis.value[j] = vis[j] > 0.003 ? vis[j] * VIS_RATE[j] * h : 0;
    for (let j = 0; j < 3; j++) A.uRing.value[j].set(rings[j][0], rings[j][1] * h, j < 2 ? 0.95 : 1.1, j < 2 ? 0.1 : 0.16);
    A.uClear.value = reseed ? 1 : 0; reseed = false;
  }
  function afterSteps(n, frac) { V.uResid.value = frac / paint.rate; }

  return { paint, init, attach, applySignature, update, overlay, resize, quality, lost, beforeStep, afterSteps, setPlateTexture,
    get moodName() { return MOODS[moodI][0]; }, get sceneName() { return external ? 'A picture from outside' : ARCHETYPES[arch]; }, get sceneId() { return external ? 'external' : ['horizon', 'eddy', 'braid', 'veils'][arch]; }, get bakes() { return bakes; }, get sparks() { return sparkLive; },
    // (For the checks: the section it is in, where it looks, the hats' rings in flight, and each body as it is drawn.)
    get state() { return { section: sec.i, pan: [pose.panX, pose.panY], zoom: pose.secZoom, drops: V.uDrop.value.filter(d => d.w > 0).length, bodies: blobU.map((b, i) => [b.x, b.y, V.uBlobH.value[i]]), half: [hx, hy] }; },
    dispose() {
      for (const p of plates) if (p) { p.color.dispose(); p.field.dispose(); }
      if (grain) grain.dispose(); if (phrase) phrase.dispose(); if (mBake) mBake.dispose(); if (mDerive) mDerive.dispose(); if (quad) quad.geometry.dispose();
      if (sparkGeo) sparkGeo.dispose(); if (sparkMat) sparkMat.dispose();
    } };
}

// direct: drawn once, at the pixels it is shown at. steady: the glass does
// not pump for it. looks: plain until one is chosen.
export default { id: 'optical_desk', name: 'Optical Desk', genre: 'All', painted: true, direct: true, steady: true, looks: 'clear', create };
