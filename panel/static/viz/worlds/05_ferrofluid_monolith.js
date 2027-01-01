// World 05, Ferrofluid Monolith: a darkroom with one sculpture in it. A
// core of black liquid metal hovers over a gridded concrete floor, under
// an oculus of light, inside a ring of pillars that the fog mostly keeps.
// A field raises needles on the liquid; thin sheets of laser light turn
// through the air about it, draw lines on whatever they cross, and are
// mirrored along every needle.
//
// The core is a sphere made of caps, one on every point of a Fibonacci
// lattice, so each needle has its own mesh and a true tip. The lasers are
// planes known to every shader: one pass over the whole picture integrates
// them through the air, the room draws where they land, the core reflects
// them, the dust lights up inside them.
//
// Who owns what when cues coincide (VISUALIZER_SPEC.md, 10.1): the
// airlock, then the return, then the build own the camera; the lasers and
// the core are the architecture the build and the breakdown move; kicks,
// throws, strikes and visitors stay on the floor and the surfaces.
//
// Everything is placed from the riddim's seed and an object's own index.
// Nothing is allocated in update().
import * as THREE from '../three.js';

const R0 = 3.2, WALL = 120, CEIL = 56;

const common = npl => `
#define NPL ${npl}
#define WALL ${WALL}.0
#define CEIL ${CEIL}.0
uniform vec4 uPl[NPL];      // a laser's plane about the core: normal, offset
uniform vec3 uPi[NPL];      // how bright, how far from the light's colour to the accent's, and its ring's radius
uniform vec3 uC, uBg, uPrimary, uAccent;
uniform float uTime, uFog, uVoid, uRc, uBox, uHorizon, uUnder, uSig, uReach;
float hash12(vec2 p){ vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float vnoise(vec2 p){ vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash12(i), hash12(i + vec2(1.0, 0.0)), f.x), mix(hash12(i + vec2(0.0, 1.0)), hash12(i + vec2(1.0, 1.0)), f.x), f.y); }
// The colour drifts: a slow field between the light and the accent, through the air and over every surface.
float drift(vec3 p){ return 0.5 + 0.5 * sin(p.x * 0.11 + uTime * 0.23 + 1.7 * sin(p.z * 0.09 - uTime * 0.17) + p.y * 0.13); }
vec3 lcol(int i){ return mix(uPrimary, uAccent, uPi[i].y) * uPi[i].x; }
vec3 lcolAt(int i, vec3 p){ return mix(uPrimary, uAccent, clamp(uPi[i].y + 0.4 * (drift(p + float(i) * 9.0) - 0.5), 0.0, 1.0)) * uPi[i].x; }
float lfall(vec3 p){ float r = length(p - uC); return exp(-r * 0.03) * smoothstep(uReach, uReach - 14.0, r); }
float hfall(vec3 p){ return exp(-length(p - uC) * 0.011); }
vec3 fogged(vec3 col, vec3 w){
  float f = 1.0 - exp(-length(w - cameraPosition) * uFog);
  vec3 air = uBg + mix(uPrimary, uAccent, drift(w * 0.6)) * 0.010 * uBox;
  return mix(col, air * (1.0 - 0.9 * uVoid), f);
}`;

// Where the lasers land on a surface: a thin line, and a little spill.
const HITS = `
vec3 laserHit(vec3 w){
  vec3 q = w - uC, c = vec3(0.0);
  for (int i = 0; i < NPL; i++) {
    float s = dot(q, uPl[i].xyz) - uPl[i].w;
    c += lcolAt(i, w) * (exp(-s * s / 1.3) * 0.06 + 0.006 / (1.0 + s * s * 0.25));
  }
  return c * hfall(w);
}`;

// What the liquid metal sees: the oculus, two strip lights, the slot of
// light along the far wall, the dark floor, and every laser as a line.
const ENV = `
uniform float uKickGlow; uniform vec3 uBoxCol;
vec3 env(vec3 r, float fw){
  vec3 c = vec3(0.0);
  // the softbox overhead, and the bright edge of its frame
  c += uBoxCol * uBox * 0.85 * smoothstep(0.52 - fw, 0.7 + fw, r.y) * (1.0 - 0.8 * smoothstep(0.90 - fw, 0.96 + fw, r.y));
  c += uBoxCol * uBox * 0.35 * exp(-pow((r.y - 0.5) / (0.12 + fw), 2.0));
  c += uPrimary * uBox * 0.03 * smoothstep(-0.1, 0.6, r.y);
  vec2 h = r.xz / max(length(r.xz), 1e-3);
  float tall = smoothstep(-0.15, 0.05, r.y) * smoothstep(0.5, 0.3, r.y);
  float a1 = dot(h, vec2(0.80, 0.60)), l1 = dot(h, vec2(-0.60, 0.80));
  float a2 = dot(h, vec2(-0.91, 0.42)), l2 = dot(h, vec2(-0.42, -0.91));
  float ws = 0.17 + fw;
  c += mix(uBoxCol, vec3(1.0), 0.2) * uBox * 1.2 * exp(-l1 * l1 / (ws * ws)) * smoothstep(0.0, 0.3, a1) * tall;
  c += mix(uPrimary, uAccent, 0.5) * uBox * 0.6 * exp(-l2 * l2 / (ws * ws * 0.4)) * smoothstep(0.0, 0.3, a2) * tall;
  float wh = 0.09 + fw;
  c += uAccent * uHorizon * (0.55 * exp(-pow((r.y - 0.03) / wh, 2.0)) + 0.09 * exp(-r.y * r.y / 0.06));
  float down = smoothstep(0.0, -0.5, r.y);
  c += (uBg * 0.8 + uPrimary * (0.012 * uBox + 0.5 * uUnder) + uAccent * 0.12 * uKickGlow) * down;
  for (int i = 0; i < NPL; i++) {
    float l = dot(r, uPl[i].xyz), w = 0.10 + fw;
    c += lcol(i) * exp(-l * l / (w * w)) * 0.08;
  }
  return c * (1.0 - 0.9 * uVoid);
}`;

// ---- the core: a cap of liquid on every lattice point ----
const CORE_V = npl => common(npl) + `
attribute vec3 iQ; attribute vec2 iH;
uniform float uCap, uSpike, uUni, uHmax, uRidge, uMelt, uOcta, uRipple, uSpring, uTremble, uSharp, uPoly, uPolyN;
uniform vec3 uPole, uLean, uInvS2;
varying vec3 vW, vN, vDir; varying float vX, vHt, vHash, vLift;
float rbase(vec3 d){
  float r = 1.0;
  r += uRidge * 0.016 * sin(4.0 * d.y + 1.7 * sin(3.0 * d.x + uTime * 0.6) + 1.3 * sin(2.5 * d.z - uTime * 0.4));
  r += uMelt * 0.30 * sin(d.x * 2.3 + uTime * 0.7) * sin(d.y * 2.9 - uTime * 0.5 + 1.0) * sin(d.z * 2.1 + uTime * 0.6 + 2.0);
  r += uRipple * 0.010 * sin(dot(d, vec3(17.0, 23.0, 13.0)) + uTime * 9.0) * sin(dot(d, vec3(-11.0, 7.0, 19.0)) - uTime * 6.0);
  r += uSpring * (0.07 * (3.0 * d.y * d.y - 1.0) + 0.03 * sin(d.y * 11.0));
  float oc = 1.0 / (abs(d.x) + abs(d.y) + abs(d.z));
  return mix(r, r * oc * 1.5, uOcta);
}
vec3 P(vec2 a, vec3 t1, vec3 t2, float fld, vec3 ld){
  float x = length(a), rho = x * uCap;
  vec3 d = normalize(iQ * cos(rho) + (a.x * t1 + a.y * t2) * (x > 1e-4 ? sin(rho) / x : uCap));
  // a needle, or a crystal: the same cap with a polygon for its section
  float seg = 6.2832 / uPolyN, xp = x * cos(seg * 0.5) / cos(mod(atan(a.y, a.x) + 6.2832, seg) - seg * 0.5) * 1.12;
  float xm = mix(x, xp, uPoly), prof = pow(max(1.0 - xm * xm, 0.0), uSharp * 1.15);
  return d * (rbase(d) - 0.002 * x * x) + ld * (fld * prof * uHmax);
}
void main(){
  vec3 t1 = normalize(cross(iQ, vec3(0.0, 1.0, 0.0))), t2 = cross(iQ, t1);
  float pole = smoothstep(-0.35, 0.85, dot(iQ, uPole));
  float fld = uSpike * mix(0.2 + 0.8 * pole, 1.0, uUni) * (0.55 + 0.45 * iH.x);
  fld *= 1.0 + uRipple * 0.32 * sin(dot(iQ, vec3(5.0, 7.0, 3.0)) * 2.0 - uTime * 7.0);
  fld *= 1.0 + uTremble * 0.25 * sin(uTime * 31.0 + iH.x * 40.0);
  // Under a threshold the liquid stays smooth; over it the needles stand.
  fld = max(fld, 0.0); fld *= smoothstep(0.03, 0.3, fld);
  vec3 ld = normalize(iQ + uLean + 0.12 * uSpring * vec3(sin(iH.x * 31.0), 0.0, cos(iH.x * 17.0)));
  vec2 a = position.xy;
  vec3 p0 = P(a, t1, t2, fld, ld), p1 = P(a + vec2(0.03, 0.0), t1, t2, fld, ld), p2 = P(a + vec2(0.0, 0.03), t1, t2, fld, ld);
  vec3 n = normalize(cross(p1 - p0, p2 - p0));
  vec4 w = modelMatrix * vec4(p0, 1.0);
  vW = w.xyz; vN = normalize(mat3(modelMatrix) * (n * uInvS2)); vDir = normalize(p0);
  vX = length(a); vHt = fld; vHash = iH.x; vLift = length(p0) - rbase(vDir);
  gl_Position = projectionMatrix * viewMatrix * w;
}`;
const CORE_F = npl => common(npl) + ENV + `
uniform float uF0, uFacet, uFacetAll, uIrid, uTip, uMelt, uFrost, uGhost, uGlass, uEmber;
varying vec3 vW, vN, vDir; varying float vX, vHt, vHash, vLift;
float h3(vec3 p){ p = fract(p * 0.3183099 + 0.1); p *= 17.0; return fract(p.x * p.y * p.z * (p.x + p.y + p.z)); }
float n3(vec3 p){ vec3 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(mix(h3(i), h3(i + vec3(1,0,0)), f.x), mix(h3(i + vec3(0,1,0)), h3(i + vec3(1,1,0)), f.x), f.y),
             mix(mix(h3(i + vec3(0,0,1)), h3(i + vec3(1,0,1)), f.x), mix(h3(i + vec3(0,1,1)), h3(i + vec3(1,1,1)), f.x), f.y), f.z); }
void main(){
  vec3 v = normalize(cameraPosition - vW);
  vec3 n = normalize(vN);
  if (uFacet > 0.001) {
    vec3 fn = normalize(cross(dFdx(vW), dFdy(vW)));
    if (dot(fn, v) < 0.0) fn = -fn;
    n = normalize(mix(n, fn, uFacet * max(uFacetAll, smoothstep(0.0, 0.05, vLift))));
  }
  float edge = 0.0;
  if (uMelt > 0.01) {
    float e = n3(vDir * 3.1 + vec3(0.0, uTime * 0.15, 0.0)) * 0.7 + n3(vDir * 7.3) * 0.3 - uMelt * 0.72;
    if (e < 0.0) discard;
    edge = smoothstep(0.16, 0.0, e) * uMelt;
  }
  float ndv = max(dot(n, v), 0.0);
  vec3 r = reflect(-v, n);
  float fw = min(length(fwidth(r)) * 0.8, 0.2);
  float F = uF0 + (1.0 - uF0) * pow(1.0 - ndv, 5.0);
  // Colour moves over the sheen: the room's two lights, slowly trading places.
  float dr = drift(vDir * 14.0 + vW * 0.3);
  vec3 tint = mix(vec3(1.0), mix(uPrimary, uAccent, dr) * 1.6 + 0.25, 0.55);
  vec3 col = env(r, fw) * tint * F * (1.0 - 0.55 * uGlass);
  col += mix(uAccent, uPrimary, dr) * 0.05 * uBox * (0.3 + 0.7 * pow(1.0 - ndv, 1.5)) * (1.0 - 0.9 * uVoid);
  // The rim of an oil film.
  vec3 film = 0.5 + 0.5 * cos(6.2832 * (ndv * 1.4 + vHash * 0.08 + vec3(0.0, 0.33, 0.67)));
  col += film * mix(uPrimary, vec3(0.8), 0.35) * pow(1.0 - ndv, 2.0) * 0.22 * uIrid * (uBox + 0.1) * (1.0 - 0.9 * uVoid);
  // The valleys between the needles keep less of the room.
  col *= 1.0 - clamp(vHt * 1.6, 0.0, 0.7) * smoothstep(0.15, 0.9, vX);
  col += uBg * 0.25;
  // Tips that catch the hat, a frost, a ghost of itself.
  col += uAccent * smoothstep(0.45, 0.0, vX) * uTip * smoothstep(0.3, 0.7, vHash) * clamp(vHt * 3.0, 0.0, 1.0);
  col += vec3(0.75, 0.88, 1.0) * uFrost * (0.03 + 0.25 * pow(1.0 - ndv, 2.0));
  col += mix(uPrimary, vec3(0.6), 0.5) * uGhost * 0.25 * pow(1.0 - ndv, 1.5);
  col += uPrimary * 0.012 * pow(1.0 - ndv, 2.5) * (1.0 - uVoid) + vec3(0.02, 0.022, 0.026) * pow(1.0 - ndv, 4.0) * uVoid;
  col += uAccent * edge * edge * 1.4;
  // The furnace under the heavy one: its seams glow.
  col += uAccent * uEmber * smoothstep(0.3, 1.0, vX) * (1.0 - 0.6 * clamp(vLift * 6.0, 0.0, 1.0));
  gl_FragColor = vec4(col, 1.0);
}`;

// ---- the room: floor 0, pillars 1, wall 2, ceiling 3 ----
const ROOM_V = npl => common(npl) + `
#if KIND == 1
attribute vec4 iP; attribute vec4 iR;
uniform float uPeel;
varying vec4 vRnd;
#endif
varying vec3 vW, vN, vL; varying vec2 vUv;
void main(){
  vUv = uv; vL = position;
#if KIND == 1
  vec3 p = vec3(position.x * iP.z * 0.5, (position.y + 0.5) * CEIL, position.z * iP.z * 0.5);
  float ca = cos(iP.x), sa = sin(iP.x), rad = iP.y + uPeel * (10.0 + 22.0 * iR.w);
  // local z runs out from the core, local x round it
  vW = vec3(ca * (rad + p.z) + sa * p.x, p.y, sa * (rad + p.z) - ca * p.x);
  vN = vec3(ca * normal.z + sa * normal.x, normal.y, sa * normal.z - ca * normal.x);
  vRnd = iR;
#else
  vW = (modelMatrix * vec4(position, 1.0)).xyz; vN = normalize(mat3(modelMatrix) * normal);
#endif
  gl_Position = projectionMatrix * viewMatrix * vec4(vW, 1.0);
}`;
const ROOM_F = npl => common(npl) + HITS + `
uniform vec3 uBoxCol;
uniform float uRoom, uDrop, uDropR, uKick, uKickR, uGrid, uInlay, uCrack, uEcho, uEchoR, uEchoGap, uPan, uSiren, uSirenA, uDrone, uTremor, uStrike, uSeam, uHorn, uApproach, uChord, uFloor;
#if KIND == 1
varying vec4 vRnd;
#endif
varying vec3 vW, vN, vL; varying vec2 vUv;
float front(float r){ float d = r - uDropR; return exp(-d * d / 40.0) + 0.3 * smoothstep(uDropR, uDropR - 50.0, r); }
void main(){
  vec3 v = normalize(cameraPosition - vW), col;
  float r = length(vW.xz);
#if KIND == 0
  vec2 p = vW.xz;
  p += p / max(r, 1e-3) * sin(r * 0.9 - uTime * 5.0) * 0.3 * uTremor * smoothstep(70.0, 6.0, r);
  float rr = length(p);
  float alb = 0.024 + 0.006 * vnoise(p * 1.9) + 0.004 * vnoise(p * 8.3);
  col = vec3(alb) * (uBg * 6.0 + 0.02);
  // The oculus' pool, and the core's own shadow in it.
  float pool = exp(-rr * rr / 220.0) * uBox;
  float sh = 1.0 - 0.8 * exp(-rr * rr / (uRc * uRc * 1.7)) * clamp(1.4 - (uC.y - uRc) / (3.5 * uRc), 0.25, 1.0);
  col += alb * uPrimary * pool * 1.5 * sh;
  col += alb * uPrimary * uDrop * front(rr) * 5.0;
  col += alb * uPrimary * uRoom * 0.8;
  // A ring of glow let into the floor under the core.
  float dI = rr - uInlay;
  col += mix(uAccent, uPrimary, drift(vW)) * exp(-dI * dI / 1.4) * uGrid * (0.035 + 0.30 * uKick + 0.9 * uCrack);
  // Rings: the kick, a throw and its echoes, the struck spring.
  float dk = rr - uKickR, wk = 1.0 + 0.06 * uKickR;
  col += mix(uAccent, uPrimary, 0.35) * exp(-dk * dk / (wk * wk)) * uKick * 0.42 * exp(-rr / 34.0) * uGrid;
  if (uEcho > 0.001) {
    float side = 1.0 - abs(uPan) + abs(uPan) * (1.0 + sign(uPan) * p.x / max(rr, 1e-3));
    for (int k = 0; k < 3; k++) {
      float rk = uEchoR - float(k) * uEchoGap;
      if (rk > 0.0) { float de = rr - rk - uRc; col += uPrimary * exp(-de * de / 1.6) * uEcho * pow(0.6, float(k)) * 0.5 * exp(-rr / 50.0) * side; }
    }
  }
  col += uPrimary * uStrike * 0.3 * (0.5 + 0.5 * sin(rr * 3.2 - uTime * 14.0)) * exp(-rr / 9.0) * smoothstep(uRc * 0.6, uRc * 1.5, rr);
  // The siren's turning lobe, the drone's pool.
  vec2 pd = p / max(rr, 1e-3);
  col += uAccent * uSiren * 0.45 * pow(max(dot(pd, vec2(cos(uSirenA), sin(uSirenA))), 0.0), 26.0) * exp(-rr / 46.0) * smoothstep(uRc, uRc * 2.0, rr);
  col += uPrimary * uDrone * 0.28 * exp(-rr * rr / (uRc * uRc * 10.0));
  col += laserHit(vW) * 0.85;
  // A wet floor: the core and the far wall's slot, upside down.
  vec3 rf = vec3(-v.x, v.y, -v.z);
  float rough = 0.55 + 0.45 * vnoise(p * 1.3);
  float fl = (0.03 + 0.6 * pow(1.0 - v.y, 5.0)) * rough;
  vec3 oc = vW - uC; float b = dot(oc, rf), h = b * b - (dot(oc, oc) - uRc * uRc * 1.1);
  if (h > 0.0 && b < 0.0) {
    vec3 ns = normalize(oc + rf * (-b - sqrt(h)));
    float rim = pow(1.0 - max(dot(ns, -rf), 0.0), 2.0);
    col *= 1.0 - 0.5 * smoothstep(0.0, uRc * 0.5, sqrt(h)) * fl * 4.0;
    col += (uPrimary * uBox * (0.02 + 0.5 * rim) + uPrimary * uUnder * 0.6) * fl * smoothstep(0.0, uRc * 0.35, sqrt(h));
  }
  vec2 d2 = rf.xz / max(length(rf.xz), 1e-3); float bb = dot(vW.xz, d2);
  float tw = -bb + sqrt(max(bb * bb - (r * r - WALL * WALL), 0.0));
  float yh = rf.y / max(length(rf.xz), 1e-3) * tw;
  col += uAccent * uHorizon * exp(-pow((yh - 9.0) / (2.5 + 6.0 * (1.0 - rough)), 2.0)) * fl * 1.1 * exp(-length(vW - cameraPosition) * uFog * 0.6);
  gl_FragColor = vec4(fogged(col, vW), 1.0) * uFloor;
#elif KIND == 1
  vec3 n = normalize(vN);
  float alb = 0.034 * (0.65 + 0.35 * vRnd.x) * (0.85 + 0.15 * vnoise(vec2(vUv.x * 9.0 + vRnd.y * 9.0, vW.y * 0.3)));
  vec3 toC = normalize(vec3(0.0, 34.0, 0.0) - vW);
  float lam = max(dot(n, toC), 0.0);
  col = vec3(alb) * (uBg * 6.0 + 0.015 + uPrimary * lam * (uRoom * 1.6 + uBox * 0.22 + uDrop * front(r) * 16.0));
  // The side that looks at the core glows, soft, and fades into the air above and below.
  float far = 1.0 - uApproach * smoothstep(0.15, 0.55, vRnd.w + 0.35 * uApproach);
  float inner = pow(max(dot(n.xz, -vW.xz / max(r, 1e-3)), 0.0), 2.5) * smoothstep(0.0, 9.0, vW.y) * smoothstep(CEIL * 0.95, CEIL * 0.4, vW.y);
  float ang = atan(vW.z, vW.x);
  float glow = (uSeam * far + uHorn * (0.7 + 0.3 * sin(uTime * 1.7 + vRnd.y * 40.0)) + uSiren * pow(0.5 + 0.5 * cos(ang - uSirenA), 10.0) * 1.4 + 0.5 * uChord * step(0.5, vRnd.z) + uDrop * front(r) * 1.5);
  col += mix(uAccent, uPrimary, drift(vW + vRnd.z * 40.0)) * inner * glow * 0.55;
  col += laserHit(vW) * 0.8 * (0.35 + 0.65 * lam);
  gl_FragColor = vec4(fogged(col, vW), 1.0);
#elif KIND == 2
  float alb = 0.03 * (0.8 + 0.2 * vnoise(vec2(vUv.x * 160.0, vW.y * 0.3)));
  col = vec3(alb) * (uBg * 6.0 + 0.012 + uPrimary * (uRoom * 1.2 + uDrop * front(r - 30.0) * 6.0));
  float dy = vW.y - 9.0;
  col += mix(uAccent, uPrimary, 0.6 * drift(vW * 0.5)) * uHorizon * (exp(-dy * dy / 3.0) * 0.9 + exp(-abs(dy) * 0.22) * 0.05);
  col += laserHit(vW) * 0.8;
  gl_FragColor = vec4(fogged(col, vW), 1.0);
#else
  float alb = 0.03;
  float dr = r - 12.0;
  col = vec3(alb) * (uBg * 6.0 + uPrimary * (uBox * 0.9 * exp(-abs(dr) / 7.0) + uRoom * 0.8 + uDrop * front(r) * 6.0));
  col += uBoxCol * exp(-dr * dr / 3.5) * uBox * 1.1;
  col += laserHit(vW) * 0.6;
  gl_FragColor = vec4(fogged(col, vW), 1.0);
#endif
}`;

// ---- the air: every laser sheet, integrated along the eye's ray ----
const VOL_V = `varying vec3 vRay;
void main(){
  vRay = transpose(mat3(viewMatrix)) * vec3(position.x / projectionMatrix[0][0], position.y / projectionMatrix[1][1], -1.0);
  gl_Position = vec4(position.xy, 0.0, 1.0);
}`;
const VOL_F = npl => common(npl) + `
uniform float uGain, uEps, uHalo, uVoice, uRing, uThick;
varying vec3 vRay;
void main(){
  vec3 ro = cameraPosition, rd = normalize(vRay);
  float tMax = 400.0;
  if (rd.y < -1e-4) tMax = min(tMax, -ro.y / rd.y);
  if (rd.y > 1e-4) tMax = min(tMax, (CEIL - ro.y) / rd.y);
  vec3 oc = ro - uC; float b = dot(oc, rd), c = dot(oc, oc) - uRc * uRc, h = b * b - c;
  if (h > 0.0 && b < 0.0) tMax = min(tMax, max(-b - sqrt(h), 0.0));
  vec3 col = vec3(0.0);
  for (int i = 0; i < NPL; i++) {
    vec3 n = uPl[i].xyz;
    float dn = dot(rd, n), s0 = dot(oc, n) - uPl[i].w;
    float t = clamp(-s0 / (abs(dn) < 1e-5 ? 1e-5 : dn), 0.0, tMax);
    float s = s0 + dn * t;
    vec3 p = ro + rd * t;
    float w = exp(-s * s / (2.0 * uSig * uSig));
    // (less of it when the eye is nearly in the sheet: a band, never the whole picture)
    float dens = uGain / sqrt(dn * dn + uEps * uEps) * (0.3 + 0.7 * smoothstep(0.0, 3.0, abs(s0))) + uThick * 0.01;
#ifdef DUSTY
    vec3 qd = normalize(p - uC);
    float dust = 0.5 + 0.55 * vnoise(p.xz * 0.45 + p.y * vec2(0.37, 0.61) + uTime * vec2(0.06, 0.04) + float(i) * 7.1)
      + 0.55 * vnoise(vec2(dot(qd, vec3(0.61, 0.23, 0.76)) * 26.0 + float(i) * 3.3, dot(qd, vec3(-0.7, 0.55, 0.45)) * 26.0));
#else
    float dust = 1.0;
#endif
    // Each sheet is drawn tight at one distance from the core: a ring of light in the air.
    float rr = length(p - uC), wr = uRc * (0.13 + 0.05 * sin(uTime * 0.7 + float(i) * 2.4));
    float dr = (rr - uPi[i].z * uRc) / wr;
    float inside = smoothstep(uPi[i].z * uRc + wr, uPi[i].z * uRc - wr * 6.0, rr);
    col += lcolAt(i, p) * w * (dens * lfall(p) * dust * (1.0 + 0.6 * inside) + (exp(-dr * dr) * 0.15 + exp(-dr * dr * 0.12) * 0.022) * uRing);
  }
  // The air round the core, and a voice as rings in it.
  float rho = sqrt(max(dot(oc, oc) - b * b, 0.0));
  float out_ = smoothstep(uRc * 0.9, uRc * 1.5, rho) * step(b, 0.0);
  col += mix(uPrimary, uAccent, drift(ro + rd * max(-b, 0.0))) * uHalo * (0.05 * exp(-rho / (uRc * 1.6)) + 0.008 * exp(-rho / (uRc * 6.0))) * out_;
  col += mix(uPrimary, vec3(1.0, 0.85, 0.65), 0.5) * uVoice * 0.10 * exp(-rho / (uRc * 3.5)) * pow(0.5 + 0.5 * sin(rho * 2.6 - uTime * 5.0), 6.0) * out_;
  gl_FragColor = vec4(col * (1.0 - 0.85 * uVoid), 1.0);
}`;

// ---- dust that lights up inside a sheet ----
const DUST_V = npl => common(npl) + `
attribute float aRnd; uniform float uPx, uDust; varying vec3 vCol;
void main(){
  vec3 w = position + vec3(sin(uTime * 0.21 + aRnd * 40.0), sin(uTime * 0.17 + aRnd * 71.0), cos(uTime * 0.19 + aRnd * 23.0)) * 0.7;
  vec3 q = w - uC, c = uPrimary * 0.02 * uDust;
  for (int i = 0; i < NPL; i++) { float s = dot(q, uPl[i].xyz) - uPl[i].w; c += lcolAt(i, w) * exp(-s * s / 0.5) * 1.3; }
  vec4 mv = viewMatrix * vec4(w, 1.0);
  float dist = -mv.z;
  vCol = c * lfall(w) * exp(-dist * uFog * 0.6) * smoothstep(1.0, 6.0, dist) * (0.35 + 0.65 * aRnd) * (1.0 - 0.8 * uVoid);
  gl_PointSize = clamp(uPx * (0.5 + aRnd) * 70.0 / max(dist, 1.0), 1.5, uPx * 4.5);
  gl_Position = projectionMatrix * mv;
}`;
const DUST_F = `precision highp float; varying vec3 vCol;
void main(){ vec2 c = gl_PointCoord - 0.5; float a = smoothstep(0.5, 0.08, length(c)); gl_FragColor = vec4(vCol * a, 1.0); }`;

// ---- a visitor: a ribbon of light in orbit (the melodica) ----
const RIB_V = npl => common(npl) + `
uniform float uLevel, uPhase, uWide, uRad, uTilt;
varying vec2 vUv; varying float vFade;
void main(){
  float a = uv.x * 6.2832, t = uTime * 0.9 + uPhase;
  float away = 1.0 + (1.0 - smoothstep(0.0, 0.4, uLevel)) * 3.0;
  float rad = uRc * uRad * away * (1.0 + 0.10 * sin(a * 3.0 + t * 1.3));
  float y = sin(a * 2.0 + t * 0.9) * uRc * 0.45 + sin(a * 5.0 - t * 1.7) * uRc * 0.08;
  float wd = uWide * (0.35 + 0.65 * abs(sin(a * 1.5 + t * 0.6)));
  vec3 p = vec3(cos(a + t * 0.35) * rad, y + (uv.y - 0.5) * wd, sin(a + t * 0.35) * rad);
  float ct = cos(uTilt), st = sin(uTilt);
  p.xy = mat2(ct, st, -st, ct) * p.xy;
  vec3 w = uC + p;
  vUv = uv; vFade = exp(-length(w - cameraPosition) * uFog * 0.5);
  gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.0);
}`;
const RIB_F = `precision highp float; uniform vec3 uColor; uniform float uLevel; varying vec2 vUv; varying float vFade;
void main(){ float a = smoothstep(0.5, 0.0, abs(vUv.y - 0.5)); gl_FragColor = vec4(uColor * a * a * uLevel * vFade * 1.7, 1.0); }`;

// ---- a visitor: droplets of the same metal, in orbit (the drum) ----
const DROP_V = npl => common(npl) + `
attribute vec4 iO; attribute vec2 iS;
uniform float uLevel, uBeat;
varying vec3 vW, vN;
void main(){
  float a = iO.x * 6.2832 + uTime * iO.y;
  float rad = uRc * (iO.z + 0.5 * uBeat * iS.y) + (1.0 - uLevel) * 30.0;
  vec3 c = uC + vec3(cos(a) * rad, sin(a * 2.0 + iO.x * 9.0) * uRc * iO.w, sin(a) * rad);
  float sz = iS.x * uRc * (0.7 + 0.5 * uBeat) * smoothstep(0.0, 0.3, uLevel);
  vec3 st = position; st.y *= 1.0 + 0.35 * uBeat;
  vW = c + st * sz; vN = normalize(position);
  gl_Position = projectionMatrix * viewMatrix * vec4(vW, 1.0);
}`;
const DROP_F = npl => common(npl) + ENV + `
uniform float uF0;
varying vec3 vW, vN;
void main(){
  vec3 n = normalize(vN), v = normalize(cameraPosition - vW);
  float ndv = max(dot(n, v), 0.0);
  vec3 r = reflect(-v, n);
  vec3 col = env(r, min(length(fwidth(r)), 0.4)) * (uF0 + (1.0 - uF0) * pow(1.0 - ndv, 5.0)) + uAccent * 0.10 * pow(1.0 - ndv, 2.0) + uBg * 0.25;
  gl_FragColor = vec4(col, 1.0);
}`;

const rnd = (seed, i, k) => { const x = Math.sin(i * 127.1 + k * 311.7 + (seed % 9973) * 0.731) * 43758.5453; return x - Math.floor(x); };
const c01 = x => x < 0 ? 0 : x > 1 ? 1 : x;
const smooth = x => { x = c01(x); return x * x * (3 - 2 * x); };

function create() {
  const group = new THREE.Group();
  const owned = [];   // every geometry and material, for dispose()
  const keep = x => { owned.push(x); return x; };
  const col = { bg: new THREE.Color(), pri: new THREE.Color(), acc: new THREE.Color(), bgT: new THREE.Color(), priT: new THREE.Color(), accT: new THREE.Color(), tmp: new THREE.Color() };
  let G = null, sig = null, cam = null, ctx = null, first = true, NPL = 8;
  let core, floor, pillars, wall, ceil, vol, dust, ribbon, ribbon2, drops;
  let pA = null, pOff = null, pOrd = null;
  let fovBase = 46, dist0 = 25, orbit = 0, cageSpin = 0, lift = 0, portrait = false;

  function init(c) {
    ctx = c; cam = c.camera;
    const seed = c.seed || 1, budget = c.tier.budget;
    NPL = budget < 0.5 ? 6 : budget < 1 ? 8 : 10;
    setAspect(c.aspect);
    const planes = [], pints = [];
    for (let i = 0; i < NPL; i++) { planes.push(new THREE.Vector4(0, 1, 0, 0)); pints.push(new THREE.Vector3(0, 1, 3)); }
    pA = new Float32Array(NPL * 4); pOff = new Float32Array(NPL); pOrd = new Float32Array(NPL);
    for (let i = 0; i < NPL; i++) {
      pA[i * 4] = 0.75 + 0.8 * rnd(seed, i, 1); pA[i * 4 + 1] = rnd(seed, i, 2); pA[i * 4 + 2] = 0.6 + 0.8 * rnd(seed, i, 3); pA[i * 4 + 3] = rnd(seed, i, 4);
      pOff[i] = (rnd(seed, i, 5) - 0.5) * 3.4;
      pOrd[i] = ((i * 7 + 3) % NPL) / Math.max(1, NPL - 1);   // the order they go out in
    }
    // One set of numbers for every shader in the world.
    G = {
      uPl: { value: planes }, uPi: { value: pints }, uC: { value: new THREE.Vector3(0, 7, 0) },
      uBg: { value: new THREE.Color() }, uPrimary: { value: new THREE.Color() }, uAccent: { value: new THREE.Color() },
      uTime: { value: 0 }, uFog: { value: 0.012 }, uVoid: { value: 0 }, uRc: { value: R0 }, uBox: { value: 1 }, uHorizon: { value: 0.5 }, uUnder: { value: 0 }, uSig: { value: 0.07 },
      uKickGlow: { value: 0 }, uF0: { value: 0.5 }, uBoxCol: { value: new THREE.Color() }, uReach: { value: 34 },
    };
    const U = extra => Object.assign({}, G, extra);
    const S = npl => common(npl);   // (kept for symmetry with the shader builders)
    void S;

    // ---- the core ----
    const nq = budget < 0.5 ? 110 : budget < 1 ? 160 : 240, K = budget < 0.5 ? 5 : budget < 1 ? 6 : 8, SG = budget < 0.5 ? 8 : budget < 1 ? 10 : 12;
    const cv = new Float32Array((1 + K * SG) * 3), ci = [];
    for (let k = 1; k <= K; k++) for (let s = 0; s < SG; s++) {
      const x = Math.pow(k / K, 1.25), a = s / SG * Math.PI * 2, o = (1 + (k - 1) * SG + s) * 3;
      cv[o] = x * Math.cos(a); cv[o + 1] = x * Math.sin(a);
    }
    for (let s = 0; s < SG; s++) ci.push(0, 1 + s, 1 + (s + 1) % SG);
    for (let k = 1; k < K; k++) for (let s = 0; s < SG; s++) {
      const a = 1 + (k - 1) * SG + s, b = 1 + (k - 1) * SG + (s + 1) % SG, d = a + SG, e = b + SG;
      if ((k + s) & 1) ci.push(a, d, b, b, d, e); else ci.push(a, d, e, a, e, b);
    }
    const cg = keep(new THREE.InstancedBufferGeometry());
    cg.setAttribute('position', new THREE.BufferAttribute(cv, 3)); cg.setIndex(ci);
    const iQ = new Float32Array(nq * 3), iH = new Float32Array(nq * 2);
    for (let i = 0; i < nq; i++) {
      const y = 1 - (2 * i + 1) / nq, r = Math.sqrt(Math.max(0, 1 - y * y)), ph = i * 2.39996323;
      iQ[i * 3] = Math.cos(ph) * r; iQ[i * 3 + 1] = y; iQ[i * 3 + 2] = Math.sin(ph) * r;
      iH[i * 2] = rnd(seed, i, 21); iH[i * 2 + 1] = i / nq;
    }
    cg.setAttribute('iQ', new THREE.InstancedBufferAttribute(iQ, 3)); cg.setAttribute('iH', new THREE.InstancedBufferAttribute(iH, 2));
    cg.instanceCount = nq;
    core = new THREE.Mesh(cg, keep(new THREE.ShaderMaterial({
      vertexShader: CORE_V(NPL), fragmentShader: CORE_F(NPL), side: THREE.DoubleSide,
      uniforms: U({
        uCap: { value: 2.9 / Math.sqrt(nq) }, uSpike: { value: 0.2 }, uUni: { value: 0 }, uHmax: { value: 0.85 }, uRidge: { value: 0.6 }, uMelt: { value: 0 }, uOcta: { value: 0 },
        uRipple: { value: 0 }, uSpring: { value: 0 }, uTremble: { value: 0 }, uSharp: { value: 2.8 }, uPole: { value: new THREE.Vector3(0, 1, 0) }, uLean: { value: new THREE.Vector3() }, uInvS2: { value: new THREE.Vector3(1, 1, 1) },
        uPoly: { value: 0 }, uPolyN: { value: SG / 2 }, uFacetAll: { value: 0 }, uEmber: { value: 0 }, uFacet: { value: 0 }, uIrid: { value: 1 }, uTip: { value: 0 }, uFrost: { value: 0 }, uGhost: { value: 0 }, uGlass: { value: 0 },
      }),
    })));
    core.frustumCulled = false; group.add(core);

    // ---- the room ----
    const RU = U({
      uRoom: { value: 0.05 }, uDrop: { value: 0 }, uDropR: { value: 9999 }, uKick: { value: 0 }, uKickR: { value: 0 }, uGrid: { value: 1 }, uInlay: { value: R0 * 2.3 }, uCrack: { value: 0 },
      uEcho: { value: 0 }, uEchoR: { value: 0 }, uEchoGap: { value: 8 }, uPan: { value: 0 }, uSiren: { value: 0 }, uSirenA: { value: 0 }, uDrone: { value: 0 }, uTremor: { value: 0 }, uStrike: { value: 0 },
      uSeam: { value: 0.2 }, uHorn: { value: 0 }, uApproach: { value: 0 }, uChord: { value: 0 }, uFloor: { value: 1 }, uPeel: { value: 0 },
    });
    const room = kind => keep(new THREE.ShaderMaterial({ vertexShader: ROOM_V(NPL), fragmentShader: ROOM_F(NPL), uniforms: RU, defines: { KIND: kind }, side: kind === 2 ? THREE.BackSide : THREE.FrontSide }));
    floor = new THREE.Mesh(keep(new THREE.CircleGeometry(WALL + 2, 48)), room(0));
    floor.rotation.x = -Math.PI / 2; group.add(floor);
    ceil = new THREE.Mesh(keep(new THREE.CircleGeometry(WALL + 2, 48)), room(3));
    ceil.rotation.x = Math.PI / 2; ceil.position.y = CEIL; group.add(ceil);
    wall = new THREE.Mesh(keep(new THREE.CylinderGeometry(WALL, WALL, CEIL, 72, 1, true)), room(2));
    wall.position.y = CEIL / 2; group.add(wall);
    const n1 = Math.max(6, Math.round(10 * Math.sqrt(budget))), n2 = Math.max(8, Math.round(16 * Math.sqrt(budget))), np = n1 + n2;
    const box = keep(new THREE.CylinderGeometry(1, 1, 1, 24, 1, true));
    const pg = keep(new THREE.InstancedBufferGeometry());
    pg.index = box.index; pg.setAttribute('position', box.attributes.position); pg.setAttribute('normal', box.attributes.normal); pg.setAttribute('uv', box.attributes.uv);
    const iP = new Float32Array(np * 4), iR = new Float32Array(np * 4);
    for (let i = 0; i < np; i++) {
      const inner = i < n1, k = inner ? i : i - n1, n = inner ? n1 : n2;
      iP[i * 4] = (k + (inner ? 0.5 : 0.15) + (rnd(seed, i, 31) - 0.5) * 0.25) / n * Math.PI * 2; iP[i * 4 + 1] = inner ? 56 : 86 + rnd(seed, i, 32) * 8;
      iP[i * 4 + 2] = (inner ? 5 : 8) + rnd(seed, i, 33) * 3; iP[i * 4 + 3] = (inner ? 3.2 : 5) + rnd(seed, i, 34) * 2.5;
      iR[i * 4] = rnd(seed, i, 35); iR[i * 4 + 1] = rnd(seed, i, 36); iR[i * 4 + 2] = rnd(seed, i, 37); iR[i * 4 + 3] = inner ? 0.5 * rnd(seed, i, 38) : 0.5 + 0.5 * rnd(seed, i, 38);
    }
    pg.setAttribute('iP', new THREE.InstancedBufferAttribute(iP, 4)); pg.setAttribute('iR', new THREE.InstancedBufferAttribute(iR, 4));
    pg.instanceCount = np;
    pillars = new THREE.Mesh(pg, room(1)); pillars.frustumCulled = false; group.add(pillars);

    // ---- the air ----
    const add = { blending: THREE.AdditiveBlending, depthWrite: false, transparent: true };
    const tri = keep(new THREE.BufferGeometry());
    tri.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), 3));
    vol = new THREE.Mesh(tri, keep(new THREE.ShaderMaterial({
      vertexShader: VOL_V, fragmentShader: VOL_F(NPL), defines: budget < 0.5 ? {} : { DUSTY: 1 }, depthTest: false, ...add,
      uniforms: U({ uGain: { value: 0.008 }, uEps: { value: 0.03 }, uHalo: { value: 1 }, uVoice: { value: 0 }, uRing: { value: 1 }, uThick: { value: 0 } }),
    })));
    vol.frustumCulled = false; vol.renderOrder = 10; group.add(vol);

    const nd = Math.max(300, Math.round(1500 * budget));
    const dg = keep(new THREE.BufferGeometry());
    const dp = new Float32Array(nd * 3), dr = new Float32Array(nd);
    for (let i = 0; i < nd; i++) {
      const a = rnd(seed, i, 61) * Math.PI * 2, r = 3 + Math.sqrt(rnd(seed, i, 62)) * 34;
      dp[i * 3] = Math.cos(a) * r; dp[i * 3 + 1] = 0.4 + rnd(seed, i, 63) * 26; dp[i * 3 + 2] = Math.sin(a) * r; dr[i] = rnd(seed, i, 64);
    }
    dg.setAttribute('position', new THREE.BufferAttribute(dp, 3)); dg.setAttribute('aRnd', new THREE.BufferAttribute(dr, 1));
    dust = new THREE.Points(dg, keep(new THREE.ShaderMaterial({ vertexShader: DUST_V(NPL), fragmentShader: DUST_F, uniforms: U({ uPx: { value: 1 }, uDust: { value: 1 } }), ...add })));
    dust.frustumCulled = false; dust.renderOrder = 9; group.add(dust);

    // ---- the visitors ----
    const ribG = keep(new THREE.PlaneGeometry(1, 1, 180, 1));
    const rib = (rad, wide, phase, tilt) => {
      const m = new THREE.Mesh(ribG, keep(new THREE.ShaderMaterial({ vertexShader: RIB_V(NPL), fragmentShader: RIB_F, uniforms: U({ uLevel: { value: 0 }, uPhase: { value: phase }, uWide: { value: wide }, uRad: { value: rad }, uTilt: { value: tilt }, uColor: { value: new THREE.Color() } }), ...add, side: THREE.DoubleSide })));
      m.frustumCulled = false; m.renderOrder = 8; m.visible = false; group.add(m); return m;
    };
    ribbon = rib(2.1, 1.1, 0, 0.18);       // melodica
    ribbon2 = rib(3.0, 2.4, 2.6, -0.5);    // sigh: wider, further, slower to the eye
    const ico = keep(new THREE.IcosahedronGeometry(1, 3));
    const og = keep(new THREE.InstancedBufferGeometry());
    og.setAttribute('position', ico.attributes.position);
    const no = 9, iO = new Float32Array(no * 4), iS = new Float32Array(no * 2);
    for (let i = 0; i < no; i++) {
      iO[i * 4] = i / no + rnd(seed, i, 71) * 0.08; iO[i * 4 + 1] = (0.5 + 0.5 * rnd(seed, i, 72)) * (i & 1 ? 1 : -0.7); iO[i * 4 + 2] = 1.75 + rnd(seed, i, 73) * 0.9; iO[i * 4 + 3] = 0.2 + 0.7 * rnd(seed, i, 74);
      iS[i * 2] = 0.07 + 0.09 * rnd(seed, i, 75); iS[i * 2 + 1] = rnd(seed, i, 76);
    }
    og.setAttribute('iO', new THREE.InstancedBufferAttribute(iO, 4)); og.setAttribute('iS', new THREE.InstancedBufferAttribute(iS, 2));
    og.instanceCount = no;
    drops = new THREE.Mesh(og, keep(new THREE.ShaderMaterial({ vertexShader: DROP_V(NPL), fragmentShader: DROP_F(NPL), uniforms: U({ uLevel: { value: 0 }, uBeat: { value: 0 } }) })));
    drops.frustumCulled = false; drops.visible = false; group.add(drops);

    orbit = rnd(seed, 1, 90) * 6.283;
    applySignature(c.signature);
  }

  function setAspect(a) { portrait = a < 1; fovBase = portrait ? 66 : 46; dist0 = portrait ? 26 : 20; }

  function applySignature(s) {
    sig = s || { bg: '#030304', primary: '#cfd8de', accent: '#e03a32', fog: 0.5, pace: 1, scale: 1, twist: '' };
    col.bgT.set(sig.bg); col.priT.set(sig.primary); col.accT.set(sig.accent);
    if (sig.mixWith) { col.bgT.lerp(col.tmp.set(sig.mixWith.bg), sig.mix); col.priT.lerp(col.tmp.set(sig.mixWith.primary), sig.mix); col.accT.lerp(col.tmp.set(sig.mixWith.accent), sig.mix); }
    if (first) { col.bg.copy(col.bgT); col.pri.copy(col.priT); col.acc.copy(col.accT); first = false; }
  }

  function resize(w, h) { setAspect(w / h); if (dust) dust.material.uniforms.uPx.value = Math.max(1, h / 700); }

  function update(fs, dt) {
    const F = fs.future, X = fs.fx, N = fs.notes, L = fs.live, D = fs.dna, V = F.visitors, tw = sig.twist, red = ctx.reduced;
    const heave = tw === 'heave', merc = tw === 'mercury', arch = tw === 'arches', snap = tw === 'snap', plain = !heave && !merc && !arch && !snap;
    const k = 1 - Math.exp(-dt / 0.9);
    col.bg.lerp(col.bgT, k); col.pri.lerp(col.priT, k); col.acc.lerp(col.accT, k);
    const hue = (F.harmonicHue * 0.5 + (F.chordIndex % 3 - 1) * 3) / 360;
    G.uBg.value.copy(col.bg);
    G.uPrimary.value.copy(col.pri).offsetHSL(hue, 0, 0.02 * F.major);
    G.uAccent.value.copy(col.acc).offsetHSL(hue * 0.6, 0, 0);
    // What the softboxes are: mercury is lit white, the rest by the room's own light.
    if (merc) G.uBoxCol.value.copy(G.uAccent.value); else G.uBoxCol.value.copy(G.uPrimary.value).lerp(col.tmp.setRGB(1, 1, 1), snap || heave ? 0.45 : 0.2);

    const t = fs.t, sps = fs.stepSec, still = fs.standby, scale = sig.scale || 1;
    const ten = F.buildTension, tenS = smooth(ten), imp = F.dropImpact, fake = F.fakeHold, breath = F.preDropBreath * (1 - 0.6 * fake);
    const tenE = smooth(Math.sqrt(ten) * 1.15), inb = F.inBreakdown * (1 - tenS), app = F.breakdownApproach * (1 - F.inBreakdown);
    const quiet = F.airlockVoid, wash = Math.max(0, (F.washDissolve - 0.4) / 0.6) * (1 - quiet * 0.5);
    const low = smooth(Math.max(F.flip, F.half * F.peak));           // the heavy drop toward the floor
    const kick = N.kickImpact * (1 - 0.4 * F.half), live = (1 - still) * (1 - quiet);
    const dropSec = F.dropAge < 400 ? F.dropAge * sps : 99;
    const M = core.material.uniforms, RU = floor.material.uniforms, VU = vol.material.uniforms;
    G.uTime.value = t; G.uVoid.value = quiet;

    // ---- the core ----
    const Rc = R0 * scale * (heave ? 1.38 : 1) * (1 - 0.26 * tenS + 0.16 * imp * (1 - fake)) * (1 - 0.035 * N.kickAnticipate + 0.05 * kick) * (1 - 0.3 * quiet) * (1 + 0.03 * Math.sin(t * 0.5) * still);
    lift += ((3.4 * tenS + 1.4 * imp * (1 - fake)) - lift) * (1 - Math.exp(-dt / 0.12));
    const hover = (heave ? 4.9 : 7.0) * scale + 0.28 * Math.sin(t * 0.7);
    const cy = Math.max(Rc * 1.12, (hover + lift - 1.2 * inb - 2.6 * X.tapeBrake - 0.18 * kick + 0.4 * X.sweep) * (1 - low) + low * Rc * 1.3);
    G.uC.value.set(0, cy, 0); G.uRc.value = Rc;
    const sq = 0.08 * kick + 0.2 * low - 0.28 * X.tapeBrake - 0.35 * wash + 0.06 * X.springRing * (red ? 0 : 1);
    const sx = Rc * (1 + sq * 0.5), sy = Rc * (1 - sq);
    core.position.set(0, cy, 0); core.scale.set(sx, sy, sx);
    M.uInvS2.value.set(Rc * Rc / (sx * sx), Rc * Rc / (sy * sy), Rc * Rc / (sx * sx));
    // It turns; the electro one turns a quarter at a time, on the beat.
    if (snap) { const b = Math.floor(fs.stepF / 4); core.rotation.set(0, (b + smooth(fs.beatPhase * 4)) * Math.PI / 4, 0); }
    else core.rotation.set(0.12 * Math.sin(t * 0.11), t * (arch ? 0.05 : 0.09), 0);
    let sp = 0.22 + 0.36 * N.bassHold * (0.5 + 0.5 * fs.dyn) + 0.3 * D.acid + 0.13 * kick + 0.1 * L.subRms + 0.22 * F.peak + (merc ? 0.1 : 0) + 0.25 * X.runaway;
    sp *= 1 - 0.92 * F.inBreakdown * (1 - tenE);
    sp += (0.34 - sp) * tenE;
    sp += 0.7 * imp;
    sp *= (1 - 0.8 * still) * (1 - 0.95 * wash) * (1 - 0.8 * quiet);
    if (arch) sp = 0.32 + 0.75 * sp;
    if (snap) sp = (0.6 * kick + 0.7 * imp + 0.2 * F.peak + 0.25 * tenE) * (1 - 0.8 * still) * (1 - wash);
    M.uSpike.value = sp + 0.02;
    M.uUni.value = Math.max(tenS, Math.min(1, imp * 1.5), 0.6 * F.peak, snap ? 1 : 0);
    M.uHmax.value = heave ? 0.55 : merc ? 1.0 : arch ? 1.15 : 0.88;
    M.uSharp.value = (heave ? 1.2 : arch ? 2.0 : 1.6) + 0.6 * tenE;
    M.uTremble.value = ten * (1 - breath) * (red ? 0.3 : 1);
    const el = (N.bassPitch - 0.5) * 2.3, az = t * 0.3;
    M.uPole.value.set(Math.cos(el) * Math.cos(az), Math.sin(el), Math.cos(el) * Math.sin(az));
    // The needles lean toward the note the bass is about to slide to.
    M.uLean.value.set(0.1 * Math.sin(t * 0.4), 0.95 * N.bassSlideLean - 0.5 * X.tapeBrake - 0.3 * low, 0.1 * Math.cos(t * 0.33));
    M.uRidge.value = snap ? 0 : 0.5 + 0.5 * inb + 0.5 * still + (merc ? 0.6 : 0);
    M.uRipple.value = (merc ? 0.55 + 0.5 * N.bassHold : 0) + 1.2 * D.acid + 0.5 * X.runaway;
    M.uOcta.value = snap ? 0.42 + 0.1 * kick : 0;
    M.uPoly.value = 0;
    M.uEmber.value = heave ? (0.1 + 0.5 * kick + 0.5 * L.subRms + 0.25 * N.bassHold) * live * (1 - 0.8 * breath) : 0;
    M.uSpring.value = X.springRing;
    M.uMelt.value = wash;
    const frozen = Math.max(breath, X.cloudFreeze);
    M.uFacet.value = 0; M.uFacetAll.value = 0;
    M.uGlass.value = breath; M.uFrost.value = Math.max(X.cloudFreeze, 0.5 * breath);
    M.uGhost.value = X.ghostThrow;
    M.uIrid.value = merc ? 1.6 : heave ? 0.5 : 1;
    M.uTip.value = (0.9 * N.hatShimmer + 0.5 * F.chordTurn) * live;
    G.uF0.value = heave ? 0.24 : merc ? 0.88 : arch ? 0.32 : snap ? 0.38 : 0.55;
    const box = (0.5 + 0.4 * fs.dyn + 0.5 * N.chordBloom + 0.3 * X.swell + 0.7 * imp + 0.25 * F.peak + 0.3 * X.sweep + 0.4 * tenS) * (1 - 0.75 * breath) * (1 - 0.55 * inb) * (1 - 0.5 * wash) * (1 - 0.4 * still) * (1 - 0.97 * quiet) * (heave ? 1.5 : 1);
    G.uBox.value = box;
    G.uUnder.value = 0.5 * V.drone + 0.12 * kick * live;
    G.uKickGlow.value = kick * live;

    // ---- the room ----
    const horn = Math.max(V.horn, 0);
    G.uHorizon.value = ((plain ? 1 : 0.4) * (0.35 + 0.65 * fs.dyn) * (1 - 0.7 * app) * (1 - 0.85 * inb) * (1 - 0.8 * breath) + 0.6 * tenS + 1.2 * imp + 0.4 * F.peak + 0.5 * horn + 0.25 * N.snareCrack * live) * (1 - quiet) * (1 - 0.5 * wash) * (1 - 0.5 * still);
    RU.uRoom.value = (0.04 + 0.28 * F.peak + 0.12 * N.chordBloom + 0.15 * X.swell + 0.1 * X.runaway) * (1 - quiet) * (1 - 0.6 * inb) * (1 - 0.7 * breath);
    RU.uDrop.value = fake ? 0 : Math.min(1.5, imp * 1.6);
    RU.uDropR.value = F.dropAge < 400 ? dropSec * 75 : 9999;
    RU.uKick.value = kick * live;
    RU.uKickR.value = Rc * 1.1 - 1.1 * Math.log(Math.max(N.kickImpact, 0.02)) * sps * 42;
    RU.uGrid.value = (1 - 0.85 * inb) * (1 - 0.7 * X.sweep) * (1 - 0.8 * wash) * (1 - quiet) * (0.5 + 0.5 * fs.dyn);
    RU.uCrack.value = fake * imp * 4;
    RU.uEcho.value = X.echoThrow; RU.uEchoR.value = X.echoThrow > 0.001 ? X.echoAge * sps * 26 : 0; RU.uEchoGap.value = 3 * sps * 26; RU.uPan.value = X.echoPan;
    RU.uSiren.value = V.siren; RU.uSirenA.value = t * 2.6; RU.uDrone.value = V.drone;
    RU.uTremor.value = (heave ? 0.5 + 1.2 * L.subRms + 0.8 * N.bassHold + 0.8 * kick : 0.25 * L.subRms) * live;
    RU.uStrike.value = X.springStrike;
    RU.uSeam.value = (0.1 + 0.25 * fs.dyn + 0.35 * F.peak + 0.5 * imp + 0.2 * N.snareCrack * live) * (1 - 0.9 * inb) * (1 - 0.85 * breath) * (1 - quiet) * (1 - 0.6 * still);
    RU.uHorn.value = horn; RU.uApproach.value = app; RU.uChord.value = N.chordBloom * live;
    RU.uPeel.value = smooth(app) * 0.8 + inb + 0.6 * wash + 0.4 * X.recede;
    const fog = (0.006 + 0.014 * (sig.fog === undefined ? 0.5 : sig.fog)) / Math.sqrt(scale);
    G.uFog.value = fog * (1 + 0.5 * app + 0.5 * inb + 0.7 * X.recede + 0.5 * wash + 0.4 * breath - 0.3 * imp * (1 - fake) + 0.1 * Math.sin(t * 0.4) * still);

    // ---- the lasers ----
    // Four poses, mixed: adrift, a cage closing on the core, a rigid grid
    // with its sheets laid level, and upright for the heavy drop.
    cageSpin += dt * fs.speed * (0.2 + 1.5 * ten);
    const wD = low, wC = smooth(Math.max(imp * (1 - fake) * 1.4, 0.8 * F.peak)) * (1 - wD), wB = smooth(Math.sqrt(ten) * 1.25) * (1 - wC) * (1 - wD), wA = Math.max(0, 1 - wB - wC - wD);
    const openT = smooth(dropSec / 0.4), nh = (NPL + 1) >> 1, stepI = Math.floor(fs.stepF);
    const qa = snap ? Math.floor(fs.stepF / 16) * Math.PI / 4 : 0, chopOn = D.chop > 0 && fs.playing ? 1 : 0;
    const pl = G.uPl.value, pi = G.uPi.value;
    for (let i = 0; i < NPL; i++) {
      const s = pA[i * 4 + 2], r1 = pA[i * 4 + 1], dir = i & 1 ? 1 : -1;
      // adrift
      let ax, ay, az2, ad;
      if (snap) {
        const a = qa + (i & 1 ? Math.PI / 2 : 0), hz = i % 5 === 4;
        ax = hz ? 0 : Math.cos(a); ay = hz ? 1 : 0; az2 = hz ? 0 : Math.sin(a);
        ad = hz ? -cy + 2.5 : ((i >> 1) - (NPL / 2 - 1) / 2) * Rc * 1.5 + (i & 1 ? 0.6 : -0.6) * Rc;
      } else if (plain && i === 0) {
        // a sheet laid just over the floor: the horizon
        ax = 0; ay = 1; az2 = 0; ad = 1.6 - cy;
      } else {
        const th = arch ? 1.5708 + 0.95 * Math.sin(t * 0.17 * s + r1 * 6.283) : pA[i * 4] + 0.35 * Math.sin(t * 0.13 * s + r1 * 6.283);
        const ph = r1 * 6.283 + t * (arch ? 0.07 : 0.2) * dir * s;
        ax = Math.sin(th) * Math.cos(ph); ay = Math.cos(th); az2 = Math.sin(th) * Math.sin(ph);
        // the cathedral's arcs all pass through one point high over the core
        ad = arch ? ay * Rc * 5.5 : pOff[i] * Rc * (1 + 1.6 * inb + 0.8 * app);
      }
      // the cage
      const ca = 6.283 * i / NPL + cageSpin;
      const bx = Math.cos(ca), by = -0.14, bz = Math.sin(ca), bd = Rc * (2.3 - 1.05 * tenS);
      // the grid
      let cx = 0, cyy = 1, cz = 0, cd;
      if (!(i & 1)) cd = ((i >> 1) - (nh - 1) / 2) * Rc * (0.25 + 1.5 * openT) * (1 + 0.1 * kick);
      else { const j = i >> 1; cyy = 0; if (j & 1) cx = 1; else cz = 1; cd = ((j >> 1) & 1 ? 1 : -1) * Rc * (2.2 + 1.6 * (j >> 2)) * (0.3 + 0.7 * openT); }
      // upright
      const dx = i & 1 ? 1 : 0, dz = i & 1 ? 0 : 1, dd = ((i >> 1) - (NPL / 2 - 1) / 2) * Rc * 1.1;
      let nx = wA * ax + wB * bx + wC * cx + wD * dx, ny = wA * ay + wB * by + wC * cyy, nz = wA * az2 + wB * bz + wC * cz + wD * dz;
      let d = wA * ad + wB * bd + wC * cd + wD * dd;
      // A fakeout: one sheet cracks level through the core, and that is all.
      let crack = 0;
      if (fake && i === 1) { crack = Math.min(1, imp * 4.5); nx *= 1 - crack; nz *= 1 - crack; ny = ny * (1 - crack) + crack; d *= 1 - crack; }
      const len = Math.sqrt(nx * nx + ny * ny + nz * nz);
      if (len < 1e-3) { nx = ax; ny = ay; nz = az2; } else { nx /= len; ny /= len; nz /= len; }
      d += (red ? 0 : X.springRing * 0.7 * dir) + X.glitchCatch * (rnd(stepI, i, 7) - 0.5) * 3 - 1.5 * X.tapeBrake * ny * dir;
      pl[i].set(nx, ny, nz, d);
      // how bright
      const ord = pOrd[i];
      let I = (0.3 + 0.7 * fs.dyn) * (1 - c01((app * 1.1 - ord * 0.7) / 0.3) * 0.92);
      const back = c01((Math.sqrt(ten) * 1.5 - ord) / 0.25);                       // the build lights them again, one at a time
      I *= 1 - F.inBreakdown * (1 - back) * (i < 2 ? 0.7 : 1);
      I *= 1 + 0.9 * tenS + 1.0 * imp * (1 - fake) + 0.3 * F.peak;
      I *= i === 0 ? 1 - 0.7 * breath : 1 - breath;
      I += crack * 2.2;
      I *= 1 + (i & 1 ? 0.8 * N.snareCrack : 0.25 * kick) * live + (i % 3 === 2 ? 0.3 * N.hatShimmer : 0);
      I *= i & 1 ? 1 - 0.96 * X.spaceChop : 1 - 0.96 * (chopOn * D.chop - X.spaceChop);
      if (snap && fs.playing) I *= ((stepI * 5 + i * 3) % 8) < 5 ? 1 : 0.06;
      I *= 1 + 0.8 * X.runaway * (0.5 + 0.5 * Math.sin(t * 9 + i * 2.1));
      I *= (1 - 0.6 * X.ghostThrow) * (1 - 0.5 * X.tapeBrake) * (1 - 0.65 * wash);
      I *= 1 - still * (i < 2 ? 0.55 : 0.96);
      I *= 1 - quiet;
      if (i === 1) I += 0.3 * quiet;
      pi[i].set(Math.max(0, I), plain || heave ? (i % 4 === 3 ? 0.25 : 1) : (i % 3 === 2 ? 0.9 : 0.06),
        (wA * (1.8 + 1.7 * pA[i * 4 + 3]) * (arch ? 1.5 : 1) + wB * 2.25 + wC * (3.0 + 2.4 * imp) * (0.35 + 0.65 * openT) + wD * 3.4) * (1 + 0.5 * inb + 0.04 * kick));
    }
    G.uSig.value = 0.3 + 0.4 * wash;
    // The haze a sheet leaves is held to the same weight whatever the preset's colours.
    const pc = G.uPrimary.value, ac = G.uAccent.value;
    const lum = Math.max(0.2126 * pc.r + 0.7152 * pc.g + 0.0722 * pc.b, 0.2126 * ac.r + 0.7152 * ac.g + 0.0722 * ac.b);
    VU.uGain.value = 0.013 * Math.min(1.2, 0.75 / (0.35 + lum)) * (1 + 0.6 * wash) * (sig.bloom === undefined ? 1 : 0.6 + 0.4 * sig.bloom);
    VU.uThick.value = wash;
    VU.uHalo.value = (0.5 + 0.8 * tenS + 1.2 * imp + 0.6 * X.ghostThrow + 0.8 * V.sigh + 0.5 * X.swell) * box;
    VU.uVoice.value = Math.max(X.micPresence, X.newsPresence, V.voice);
    VU.uRing.value = 1.1 * (1 - 0.8 * wash);
    dust.material.uniforms.uDust.value = 1 + 2 * wash + 2 * X.cloudFreeze + 1.5 * quiet;

    // ---- the visitors ----
    ribbon.visible = V.melodica > 0.004;
    if (ribbon.visible) { const u = ribbon.material.uniforms; u.uLevel.value = V.melodica; u.uColor.value.copy(G.uAccent.value).lerp(G.uPrimary.value, 0.25); }
    ribbon2.visible = V.sigh > 0.004;
    if (ribbon2.visible) { const u = ribbon2.material.uniforms; u.uLevel.value = V.sigh * 0.35; u.uColor.value.copy(G.uPrimary.value); }
    drops.visible = V.perc > 0.004;
    if (drops.visible) { const u = drops.material.uniforms; u.uLevel.value = V.perc; u.uBeat.value = Math.exp(-fs.beatPhase * 4 * sps * 5) * (fs.playing ? 1 : 0); }

    // ---- the camera ----
    // The build is a dolly zoom on the core: the view narrows and the eye
    // backs off by as much as keeps the core the size it was, so the room
    // closes round it.
    orbit += dt * fs.speed * 0.055 * (sig.pace || 1) * (1 + 0.6 * F.peak + 1.2 * ten);
    if (orbit > 6283) orbit -= 6283;
    const fovBuild = fovBase - (fovBase - (portrait ? 40 : 27)) * tenS * (red ? 0.3 : 1);
    const base = dist0 * Math.sqrt(scale) * (heave ? 1.12 : 1);
    const dolly = base * (Math.tan(fovBase * Math.PI / 360) / Math.tan(fovBuild * Math.PI / 360) - 1);
    const fov = fovBuild + (red ? 2 : 15) * imp * (1 - fake) - 3 * low + 5 * X.tapeBrake + 4 * quiet;
    if (Math.abs(cam.fov - fov) > 0.001) { cam.fov = fov; cam.updateProjectionMatrix(); }
    const dist = Math.min(54, base * (1 + 0.28 * inb + 0.12 * wash) + dolly + 12 * X.recede + 7 * quiet + (red ? 1 : 5) * imp * (1 - fake));
    const sway = red ? 0 : 1;
    const ey = Math.max(1.2, 5.2 + 6.5 * inb + 9 * quiet - 2.6 * tenS - 2.8 * low + 2.0 * imp * (1 - fake) + 3 * wash
      + sway * (0.5 * Math.sin(t * 0.31) + (heave ? 0.05 * Math.sin(t * 41) * (L.subRms + 0.6 * kick) : 0) - 0.12 * kick + 0.08 * N.kickAnticipate));
    cam.position.set(Math.cos(orbit) * dist, ey, Math.sin(orbit) * dist);
    cam.lookAt(0, cy * (portrait ? 1.0 : 0.94) + (heave ? 1.2 : 0.4) - 1.5 * X.tapeBrake + 1.5 * inb, 0);
    if (!red) cam.rotateZ(0.4 * smooth(F.flip) + 0.012 * Math.sin(t * 0.17) + 0.03 * N.bassSlideLean);
  }

  function dispose() {
    for (const x of owned) x.dispose();
    owned.length = 0;
  }

  return { group, init, applySignature, update, resize, dispose };
}

export default { id: 'ferrofluid_monolith', name: 'Ferrofluid Monolith', genre: 'Techno', create };
