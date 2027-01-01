// World 08, Gravity Well: mass, and the space it bends. One black sphere
// in a dark room, a razor-thin accretion ring whose far side is lifted
// over the top of it by its own gravity (the photons' paths are stepped
// through the field, a few dozen steps a pixel), a cymatic sheet of
// lattice and iron sand drawn down into the well beneath it, a cage of
// geodesics and stars far behind that the hole lenses, and arcs that
// crack between the bodies in orbit.
//
// Who owns what when cues coincide (VISUALIZER_SPEC.md, 10.1): the
// airlock, then the return, then the build own the camera; the approach
// and the breakdown own the lattice; the breath owns the ring; throws,
// strikes, chords and visitors stay on the sheet and in the orbits.
//
// Everything is placed from the riddim's seed and an object's own index.
// Nothing is allocated in update().
import * as THREE from '../three.js';

const RIN = 1.3, RMAX = 90, Y0 = 1.9;
const COMMON = `
#define RIN ${RIN.toFixed(1)}
#define RMAX ${RMAX.toFixed(1)}
#define Y0 ${Y0.toFixed(1)}
#define TAU 6.2831853
uniform float uTime, uRs, uVoid, uFog, uOrbT;
uniform vec3 uBg, uPrimary, uAccent, uTint2;
// (A square, and not pow(x, 2.0): pow of a negative number is not defined.)
float sq(float x){ return x * x; }
// The colour drifts: the primary, its neighbour in hue, and the accent.
vec3 drift(float f){ f = clamp(f, 0.0, 1.0); return f < 0.5 ? mix(uPrimary, uTint2, f * 2.0) : mix(uTint2, mix(uTint2, uAccent, 0.6), f * 2.0 - 1.0); }
float hash11(float n){ return fract(sin(n * 127.1 + 1.7) * 43758.5453); }
float hash21(vec2 p){ p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float hash31(vec3 p){ p = fract(p * 0.3183099 + 0.1); p *= 17.0; return fract(p.x * p.y * p.z * (p.x + p.y + p.z)); }
// 1 where the hole does not stand between the eye and w.
float clearOf(vec3 w){
  vec3 d = w - cameraPosition; float L = length(d); d /= L;
  float t = -dot(cameraPosition, d);
  float b = length(cameraPosition + d * t);
  return (t > 0.0 && t < L) ? smoothstep(2.5 * uRs, 2.8 * uRs, b) : 1.0;
}
// A body in orbit: radius, phase, inclination, the node's own turn.
vec3 orbit(vec4 q, float t){
  float a = q.y + t * 9.0 * pow(max(q.x, 1.0), -1.5);
  vec3 p = q.x * vec3(cos(a), 0.0, sin(a));
  float ci = cos(q.z), si = sin(q.z);
  p = vec3(p.x, -p.z * si, p.z * ci);
  float cw = cos(q.w), sw = sin(q.w);
  return vec3(p.x * cw + p.z * sw, p.y, -p.x * sw + p.z * cw);
}`;

// The sheet: a plane of space, drawn down toward the mass. The sand
// rides on the same surface, so both use this.
const SHEET = `
uniform float uDepth, uPull, uShock, uShockR, uLean, uWob, uWobM, uWobPh, uSpring, uKick, uRimLift, uFacet, uWash;
vec3 sheetPos(float r, float th){
  float seg = TAU / 24.0, a = mod(th, seg) - seg * 0.5;
  r *= mix(1.0, cos(seg * 0.5) / cos(a), uFacet);
  float g = exp(-sq((r - uShockR) / 3.4));
  float rr = r * (1.0 - uPull * 0.38 * exp(-r / 30.0)) + uShock * 1.5 * g;
  float y = -Y0 - uDepth * 13.0 / (1.0 + rr * 0.3);
  y += uShock * 2.6 * g * sin((r - uShockR) * 0.85);
  y -= uKick * 0.9 * exp(-r * r / 70.0);
  y += uWob * 1.0 * sin(uWobM * th - uWobPh + r * 0.35) * exp(-sq((r - 9.0) / 10.0));
  y += uSpring * 0.32 * sin(r * 2.4) * exp(-r / 34.0);
  y += uRimLift * 5.0 * smoothstep(10.0, 52.0, r) * smoothstep(10.0, 52.0, r);
  y += uWash * 1.2 * sin(r * 0.21 + th * 3.0 + uTime * 0.3);
  vec3 w = vec3(rr * cos(th), y, rr * sin(th));
  w.x += uLean * 2.8 * exp(-r / 11.0);
  return w;
}`;

const SHEET_V = COMMON + SHEET + `
attribute vec2 aUV;
varying vec3 vW; varying vec2 vP; varying float vR, vClear;
void main(){
  float r = RIN * pow(RMAX / RIN, aUV.x), th = aUV.y * TAU;
  vec3 w = sheetPos(r, th);
  vW = w; vP = aUV; vR = r; vClear = clearOf(w);
  gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.0);
}`;
const SHEET_F = COMMON + `
uniform float uLat, uRings, uMers, uTaut, uApproach, uKick, uKickR, uEcho, uEchoR, uEchoGap, uPan, uShock, uShockR, uChord;
uniform float uSiren, uSirenA, uPerc, uPercR, uDrone, uChop, uFreeze, uCrack, uFacet, uGhost, uTail, uVoice, uDiag, uFlow, uBandW;
varying vec3 vW; varying vec2 vP; varying float vR, vClear;
// A line at every whole number of x, px wide, and gone before it can shimmer.
float line(float x, float w){
  float fw = fwidth(x), d = abs(fract(x - 0.5) - 0.5), sg = max(w, fw * 2.2);
  return exp(-d * d / (sg * sg)) * min(1.0, 1.3 * w / sg) * (1.0 - smoothstep(0.3, 0.7, fw));
}
float ring(float r, float at, float w){ float d = (r - at) / w; return exp(-d * d); }
void main(){
  float r = vR, th = vP.y * TAU;
  float dist = length(vW - cameraPosition);
  // Broad soft contours that walk down into the well, and fainter
  // streams along the fall line: a surface of light, not a wire.
  float ringI = vP.x * uRings + uTime * uFlow, merI = vP.y * uMers;
  float lr = line(ringI, uBandW), lm = line(merI, 0.13) * 0.55;
  float cell = 0.5 + 0.5 * sin(floor(ringI) * 2.4 + th * 3.0 + uTime * 0.7);
  float cf = 0.5 + 0.5 * sin(th * 2.0 + log(r) * 2.2 - uTime * 0.33 + 1.8 * sin(uTime * 0.11 + r * 0.09));
  vec3 cA = drift(cf), cB = drift(cf * 0.6 + 0.4);
  // Eight bars out the lattice lets go from the outside in.
  float keep = (1.0 - smoothstep(0.0, 1.0, (r - mix(RMAX, 13.0, uApproach)) / 9.0));
  float rim = smoothstep(RMAX * 0.98, RMAX * 0.45, r) * smoothstep(RIN, RIN + 0.9, r);
  float deep = exp(-r / 6.0);
  float every = 1.0 - smoothstep(0.1, 0.6, abs(mod(floor(ringI + 0.5), 4.0)));
  float gate = 1.0 - uChop * smoothstep(-0.2, 0.2, sin(merI * 3.14159));
  vec3 col = cA * (lr * (0.10 + 0.24 * deep) + lm * (0.065 + 0.14 * deep) * (1.0 + 3.2 * uTaut * (1.0 - smoothstep(4.0, 60.0, r)))) * uLat * gate;
  float flow = 0.6 + 0.4 * sin(vP.x * 34.0 - uTime * 0.6 + 2.0 * sin(th * 3.0 + uTime * 0.17));
  col += cB * (0.010 + 0.075 * deep + 0.028 * exp(-r / 18.0)) * flow * uLat;
  col += uAccent * lr * every * 0.16 * uChord * uLat * (1.0 - smoothstep(6.0, 40.0, r));
  // The kick: a ring of pressure walking out across the plate.
  col += uPrimary * (lr + 0.6 * lm + 0.04) * ring(r, uKickR, 2.2) * uKick * 0.55 * uLat;
  // A throw, and its repeats behind it, each smaller.
  float side = 1.0 + uPan * sin(th);
  float e = ring(r, uEchoR, 0.7) + 0.6 * ring(r, uEchoR - uEchoGap, 0.65) + 0.36 * ring(r, uEchoR - 2.0 * uEchoGap, 0.6)
          + uTail * (0.22 * ring(r, uEchoR - 3.0 * uEchoGap, 0.8) + 0.13 * ring(r, uEchoR - 4.0 * uEchoGap, 0.8) + 0.08 * ring(r, uEchoR - 5.0 * uEchoGap, 0.8));
  col += uAccent * e * uEcho * side * (0.07 + 0.7 * lm + 0.5 * lr) * smoothstep(RMAX * 0.8, 20.0, r);
  // The return: the front of the wave, and the lattice lit behind it.
  float front = ring(r, uShockR, 2.0);
  col += mix(cA, uAccent, 0.5) * front * uShock * (0.28 + 1.3 * lr + 0.9 * lm);
  col += uPrimary * (lr + lm) * 0.12 * uShock * smoothstep(uShockR, uShockR - 26.0, r);
  // A fakeout: one fracture down a single meridian, and no wave.
  float cm = abs(merI - floor(uMers * 0.31) - 0.0);
  col += uAccent * uCrack * exp(-cm * cm / 0.09) * (1.0 - smoothstep(3.0, 30.0, r)) * 1.2;
  // The visitors that live on the plate.
  float sw = pow(max(0.0, cos(th - uSirenA)), 24.0);
  col += uAccent * uSiren * sw * (0.05 + 0.7 * lr + 0.25 * lm) * (1.0 - smoothstep(5.0, 70.0, r));
  col += uAccent * uPerc * ring(r, uPercR, 0.8) * (0.25 + lm);
  col += uPrimary * uDrone * (0.10 * exp(-r / 4.5) + 0.35 * lr * exp(-r / 9.0)) * (0.75 + 0.25 * sin(uTime * 0.9 - r * 0.8));
  col += vec3(1.0, 0.8, 0.55) * uVoice * lr * 0.25 * exp(-r / 12.0) * (0.5 + 0.5 * sin(ringI * TAU * 0.5 - uTime * 3.0));
  // Frost: the cells hold a light while the cloud is frozen.
  col += mix(uAccent, vec3(1.0), 0.4) * uFreeze * smoothstep(0.6, 0.95, cell) * (lr + lm + 0.05) * 0.35 * (1.0 - smoothstep(6.0, 50.0, r));
  col += uPrimary * uGhost * (lr + lm) * 0.10 * (1.0 - deep);
  col *= keep * rim * exp(-dist * uFog) * vClear * (1.0 - 0.97 * uVoid);
  gl_FragColor = vec4(col, 1.0);
}`;

// Iron sand: it gathers on the nodal lines of the plate's mode, and the
// mode is the bass's note.
const SAND_V = COMMON + SHEET + `
attribute vec4 aS;
uniform float uPx, uSettle, uModeA, uModeB, uN1, uN2, uK1, uK2, uHat, uFreeze, uSandLift, uSand, uShockLift;
varying float vA, vHot;
float cmode(float u, float th, out vec2 g){
  float a1 = cos(uN1 * th), b1 = sin(3.14159 * uK1 * u), a2 = cos(uN2 * th + 0.7), b2 = sin(3.14159 * uK2 * u);
  g.x = uModeA * a1 * cos(3.14159 * uK1 * u) * 3.14159 * uK1 + uModeB * a2 * cos(3.14159 * uK2 * u) * 3.14159 * uK2;
  g.y = -uModeA * uN1 * sin(uN1 * th) * b1 - uModeB * uN2 * sin(uN2 * th + 0.7) * b2;
  return uModeA * a1 * b1 + uModeB * a2 * b2;
}
void main(){
  float u = aS.x, th = aS.y;
  const float LG = 4.2;
  vec2 g; float c;
  for (int i = 0; i < 2; i++) {
    c = cmode(u, th, g);
    float S = g.x * g.x / (LG * LG) + g.y * g.y + 0.6;
    float k = uSettle * (0.55 + 0.42 * aS.z);
    u -= k * c * g.x / (LG * LG * S); th -= k * c * g.y / S;
  }
  u = clamp(u, 0.02, 0.98);
  float r = RIN * pow(RMAX / RIN, u);
  vec3 w = sheetPos(r, th);
  // Off the plate: the wash lifts it, the return throws it, and what is
  // near enough goes round and in.
  float lift = uSandLift * (2.0 + 16.0 * aS.w) * (0.4 + 0.6 * sin(uTime * 0.3 + aS.z * 40.0) * 0.5 + 0.3);
  w.y += lift + uShockLift * aS.w * 2.5 * exp(-sq((r - uShockR) / 4.0)) + 0.05;
  vec4 mv = viewMatrix * vec4(w, 1.0);
  float dist = -mv.z;
  float tw = 0.55 + 0.45 * sin(uTime * (1.0 + 3.0 * aS.w) + aS.z * 90.0);
  vHot = step(0.93, aS.w) + uFreeze * step(0.6, aS.z);
  vA = uSand * exp(-dist * uFog * 0.9) * smoothstep(1.5, 6.0, dist) * (0.35 + 0.65 * aS.z) * (0.7 + 0.3 * tw + 1.6 * uHat * step(0.7, aS.w) * tw)
     * smoothstep(RMAX * 0.8, RMAX * 0.4, r) * clearOf(w) * (1.0 - 0.95 * uVoid);
  gl_PointSize = clamp(uPx * (0.7 + 0.9 * aS.z + 0.8 * uFreeze * aS.w) * 44.0 / max(dist, 1.0), 2.2 * uPx, uPx * 5.0);
  gl_Position = projectionMatrix * mv;
}`;
const SAND_F = `precision highp float; uniform vec3 uPrimary, uAccent; varying float vA, vHot;
void main(){ vec2 c = gl_PointCoord - 0.5; float a = exp(-dot(c, c) * 14.0) * 0.6; gl_FragColor = vec4(mix(uAccent * 0.55 + uPrimary * 0.12, uAccent + 0.25, min(vHot, 1.0)) * a * vA, 1.0); }`;

// The hole and its ring. Each pixel's ray is stepped through the field
// (the bending of light round a mass that does not spin), and wherever
// it crosses the ring's plane it takes the ring's light. The shadow and
// the hairline at its edge come from the ray's impact parameter alone,
// so their edges are exact however few the steps.
const HOLE_V = `varying vec3 vW; void main(){ vec4 w = modelMatrix * vec4(position, 1.0); vW = w.xyz; gl_Position = projectionMatrix * viewMatrix * w; }`;
const HOLE_F = steps => COMMON + `
#define STEPS ${steps}
#define KS ${(7.6 / steps).toFixed(4)}
uniform float uDin, uDout, uDisc, uHair, uSpin, uVoice, uGhost, uSmear, uHot, uChord, uCrack, uWob, uWobM, uWobPh, uHat, uBrake, uEcho, uEchoR, uEchoGap;
uniform vec3 uCamR, uCamU;
varying vec3 vW;
float dnoise(vec2 p, float per){
  vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  float y0 = mod(i.y, per), y1 = mod(i.y + 1.0, per);
  return mix(mix(hash21(vec2(i.x, y0)), hash21(vec2(i.x + 1.0, y0)), f.x), mix(hash21(vec2(i.x, y1)), hash21(vec2(i.x + 1.0, y1)), f.x), f.y);
}
float discH(vec3 p){ float r = length(p.xz); return uWob * 0.15 * max(r - uDin, 0.0) * sin(uWobM * atan(p.z, p.x) - uWobPh + r * 0.35); }
vec4 discAt(vec3 p, vec3 v){
  float r = length(p.xz), span = max(uDout - uDin, 0.02), x = (r - uDin) / span;
  if (x < -0.05 || x > 1.0) return vec4(0.0);
  float ph = atan(p.z, p.x), om = 5.0 * pow(r, -1.5);
  float A = ph / TAU * 24.0;
  // Each orbit turns at its own rate; two copies of the grain, half a
  // cycle apart, so it never winds itself into a spiral.
  float c1 = fract(uSpin * 0.06), c2 = fract(uSpin * 0.06 + 0.5);
  float rn = r * (6.0 - 3.5 * uSmear);
  float n1 = dnoise(vec2(rn, A + om * (c1 - 0.5) * 65.0 + uSpin * 0.45), 24.0);
  float n2 = dnoise(vec2(rn + 7.3, A + om * (c2 - 0.5) * 65.0 + uSpin * 0.45), 24.0);
  float n = mix(n1, n2, abs(2.0 * c1 - 1.0));
  float grooves = 0.62 + 0.38 * sin(r * 4.6 + n * 5.0);
  float edge = smoothstep(-0.05, 0.02, x) * (1.0 - smoothstep(0.72, 1.0, x));
  float hot = exp(-x * span * 2.2) * uHot;
  float body = pow(max(1.0 - x, 0.0), 1.7) * (0.25 + 0.95 * n * grooves) * (1.0 - 0.5 * uSmear) + 0.3 * uSmear * (1.0 - x);
  // A throw is heard in the ring too.
  body += uEcho * 0.8 * exp(-sq((r - uDin - mod(uEchoR * 0.25, span + 2.0)) / 0.25));
  float em = edge * (hot * 2.2 + body);
  // What comes toward the eye is brighter than what goes away.
  vec3 tang = normalize(vec3(-p.z, 0.0, p.x));
  float dop = 1.0 + 0.62 * dot(tang, -v); dop = dop * dop;
  vec3 flowc = drift(0.5 + 0.5 * sin(ph * 2.0 + r * 0.55 - uTime * 0.4 + 1.5 * sin(uTime * 0.13 + ph)));
  vec3 tint = mix(flowc, mix(uPrimary, vec3(1.0), 0.72), clamp(hot * 0.8, 0.0, 1.0));
  tint = mix(tint, uAccent, clamp(uChord * smoothstep(0.25, 0.9, x) * 0.8 + uHat * 0.25 * smoothstep(0.65, 0.9, n), 0.0, 1.0));
  tint = mix(tint, tint * vec3(1.25, 0.6, 0.45), uBrake);
  return vec4(tint * em * dop * uDisc, clamp(em * 1.3, 0.0, 0.92));
}
void main(){
  vec3 ro = cameraPosition, rd = normalize(vW - ro);
  float bw = length(cross(ro, rd)), b = bw / uRs;
  float RB = uDout + 1.6;
  if (bw > RB) discard;
  float tca = -dot(ro, rd), th = sqrt(RB * RB - bw * bw);
  vec3 p = (ro + rd * (tca - th)) / uRs, v = rd;
  vec3 hv = cross(p, v); float h2 = dot(hv, hv);
  vec3 col = vec3(0.0); float trans = 1.0, seen = 0.0;
  float fw = fwidth(b) * 1.2 + 0.004;
  float sh = 1.0 - smoothstep(2.598 - fw, 2.598 + fw, b);
  float out_ = 1.0 - sh;
  float wob = step(0.002, uWob);
  float hP = p.y * uRs - wob * discH(p * uRs);
  for (int i = 0; i < STEPS; i++) {
    float r = length(p);
    if (r < 1.0 || trans < 0.03) break;
    if (r * uRs > RB + 0.3 && dot(p, v) > 0.0) break;
    float dt = max(0.05, KS * r);
    float r2 = r * r;
    v += -1.5 * h2 * p / (r2 * r2 * r) * dt;
    vec3 pn = p + v * dt;
    float hN = pn.y * uRs; if (wob > 0.5) hN -= discH(pn * uRs);
    if (hP * hN < 0.0) {
      vec4 e = discAt(mix(p, pn, hP / (hP - hN)) * uRs, normalize(v));
      // Inside the shadow only the ring's near side is in front of it.
      float okc = mix(1.0, out_, seen);
      col += trans * e.rgb * okc; trans *= 1.0 - e.a * okc; seen = 1.0;
    }
    p = pn; hP = hN;
  }
  vec3 pc = ro + rd * tca;
  float ang_ = atan(dot(pc, uCamU), dot(pc, uCamR));
  // The photon ring: light that went once round before it left, as a soft band.
  float hw = 0.13 + fw;
  float hl = exp(-sq((b - 2.74) / hw)) * 0.55;
  vec3 white = mix(uPrimary, vec3(1.0), 0.62);
  col += white * hl * uHair * 1.5;
  col += drift(0.5 + 0.5 * sin(ang_ * 2.0 + uTime * 0.3)) * out_ * (uHair * 0.10 * exp(-(b - 2.6) * 1.1) + (uHair + uDisc) * 0.022 * exp(-(b - 2.6) * 0.28) * smoothstep(RB, RB * 0.55, bw));
  // A fakeout: a crescent of the ring shows, and no more.
  float ang = ang_;
  float cres = pow(max(0.0, cos(ang - 0.5)), 3.0);
  col += mix(uAccent, vec3(1.0), 0.4) * uCrack * cres * out_ * (exp(-sq((b - 2.75) / (0.09 + fw))) * 2.4 + 0.25 * exp(-(b - 2.6) * 2.2));
  // A voice: rings that walk out from the edge of the shadow.
  col += vec3(1.0, 0.8, 0.55) * uVoice * out_ * 0.16 * exp(-(b - 2.6) * 0.45) * pow(0.5 + 0.5 * sin(b * 9.0 - uTime * 4.0), 3.0);
  // A ghost throw: the ring's second image, out of register.
  col += uPrimary * uGhost * out_ * exp(-sq((b - 3.6 - 0.15 * sin(ang * 3.0 + uTime)) / (0.16 + fw))) * 0.6;
  float alpha = sh + out_ * (1.0 - trans) * 0.85;
  gl_FragColor = vec4(col * out_ * (1.0 - 0.75 * uVoid) + col * sh * (1.0 - uVoid), alpha);
}`;

// Far behind: a cage of geodesics and a field of stars, looked up along
// the bent ray, so the hole lenses them and the return's wave is seen
// to pass through them.
const CAGE_V = `varying vec3 vW; void main(){ vW = position; gl_Position = projectionMatrix * viewMatrix * vec4(position + cameraPosition, 1.0); }`;
const CAGE_F = COMMON + `
uniform float uThetaE, uShockTh, uShockA, uCage, uStars, uApproach, uLit, uCageN, uChord, uKeep, uHaze;
varying vec3 vW;
float gl1(float x, float fw, float w){ float d = abs(fract(x - 0.5) - 0.5), sg = max(w, fw * 2.2); return exp(-d * d / (sg * sg)) * min(1.0, 1.3 * w / sg) * (1.0 - smoothstep(0.3, 0.7, fw)); }
void main(){
  vec3 rd = normalize(vW), hd = normalize(-cameraPosition);
  float c = dot(rd, hd); vec3 perp = rd - hd * c; float s = length(perp);
  float th = atan(s, c); vec3 e = perp / max(s, 1e-5);
  float sw = th - uShockTh, g = exp(-sw * sw / 0.006);
  float beta = th - uThetaE * uThetaE / max(th, 0.004) + uShockA * 0.07 * g * sin(sw * 13.0);
  vec3 q = hd * cos(beta) + e * sin(beta);
  float lon = atan(q.z, q.x) / TAU, lon2 = atan(-q.z, -q.x) / TAU, lat = asin(clamp(q.y, -1.0, 1.0)) / 3.14159;
  float fl = min(fwidth(lon), fwidth(lon2)) * uCageN * 2.0, fb = fwidth(lat) * uCageN;
  float a = lon * uCageN * 2.0, bq = lat * uCageN;
  float polar = (1.0 - smoothstep(0.42, 0.5, abs(lat)));
  float lines = gl1(a, fl, 0.07) * polar + gl1(bq, fb, 0.07) + 0.5 * gl1(a + bq, fl + fb, 0.07) * polar;
  float near = exp(-th * 3.0);
  float far = 1.0 - uApproach * smoothstep(0.12, 0.7, th);
  vec3 col = uBg * (1.0 - 0.8 * uVoid);
  // Haze: slow fields of colour in the far air.
  float nf = 0.5 + 0.5 * sin(q.x * 2.3 + uTime * 0.07 + 1.5 * sin(q.y * 3.1 - uTime * 0.05 + q.z * 1.7));
  float nf2 = 0.5 + 0.5 * sin(q.z * 3.4 - uTime * 0.09 + 1.3 * sin(q.x * 2.2 + uTime * 0.04));
  vec3 air = drift(nf2);
  col += air * (0.0035 * nf * nf + 0.012 * exp(-th * 2.6) * (0.6 + 0.4 * nf2)) * uHaze * (1.0 - uVoid);
  col += air * lines * (uCage * (0.35 + 0.65 * near) + uLit * 0.3 * smoothstep(uShockTh, uShockTh - 0.5, th) * uShockA + uShockA * g * 0.5) * far;
  col += uAccent * lines * uChord * 0.02 * near;
  // Stars, in cells of the bent direction.
  vec3 sp = q * 42.0, id = floor(sp);
  float h = hash31(id);
  vec3 ctr = id + 0.5 + (vec3(hash31(id + 3.1), hash31(id + 7.7), hash31(id + 5.3)) - 0.5) * 0.5;
  float fs_ = length(fwidth(sp)), size = max(0.07, fs_ * 1.5);
  vec3 dd = sp - ctr;
  float st = exp(-dot(dd, dd) / (size * size) * 2.2) * step(1.0 - uStars, h) * min(1.0, 0.07 / size) * min(1.0, 0.07 / size);
  col += mix(uAccent, vec3(0.8, 0.85, 1.0), hash31(id + 1.3)) * st * (0.25 + 1.4 * hash31(id + 9.1)) * (1.0 - 0.8 * uVoid) * uKeep;
  col += uPrimary * 0.004 * exp(-th * 5.0) * (1.0 - uVoid);
  gl_FragColor = vec4(col, 1.0);
}`;

// The bodies in orbit.
const NODE_V = COMMON + `
attribute vec4 aQ; attribute float aRnd;
uniform float uPx, uNode, uHat, uTwin;
varying float vA, vRnd;
void main(){
  vec3 w = orbit(aQ, uOrbT);
  vec4 mv = viewMatrix * vec4(w, 1.0); float dist = -mv.z;
  float big = 1.0 + 2.4 * uTwin * step(aRnd, -0.5);
  vA = uNode * clearOf(w) * exp(-dist * uFog * 0.4) * (0.6 + 0.4 * abs(aRnd) + uHat * 0.8 * step(0.5, abs(aRnd))) * big * (1.0 - uVoid);
  vRnd = aRnd;
  gl_PointSize = clamp(uPx * 300.0 * big / max(dist, 1.0), 3.0, uPx * 34.0);
  gl_Position = projectionMatrix * mv;
}`;
const NODE_F = `precision highp float; uniform vec3 uPrimary, uAccent; uniform float uTwin; varying float vA, vRnd;
void main(){
  vec2 c = (gl_PointCoord - 0.5) * 2.0; float r = length(c);
  float core = exp(-r * r * 60.0), glow = exp(-r * 5.0) * 0.22 * (1.0 - smoothstep(0.6, 1.0, r));
  vec3 tint = mix(mix(uPrimary, vec3(1.0), 0.6), uAccent, uTwin * step(vRnd, -0.5));
  gl_FragColor = vec4(tint * (core * 2.5 + glow) * vA, 1.0);
}`;

// Arcs: a crack of current from one body to another, or down to the
// ring's inner edge. Jagged by whole knots, re-drawn each time it fires.
const ARC_V = COMMON + `
attribute vec2 aST; attribute vec4 iA; attribute vec4 iB; attribute vec4 iR;
uniform float uArc, uArcSeed, uArcDens, uPxS, uDin, uHook, uJag;
varying float vX, vI, vS, vHook;
vec3 h3(float n){ return vec3(hash11(n), hash11(n + 17.3), hash11(n + 41.9)); }
vec3 path(vec3 A, vec3 B, float s, float seed, float len){
  vec3 m = mix(A, B, s);
  float env = pow(sin(3.14159 * s), 0.7);
  // Round the hole, never through it.
  vec3 ab = B - A; float t0 = clamp(-dot(A, ab) / max(dot(ab, ab), 1e-4), 0.0, 1.0);
  vec3 near = A + ab * t0; float nl = length(near);
  vec3 side = normalize(cross(ab, vec3(0.3, 1.0, 0.2))) * (iR.y < 0.5 ? -1.0 : 1.0);
  vec3 away = nl > 0.5 ? near / nl : side;
  m += normalize(away + side * 0.5 + vec3(0.0, 0.35, 0.0)) * env * max(0.0, 6.0 * uRs - nl) * 1.5;
  // It writhes, in long curves.
  vec3 j = sin(s * vec3(5.1, 6.7, 4.3) + h3(seed) * TAU + uTime * vec3(2.1, 1.7, 2.6)) * 0.5
         + sin(s * vec3(11.0, 9.0, 12.0) + h3(seed + 3.0) * TAU - uTime * vec3(3.0, 2.4, 2.8)) * 0.2;
  return m + j * env * len * 0.17 * uJag;
}
void main(){
  vec3 A = orbit(iA, uOrbT);
  vec3 B = iB.x > 0.5 ? orbit(iB, uOrbT) : normalize(vec3(A.x, 0.0, A.z) + vec3(iR.z - 0.5, 0.0, iR.w - 0.5) * 0.8) * (uDin + 0.3);
  float len = length(B - A);
  float seed = floor(uArcSeed) * 7.13 + iR.x * 311.0;
  float hook = step(iR.x, -0.5);
  float fire = hook > 0.5 ? uHook : uArc * step(hash11(floor(uArcSeed) * 3.7 + iR.x * 91.0), uArcDens);
  vec3 P = path(A, B, aST.x, seed, len), P2 = path(A, B, min(aST.x + 0.02, 1.0), seed, len), P0 = path(A, B, max(aST.x - 0.02, 0.0), seed, len);
  vec3 tang = normalize(P2 - P0 + 1e-5), toCam = cameraPosition - P; float dist = length(toCam);
  vec3 sd = normalize(cross(tang, toCam));
  float px = dist * uPxS;
  float w = max(0.12 + 0.08 * hook, 2.4 * px) * 2.4;
  vec3 wp = P + sd * aST.y * w;
  vX = aST.y; vS = aST.x; vHook = hook;
  vI = fire * smoothstep(0.2, 0.75, fire) * clearOf(P) * exp(-dist * uFog * 0.3) * min(1.0, (0.12 + 0.08 * hook) / (2.4 * px) + 0.5);
  gl_Position = fire > 0.003 ? projectionMatrix * viewMatrix * vec4(wp, 1.0) : vec4(2.0, 2.0, 2.0, 1.0);
}`;
const ARC_F = `precision highp float; uniform vec3 uPrimary, uAccent; varying float vX, vI, vS, vHook;
void main(){
  float x = vX * 2.4;
  float core = exp(-x * x * 2.2) * (0.75 + 0.25 * sin(vS * 40.0 - vI * 3.0)), glow = exp(-abs(x) * 1.5) * 0.18 * (1.0 - abs(vX));
  vec3 tint = mix(mix(uPrimary, vec3(1.0), 0.38), mix(uAccent, vec3(1.0), 0.25), vHook);
  float ends = smoothstep(0.0, 0.14, vS) * (1.0 - smoothstep(0.86, 1.0, vS));
  gl_FragColor = vec4(tint * (core * 1.15 + glow) * vI * ends * (1.0 + 0.6 * vHook), 1.0);
}`;

// A visitor in orbit: a comet, its tail laid back along its own path.
const RIB_V = COMMON + `
uniform vec4 uQ; uniform float uLevel, uTrail, uWide, uVib, uPxS;
varying vec2 vUv; varying float vFade;
void main(){
  float s = uv.x, side = uv.y - 0.5;
  vec4 q = uQ; q.x += (1.0 - smoothstep(0.0, 0.4, uLevel)) * 34.0;
  float tt = uOrbT - s * uTrail;
  vec3 P = orbit(q, tt), P2 = orbit(q, tt + 0.04);
  vec3 tang = normalize(P2 - P);
  P += normalize(P) * sin(s * 26.0 - uTime * 5.0) * uVib * smoothstep(0.0, 0.25, s);
  vec3 toCam = cameraPosition - P; float dist = length(toCam);
  vec3 sd = normalize(cross(tang, toCam));
  float w = max(uWide * (0.25 + 0.75 * pow(1.0 - s, 0.6)) * (0.7 + 0.3 * sin(s * 9.0 + uTime)), 2.6 * dist * uPxS);
  vec3 wp = P + sd * side * 2.0 * w;
  vUv = uv; vFade = clearOf(P) * exp(-dist * uFog * 0.3) * (1.0 - uVoid);
  gl_Position = projectionMatrix * viewMatrix * vec4(wp, 1.0);
}`;
const RIB_F = `precision highp float; uniform vec3 uColor; uniform float uLevel, uSoft; varying vec2 vUv; varying float vFade;
void main(){
  float x = abs(vUv.y - 0.5) * 2.0, s = vUv.x;
  float a = mix(exp(-x * x * 6.0), (1.0 - x) * (1.0 - x) * 0.45, uSoft);
  float tail = pow(1.0 - s, 1.8) * smoothstep(0.0, 0.012, s);
  float head = exp(-s * s * 2600.0) * exp(-x * x * 5.0) * 4.0 * (1.0 - uSoft);
  gl_FragColor = vec4(uColor * (a * tail * 1.5 + head) * uLevel * vFade, 1.0);
}`;

// The horn: two jets up and down the axis.
const JET_V = COMMON + `varying vec2 vUv; varying float vF; varying vec3 vWp;
void main(){ vUv = uv; vec4 w = modelMatrix * vec4(position, 1.0); vWp = w.xyz; vF = exp(-length(w.xyz - cameraPosition) * uFog * 0.2); gl_Position = projectionMatrix * viewMatrix * w; }`;
const JET_F = `precision highp float; uniform vec3 uColor, uPrimary; uniform float uLevel, uTime, uRs; varying vec2 vUv; varying float vF; varying vec3 vWp;
void main(){
  float y = abs(vUv.y - 0.5) * 2.0, x = (vUv.x - 0.5) * 2.0;
  float w = 0.06 + 0.5 * y;
  float beam = exp(-x * x / (w * w)) * pow(0.06 / w, 0.55) * (0.55 + 0.45 * sin(y * 30.0 - uTime * 4.0 + x / w * 2.6));
  vec3 rd = normalize(vWp - cameraPosition);
  float bb = length(cross(cameraPosition, rd)) / uRs;
  float clear = smoothstep(2.62, 3.1, bb);
  float knots = 0.5 + 0.5 * pow(0.5 + 0.5 * sin(y * 19.0 - uTime * 5.0), 3.0);
  float reach = smoothstep(0.03, 0.08, y) * pow(1.0 - y, 2.2);
  float thin = exp(-x * x * 1600.0) * 0.25;
  gl_FragColor = vec4((uColor * beam * knots + mix(uColor, vec3(1.0), 0.5) * thin) * reach * clear * uLevel * vF * 0.55, 1.0);
}`;

const rnd = (seed, i, k) => { const x = Math.sin(i * 127.1 + k * 311.7 + (seed % 9973) * 0.731) * 43758.5453; return x - Math.floor(x); };
const smooth = x => { x = x < 0 ? 0 : x > 1 ? 1 : x; return x * x * (3 - 2 * x); };

function create() {
  const group = new THREE.Group();
  const owned = [];
  const keep = x => { owned.push(x); return x; };
  const col = { bg: new THREE.Color(), pri: new THREE.Color(), acc: new THREE.Color(), bgT: new THREE.Color(), priT: new THREE.Color(), accT: new THREE.Color(), tmp: new THREE.Color() };
  const G = {
    uTime: { value: 0 }, uRs: { value: 1 }, uVoid: { value: 0 }, uFog: { value: 0.012 }, uOrbT: { value: 0 },
    uBg: { value: new THREE.Color() }, uPrimary: { value: new THREE.Color() }, uAccent: { value: new THREE.Color() }, uTint2: { value: new THREE.Color() },
    // the sheet's shape, shared by the lattice and the sand
    uDepth: { value: 1 }, uPull: { value: 0 }, uShock: { value: 0 }, uShockR: { value: 999 }, uLean: { value: 0 },
    uWob: { value: 0 }, uWobM: { value: 3 }, uWobPh: { value: 0 }, uSpring: { value: 0 }, uKick: { value: 0 }, uRimLift: { value: 0 }, uFacet: { value: 0 }, uWash: { value: 0 },
    uEcho: { value: 0 }, uEchoR: { value: -99 }, uEchoGap: { value: 6 }, uGhost: { value: 0 }, uFreeze: { value: 0 }, uHat: { value: 0 }, uChord: { value: 0 },
    uPx: { value: 1 }, uPxS: { value: 0.001 }, uDin: { value: 3 },
  };
  const U = extra => Object.assign({}, G, extra);
  let sig = null, cam = null, ctx = null, first = true, portrait = false, viewH = 720;
  let spin = 0, orbT = 0, az = 0.6, arcHold = 0, hookHold = 0, modeMix = 0.4, tw = '';
  let sheet, sand, hole, cage, nodes, arcs, jet;
  const ribs = [];
  let SU, NU, HU, CU, OU, AU, JU;

  function init(c) {
    ctx = c; cam = c.camera;
    const seed = c.seed || 1, budget = c.tier.budget;
    portrait = c.aspect < 1;
    viewH = c.renderer && c.renderer.domElement ? c.renderer.domElement.height || 720 : 720;
    az = rnd(seed, 1, 1) * 6.28;
    const add = { blending: THREE.AdditiveBlending, depthWrite: false, depthTest: false, transparent: true };

    // ---- the cage and the stars, lensed ----
    cage = new THREE.Mesh(keep(new THREE.IcosahedronGeometry(900, 2)), keep(new THREE.ShaderMaterial({
      vertexShader: CAGE_V, fragmentShader: CAGE_F, side: THREE.BackSide, depthWrite: false, depthTest: false,
      uniforms: U({ uThetaE: { value: 0.1 }, uShockTh: { value: 9 }, uShockA: { value: 0 }, uCage: { value: 0.02 }, uStars: { value: 0.1 }, uApproach: { value: 0 }, uLit: { value: 0 }, uCageN: { value: 18 }, uKeep: { value: 1 }, uHaze: { value: 1 } }),
    })));
    cage.frustumCulled = false; cage.renderOrder = -5; group.add(cage);
    CU = cage.material.uniforms;

    // ---- the sheet ----
    const nr = Math.max(48, Math.round(112 * Math.sqrt(budget))), nt = Math.max(96, Math.round(192 * Math.sqrt(budget)));
    const sg = keep(new THREE.BufferGeometry());
    const uv = new Float32Array((nr + 1) * (nt + 1) * 2), ix = new Uint32Array(nr * nt * 6);
    let p = 0, q = 0;
    for (let i = 0; i <= nr; i++) for (let j = 0; j <= nt; j++) { uv[p++] = i / nr; uv[p++] = j / nt; }
    for (let i = 0; i < nr; i++) for (let j = 0; j < nt; j++) {
      const a = i * (nt + 1) + j, b = a + nt + 1;
      ix[q++] = a; ix[q++] = b; ix[q++] = a + 1; ix[q++] = a + 1; ix[q++] = b; ix[q++] = b + 1;
    }
    sg.setAttribute('aUV', new THREE.BufferAttribute(uv, 2));
    sg.setAttribute('position', new THREE.BufferAttribute(new Float32Array((nr + 1) * (nt + 1) * 3), 3));
    sg.setIndex(new THREE.BufferAttribute(ix, 1));
    sheet = new THREE.Mesh(sg, keep(new THREE.ShaderMaterial({
      vertexShader: SHEET_V, fragmentShader: SHEET_F, side: THREE.DoubleSide, ...add,
      uniforms: U({ uLat: { value: 1 }, uRings: { value: 26 }, uMers: { value: 48 }, uTaut: { value: 0 }, uApproach: { value: 0 }, uKickR: { value: 0 }, uPan: { value: 0 },
        uSiren: { value: 0 }, uSirenA: { value: 0 }, uPerc: { value: 0 }, uPercR: { value: 0 }, uDrone: { value: 0 }, uChop: { value: 0 }, uCrack: { value: 0 }, uTail: { value: 0 }, uVoice: { value: 0 }, uDiag: { value: 0 }, uFlow: { value: 0.2 }, uBandW: { value: 0.16 } }),
    })));
    sheet.frustumCulled = false; sheet.renderOrder = 1; group.add(sheet);
    SU = sheet.material.uniforms;

    // ---- the sand ----
    const ns = Math.max(3500, Math.round(16000 * budget));
    const ng = keep(new THREE.BufferGeometry());
    const sa = new Float32Array(ns * 4);
    for (let i = 0; i < ns; i++) {
      sa[i * 4] = 0.08 + 0.72 * Math.pow(rnd(seed, i, 21), 0.85); sa[i * 4 + 1] = rnd(seed, i, 22) * 6.2831853;
      sa[i * 4 + 2] = rnd(seed, i, 23); sa[i * 4 + 3] = rnd(seed, i, 24);
    }
    ng.setAttribute('aS', new THREE.BufferAttribute(sa, 4));
    ng.setAttribute('position', new THREE.BufferAttribute(new Float32Array(ns * 3), 3));
    sand = new THREE.Points(ng, keep(new THREE.ShaderMaterial({
      vertexShader: SAND_V, fragmentShader: SAND_F, ...add,
      uniforms: U({ uSettle: { value: 1 }, uModeA: { value: 1 }, uModeB: { value: 0 }, uN1: { value: 4 }, uN2: { value: 7 }, uK1: { value: 7 }, uK2: { value: 11 }, uSandLift: { value: 0 }, uSand: { value: 0.5 }, uShockLift: { value: 0 } }),
    })));
    sand.frustumCulled = false; sand.renderOrder = 2; group.add(sand);
    NU = sand.material.uniforms;
    NU.uN1.value = 3 + Math.floor(rnd(seed, 2, 2) * 3); NU.uN2.value = 6 + Math.floor(rnd(seed, 3, 2) * 4);

    // ---- the hole and its ring ----
    hole = new THREE.Mesh(keep(new THREE.PlaneGeometry(1, 1)), keep(new THREE.ShaderMaterial({
      vertexShader: HOLE_V, fragmentShader: HOLE_F(Math.max(16, Math.min(56, c.tier.steps | 0))), depthWrite: false, depthTest: false, transparent: true,
      blending: THREE.CustomBlending, blendEquation: THREE.AddEquation, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor,
      uniforms: U({ uDout: { value: 9 }, uDisc: { value: 1 }, uHair: { value: 1 }, uSpin: { value: 0 }, uVoice: { value: 0 }, uSmear: { value: 0 }, uHot: { value: 1 }, uCrack: { value: 0 }, uBrake: { value: 0 },
        uCamR: { value: new THREE.Vector3(1, 0, 0) }, uCamU: { value: new THREE.Vector3(0, 1, 0) } }),
    })));
    hole.frustumCulled = false; hole.renderOrder = 3; group.add(hole);
    HU = hole.material.uniforms;

    // ---- the bodies in orbit ----
    const nn = 9;
    const og = keep(new THREE.BufferGeometry());
    const oq = new Float32Array(nn * 4), or = new Float32Array(nn);
    for (let i = 0; i < nn; i++) {
      // Two twins opposite each other, and two constellations: bodies
      // on one orbit keep their distance, so an arc between them is short.
      const twin = i < 2, gA = i < 6, g = gA ? 1 : 2, k = gA ? i - 2 : i - 6;
      oq[i * 4] = twin ? 10.5 : gA ? 7.6 : 13.5; oq[i * 4 + 1] = twin ? i * Math.PI : rnd(seed, g, 32) * 6.283 + k * (gA ? 0.78 : 0.5) * (0.85 + 0.3 * rnd(seed, i, 36));
      oq[i * 4 + 2] = twin ? 0.16 : gA ? 0.42 : -0.24; oq[i * 4 + 3] = twin ? 0.4 : rnd(seed, g, 34) * 6.283;
      or[i] = twin ? -1 : 0.1 + 0.9 * rnd(seed, i, 35);
    }
    og.setAttribute('aQ', new THREE.BufferAttribute(oq, 4)); og.setAttribute('aRnd', new THREE.BufferAttribute(or, 1));
    og.setAttribute('position', new THREE.BufferAttribute(new Float32Array(nn * 3), 3));
    nodes = new THREE.Points(og, keep(new THREE.ShaderMaterial({ vertexShader: NODE_V, fragmentShader: NODE_F, uniforms: U({ uNode: { value: 0.5 }, uTwin: { value: 0 } }), ...add })));
    nodes.frustumCulled = false; nodes.renderOrder = 6; group.add(nodes);
    OU = nodes.material.uniforms;

    // ---- the arcs ----
    const SEG = 40, na = Math.max(8, Math.round(18 * budget)) + 1;
    const ag = keep(new THREE.InstancedBufferGeometry());
    const st = new Float32Array((SEG + 1) * 4), ai = new Uint16Array(SEG * 6);
    for (let i = 0; i <= SEG; i++) { st[i * 4] = i / SEG; st[i * 4 + 1] = -1; st[i * 4 + 2] = i / SEG; st[i * 4 + 3] = 1; }
    for (let i = 0; i < SEG; i++) { const a = i * 2; ai[i * 6] = a; ai[i * 6 + 1] = a + 1; ai[i * 6 + 2] = a + 2; ai[i * 6 + 3] = a + 2; ai[i * 6 + 4] = a + 1; ai[i * 6 + 5] = a + 3; }
    ag.setAttribute('aST', new THREE.BufferAttribute(st, 2));
    ag.setAttribute('position', new THREE.BufferAttribute(new Float32Array((SEG + 1) * 6), 3));
    ag.setIndex(new THREE.BufferAttribute(ai, 1));
    const iA = new Float32Array(na * 4), iB = new Float32Array(na * 4), iR = new Float32Array(na * 4);
    for (let i = 0; i < na; i++) {
      // The first is the hook's: twin to twin. The rest: body to body,
      // and one in three down to the ring.
      // The first is the hook's: twin to twin. The rest: neighbours in a
      // constellation, and one in three down to the ring.
      const down = i > 0 && i % 3 === 0, pr = i % 5;
      const a = i === 0 ? 0 : down ? 2 + (i * 5) % 7 : pr < 3 ? 2 + pr : 3 + pr, b = i === 0 ? 1 : a + 1;
      for (let k = 0; k < 4; k++) { iA[i * 4 + k] = oq[a * 4 + k]; iB[i * 4 + k] = down ? 0 : oq[b * 4 + k]; iR[i * 4 + k] = rnd(seed, i, 43 + k); }
      if (i === 0) iR[0] = -1;
    }
    ag.setAttribute('iA', new THREE.InstancedBufferAttribute(iA, 4)); ag.setAttribute('iB', new THREE.InstancedBufferAttribute(iB, 4)); ag.setAttribute('iR', new THREE.InstancedBufferAttribute(iR, 4));
    ag.instanceCount = na;
    arcs = new THREE.Mesh(ag, keep(new THREE.ShaderMaterial({ vertexShader: ARC_V, fragmentShader: ARC_F, side: THREE.DoubleSide, ...add,
      uniforms: U({ uArc: { value: 0 }, uArcSeed: { value: 0 }, uArcDens: { value: 0.3 }, uHook: { value: 0 }, uJag: { value: 1 } }) })));
    arcs.frustumCulled = false; arcs.renderOrder = 7; group.add(arcs);
    AU = arcs.material.uniforms;

    // ---- the visitors ----
    const ribG = keep(new THREE.PlaneGeometry(1, 1, 120, 1));
    const rib = (r, ph, inc, nodeA, trail, wide, vib, soft) => {
      const m = new THREE.Mesh(ribG, keep(new THREE.ShaderMaterial({ vertexShader: RIB_V, fragmentShader: RIB_F, side: THREE.DoubleSide, ...add,
        uniforms: U({ uQ: { value: new THREE.Vector4(r, ph, inc, nodeA) }, uLevel: { value: 0 }, uTrail: { value: trail }, uWide: { value: wide }, uVib: { value: vib }, uSoft: { value: soft }, uColor: { value: new THREE.Color() } }) })));
      m.frustumCulled = false; m.renderOrder = 8; m.visible = false; group.add(m); ribs.push(m);
    };
    rib(8.5, 1.0, 0.5, 0.3, 9, 0.42, 0.22, 0);      // melodica: a bright comet, its tail a sung line
    rib(17, 3.3, -0.22, 2.0, 26, 1.7, 0, 1);        // sigh: a pale veil, far out and slow
    rib(5.6, 5.0, 1.25, 1.1, 4.2, 0.24, 0.08, 0);   // the voice: warm, close in, over the poles
    jet = new THREE.Mesh(keep(new THREE.PlaneGeometry(8, 32)), keep(new THREE.ShaderMaterial({ vertexShader: JET_V, fragmentShader: JET_F, side: THREE.DoubleSide, ...add,
      uniforms: U({ uLevel: { value: 0 }, uColor: { value: new THREE.Color() } }) })));
    jet.frustumCulled = false; jet.renderOrder = 5; jet.visible = false; group.add(jet);
    JU = jet.material.uniforms;

    applySignature(c.signature);
  }

  function applySignature(s) {
    sig = s || { bg: '#030306', primary: '#7b4ce8', accent: '#dde6f0', fog: 0.5, pace: 1, scale: 1, twist: '' };
    tw = sig.twist || '';
    col.bgT.set(sig.bg); col.priT.set(sig.primary); col.accT.set(sig.accent);
    if (sig.mixWith) { col.bgT.lerp(col.tmp.set(sig.mixWith.bg), sig.mix); col.priT.lerp(col.tmp.set(sig.mixWith.primary), sig.mix); col.accT.lerp(col.tmp.set(sig.mixWith.accent), sig.mix); }
    if (first) { col.bg.copy(col.bgT); col.pri.copy(col.priT); col.acc.copy(col.accT); first = false; }
  }

  function resize(w, h) { portrait = w / h < 1; viewH = h; }

  function update(fs, dt) {
    const F = fs.future, X = fs.fx, N = fs.notes, L = fs.live, V = F.visitors, D = fs.dna, red = ctx.reduced;
    const sb = fs.standby;
    const k = 1 - Math.exp(-dt / 0.9);
    col.bg.lerp(col.bgT, k); col.pri.lerp(col.priT, k); col.acc.lerp(col.accT, k);
    const hue = (F.harmonicHue + (F.chordIndex % 3 - 1) * 4) / 360;
    G.uBg.value.copy(col.bg);
    G.uPrimary.value.copy(col.pri).offsetHSL(hue, 0, 0.03 * F.major);
    G.uAccent.value.copy(col.acc).offsetHSL(hue * 0.6, 0, 0);
    // The neighbour in hue swings slowly from one side of the primary to the other.
    G.uTint2.value.copy(G.uPrimary.value).offsetHSL(0.14 * Math.sin(fs.t * 0.09) + 0.05 * Math.sin(fs.t * 0.23 + 1.3), 0.05, 0.02);

    const sparse = tw === 'sparse', arcy = tw === 'arcs', wobbly = tw === 'wobble', split = tw === 'split';
    const scale = sig.scale || 1, space = scale > 1.2, pace = sig.pace || 1;
    const live = 1 - sb, quiet = F.airlockVoid, sps = fs.stepSec;
    const ten = smooth(F.buildTension), breath = F.preDropBreath, fake = F.fakeHold;
    const inb = F.inBreakdown * (1 - ten), third = Math.min(fs.thirdF, 2);
    const washed = Math.max(0, (F.washDissolve - 0.4) / 0.6);
    const kick = N.kickImpact * live * (1 - 0.4 * F.half), snare = N.snareCrack * live, hat = N.hatShimmer * live;
    const chord = (N.chordBloom * 0.8 + 0.6 * F.chordTurn) * live;

    // ---- time: the orbits, and the ring's own turning ----
    const turn = dt * fs.speed * pace * (1 + 1.2 * F.peak + 1.6 * ten + 1.5 * F.dropImpact) * (1 - 0.5 * inb) * (sparse ? 0.6 : 1);
    spin += turn; orbT += turn * 0.8;
    if (spin > 4000) spin -= 4000;
    G.uTime.value = fs.t; G.uOrbT.value = orbT;

    // ---- the mass ----
    // It swells through the build and holds, swollen, through the breath.
    const tide = sparse ? 0.12 * Math.sin(fs.t * 0.22) : 0;
    const Rs = 1 + 0.42 * ten + 0.1 * F.half * F.peak + 0.035 * kick - 0.04 * N.kickAnticipate * live + 0.25 * tide + (sparse ? 0.12 : 0) + 0.05 * L.subRms;
    G.uRs.value = Rs;
    G.uVoid.value = quiet;

    // ---- the return's wave ----
    const ageS = F.dropAge < 600 ? F.dropAge * sps : 99;
    const shockA = ageS < 12 ? Math.exp(-ageS * 0.62) * Math.min(1, 0.4 + 0.6 * F.peak + F.dropImpact) : 0;
    const shockR = 2 + ageS * 24;
    G.uShock.value = shockA; G.uShockR.value = shockR;

    // ---- the ring ----
    const din = 2.95 * Rs;
    let width = (2.6 + 2.4 * fs.dyn + 1.4 * Math.min(third, 1) + 2.6 * F.peak + 4.5 * F.dropImpact + 1.5 * X.swell + 2.2 * X.runaway + 0.5 * chord) * (sparse ? 0.45 : 1) * (space ? 1.25 : 1);
    width *= (1 - 0.7 * inb) * (1 - 0.985 * breath) * (1 - 0.9 * quiet) * (1 + 0.5 * washed) * (1 - 0.35 * sb) * (1 - 0.45 * ten);
    G.uDin.value = din;
    HU.uDout.value = din + Math.max(0.03, width);
    HU.uDisc.value = (0.5 + 0.45 * fs.dyn + 0.7 * ten + 1.0 * F.dropImpact + 0.35 * F.peak + 0.25 * X.swell + 0.3 * X.runaway + 0.15 * kick) * (1 - breath) * (1 - 0.97 * quiet) * (1 - 0.5 * inb) * (1 - 0.5 * washed) * (1 - 0.4 * sb) * (1 - 0.3 * X.ghostThrow) * (sparse ? 0.8 : 1);
    HU.uHot.value = 1 + 1.6 * ten + 0.6 * F.dropImpact;
    HU.uHair.value = (0.45 + 0.4 * fs.dyn + 0.9 * ten + 0.6 * F.dropImpact + 0.3 * kick + 0.5 * X.springStrike) * (1 - 0.72 * breath * (1 - fake)) * (1 - 0.55 * quiet) * (1 - 0.3 * sb + 0.12 * sb * Math.sin(fs.t * 2.2));
    HU.uSpin.value = spin;
    HU.uVoice.value = Math.max(X.micPresence, X.newsPresence, V.voice * 0.5);
    HU.uSmear.value = Math.min(1, X.smear + 0.7 * washed + 0.5 * X.cloudFreeze);
    HU.uCrack.value = fake * (0.45 + 2.5 * F.dropImpact);
    HU.uBrake.value = X.tapeBrake;
    // Wobble and reese: the ring and the plate undulate, locked to the beat.
    const wobAmt = ((wobbly ? 0.75 : 0.07) + 0.9 * D.reese) * (0.35 + 0.65 * Math.max(N.bassHold, F.peak * 0.5)) * live * (1 - breath) * (1 - quiet) * (1 - 0.7 * inb);
    G.uWob.value = wobAmt * (0.55 + 0.45 * Math.abs(Math.sin(fs.stepF * Math.PI / 8)));
    G.uWobM.value = wobbly ? 3 : 2;
    G.uWobPh.value = (fs.stepF % 256) * Math.PI / 2;
    G.uEcho.value = X.echoThrow * (space ? 1.5 : 1);
    G.uEchoR.value = X.echoThrow > 0.001 ? 3 + X.echoAge * sps * 22 : -99;
    G.uEchoGap.value = 3 * sps * 22;
    G.uGhost.value = X.ghostThrow; G.uFreeze.value = X.cloudFreeze; G.uHat.value = hat; G.uChord.value = chord;

    // ---- the sheet ----
    G.uDepth.value = (0.8 + 0.22 * N.bassHold * live + 0.3 * L.subRms + 0.75 * ten + 0.25 * F.half * F.peak + tide * 1.6 + (sparse ? 0.3 : 0)) * (1 - 0.4 * inb) * (1 - 0.3 * quiet);
    G.uPull.value = ten + 0.25 * washed;
    G.uLean.value = N.bassSlideLean * live + (red ? 0 : 0.25 * X.springRing);
    G.uSpring.value = red ? X.springStrike * 0.4 : X.springRing * 1.4;
    G.uKick.value = kick;
    G.uRimLift.value = X.sweep + 0.35 * washed;
    G.uFacet.value = 0;
    G.uWash.value = washed;
    SU.uLat.value = (arcy ? 1.8 : 1.5) * (0.4 + 0.6 * fs.dyn + 0.5 * F.peak + 0.5 * F.dropImpact + 1.2 * ten) * (1 - 0.78 * inb) * (1 - 0.6 * breath) * (1 - 0.75 * washed) * (1 - 0.45 * sb) * (sparse ? 0.6 : 1) * (1 + 0.5 * X.runaway);
    // Grime is sharper by being tighter, brighter and quicker, never by corners.
    SU.uRings.value = sparse ? 9 : arcy ? 24 : 15; SU.uMers.value = sparse ? 12 : arcy ? 32 : 24;
    SU.uBandW.value = arcy ? 0.1 : sparse ? 0.2 : 0.16;
    SU.uFlow.value = (arcy ? 0.9 : sparse ? 0.12 : 0.3) * (1 + 1.5 * ten);
    SU.uDiag.value = 0;
    SU.uTaut.value = ten; SU.uApproach.value = F.breakdownApproach;
    SU.uKickR.value = kick > 0.02 ? 2.5 + Math.min(16, -1.1 * Math.log(Math.min(1, N.kickImpact + 1e-4))) * sps * 34 : -99;
    SU.uPan.value = X.echoPan; SU.uTail.value = space ? 1 : 0.2 + 0.8 * X.runaway;
    SU.uSiren.value = V.siren; SU.uSirenA.value = fs.t * 1.5;
    const beatAge = fs.beatPhase * 4 * sps;
    SU.uPerc.value = V.perc * Math.exp(-beatAge * 2.5); SU.uPercR.value = 11 + beatAge * 14;
    SU.uDrone.value = V.drone; SU.uChop.value = X.spaceChop;
    SU.uCrack.value = fake * (0.5 + 2 * F.dropImpact);
    SU.uVoice.value = Math.max(X.micPresence, X.newsPresence);

    // ---- the sand ----
    // The bass's note chooses the figure; a new note and the sand walks.
    modeMix += (N.bassPitch - modeMix) * (1 - Math.exp(-dt * 5));
    const ph = modeMix * Math.PI * 0.5 + F.chordIndex * 0.35;
    NU.uModeA.value = Math.cos(ph); NU.uModeB.value = Math.sin(ph);
    NU.uK1.value = 6 + Math.round(third) ; NU.uK2.value = 10 + F.chordIndex % 3;
    NU.uSettle.value = Math.max(0, 1 - 0.75 * X.springStrike - washed - 0.5 * shockA) * (arcy ? 1.04 : 1);
    NU.uSand.value = (0.3 + 0.35 * fs.dyn + 0.25 * F.peak + 0.5 * ten + 0.5 * X.cloudFreeze + 0.5 * washed) * (sparse ? 0.55 : 1) * (1 - 0.35 * inb) * (1 - 0.3 * sb);
    NU.uSandLift.value = washed * (1 - 0.5 * quiet) + 0.04 * X.cloudFreeze;
    NU.uShockLift.value = shockA;

    // ---- the cage, and the stars ----
    const D0 = (portrait ? 40 : 26) * (sparse ? 1.22 : 1) * (space ? 1.12 : 1);
    CU.uCage.value = ((space ? 0.1 : sparse ? 0.02 : 0.05) + 0.04 * F.peak + 0.02 * chord + 0.03 * X.ghostThrow + 0.05 * ten) * (1 - 0.6 * inb) * (1 - breath) * (1 - quiet) * (1 - 0.6 * washed);
    CU.uLit.value = 1;
    CU.uCageN.value = space ? 14 : 10;
    CU.uHaze.value = (space ? 1.8 : sparse ? 0.6 : 1) * (0.5 + 0.5 * fs.dyn + 0.6 * F.peak + 0.8 * F.dropImpact + 0.8 * washed) * (1 - 0.6 * breath) * (1 - 0.4 * inb);
    CU.uStars.value = (space ? 0.2 : sparse ? 0.035 : 0.09) * (0.6 + 0.4 * Math.min(third, 1));
    CU.uKeep.value = 1 - 0.5 * breath;
    CU.uApproach.value = F.breakdownApproach;
    CU.uShockA.value = shockA;

    // ---- the bodies, and the arcs ----
    OU.uNode.value = (0.35 + 0.4 * fs.dyn + 0.5 * chord + 0.5 * F.peak) * (1 - 0.6 * inb) * (1 - 0.8 * breath) * (1 - 0.6 * washed) * (sparse ? 0.5 : 1);
    OU.uTwin.value = split ? 1 : 0;
    arcHold = Math.max(snare, arcHold * Math.exp(-dt * fs.speed / 0.22));
    hookHold = Math.max(N.chordBloom * live, hookHold * Math.exp(-dt * fs.speed / 0.3));
    const metal = D.metal * N.chordBloom * live;
    AU.uArc.value = Math.min(1.4, arcHold * (arcy ? 1.4 : 0.9) + metal + 0.6 * X.runaway + (arcy ? 0.35 * hat : 0) + fake * 3 * F.dropImpact + 0.8 * X.springStrike + X.brakeSnap * 0.6 + 0.6 * shockA * (ageS < 0.4 ? 1 : 0)) * (1 - quiet) * (1 - breath * (1 - fake));
    AU.uArcSeed.value = Math.floor(fs.stepF / (arcy ? 2 : 4)) % 4096 + 0.5;
    AU.uArcDens.value = Math.min(1, (arcy ? 0.42 : sparse ? 0.1 : 0.22) + 0.12 * F.peak + 0.3 * X.runaway + 0.2 * metal) * (fake ? 0.15 : 1);
    AU.uHook.value = split ? Math.min(1.3, hookHold * 1.4) * (1 - quiet) * (1 - breath) : 0;
    AU.uJag.value = split ? 0.8 : 1;
    arcs.visible = AU.uArc.value > 0.003 || AU.uHook.value > 0.003;

    // ---- the visitors ----
    const P = G.uPrimary.value, A = G.uAccent.value;
    let m = ribs[0], lv = V.melodica;
    m.visible = lv > 0.004; if (m.visible) { m.material.uniforms.uLevel.value = lv; m.material.uniforms.uColor.value.copy(A).lerp(P, 0.25); }
    m = ribs[1]; lv = V.sigh * 0.5;
    m.visible = lv > 0.004; if (m.visible) { m.material.uniforms.uLevel.value = lv; m.material.uniforms.uColor.value.copy(P).lerp(col.tmp.setRGB(0.7, 0.72, 0.8), 0.5); }
    m = ribs[2]; lv = V.voice;
    m.visible = lv > 0.004; if (m.visible) { m.material.uniforms.uLevel.value = lv; m.material.uniforms.uColor.value.setRGB(1, 0.78, 0.5).lerp(P, 0.2); }
    jet.visible = V.horn > 0.004;
    if (jet.visible) { JU.uLevel.value = V.horn * (0.75 + 0.25 * Math.sin(fs.t * 1.7)) * (1 - quiet); JU.uColor.value.copy(A).lerp(P, 0.35); }

    // ---- the air ----
    const fog = (0.006 + 0.016 * (sig.fog === undefined ? 0.5 : sig.fog)) / scale;
    G.uFog.value = fog * (1 + 0.8 * X.recede + 0.5 * washed + 0.5 * inb - 0.35 * F.dropImpact - 0.2 * F.peak + 0.1 * Math.sin(fs.t * 0.4) * sb);

    // ---- the camera ----
    // The build is a dolly zoom on the hole, down toward the ring's plane;
    // the breakdown climbs to look into the well; the return drops wide
    // and low across the plate.
    const fovBase = portrait ? 64 : 50;
    const fovBuild = fovBase - (fovBase - (portrait ? 40 : 27)) * ten * (red ? 0.3 : 1);
    const dolly = Math.tan(fovBase * Math.PI / 360) / Math.tan(fovBuild * Math.PI / 360);
    const open = Math.max(F.dropImpact, 0.35 * F.peak);
    const fov = fovBuild + (red ? 2 : 13) * F.dropImpact + 2.5 * F.peak * (red ? 0 : 1) - 3 * F.half * F.peak + 5 * X.tapeBrake * (red ? 0.3 : 1);
    if (Math.abs(cam.fov - fov) > 0.001) { cam.fov = fov; cam.updateProjectionMatrix(); }
    G.uPxS.value = 2 * Math.tan(fov * Math.PI / 360) / Math.max(200, viewH);
    G.uPx.value = Math.max(1, viewH / 720);
    az += dt * fs.speed * pace * (red ? 0.012 : 0.035) * (1 + 0.8 * F.peak) * (sparse ? 0.6 : 1);
    if (az > 6.2831853) az -= 6.2831853;
    const sway = red ? 0 : 1;
    const el0 = portrait ? 0.42 : 0.23;
    const el = el0 + 0.34 * inb - 0.1 * ten - 0.09 * open - 0.05 * F.half * F.peak + 0.22 * quiet + 0.03 * sway * Math.sin(fs.t * 0.19) + 0.08 * washed;
    const dist = D0 * dolly * (1 + 0.16 * inb + 0.5 * X.recede + 0.45 * quiet + 0.12 * washed + 0.1 * sb) - (red ? 1 : 4.5) * open - sway * 0.25 * kick + sway * 0.2 * N.kickAnticipate * live;
    const ce = Math.cos(el), cx = Math.sin(az) * ce * dist, cy = Math.sin(el) * dist, cz = Math.cos(az) * ce * dist;
    cam.position.set(cx, cy, cz);
    const ly = (portrait ? -3.2 : -1.6) * (1 - 0.8 * ten) - 5 * X.tapeBrake * (red ? 0.3 : 1) - 1.5 * inb;
    cam.lookAt(0, ly, 0);
    if (!red) cam.rotateZ(0.4 * smooth(F.flip) + 0.02 * Math.sin(fs.t * 0.13) + 0.05 * N.bassSlideLean * live + 0.05 * X.springRing);
    cam.updateMatrixWorld();
    HU.uCamR.value.setFromMatrixColumn(cam.matrixWorld, 0); HU.uCamU.value.setFromMatrixColumn(cam.matrixWorld, 1);
    const size = 2 * (HU.uDout.value + 2.2);
    hole.quaternion.copy(cam.quaternion); hole.scale.set(size, size, 1);
    if (jet.visible) jet.rotation.y = Math.atan2(cx, cz);
    CU.uThetaE.value = 3.3 * Rs / Math.max(8, Math.sqrt(cx * cx + cy * cy + cz * cz));
    CU.uShockTh.value = Math.atan2(shockR, dist);
  }

  function dispose() {
    for (const x of owned) x.dispose();
    owned.length = 0; ribs.length = 0;
  }

  return { group, init, applySignature, update, resize, dispose };
}

export default { id: 'gravity_well', name: 'Gravity Well', genre: 'Dubstep and grime', create };
