// World 02, Zion Orbital: the reference world. A glide down the axis of a
// fog-drowned megastructure: two ranks of slate monoliths, light pouring
// through the slits between them, trusses overhead, and one doorway of
// warm light far ahead that every cue is staged against.
//
// Who owns what when cues coincide (VISUALIZER_SPEC.md, 10.1): the
// airlock, then the return, then the build own the camera; the approach
// and the breakdown own the architecture; throws, strikes, chords and
// visitors stay on surfaces.
//
// Everything is placed from the riddim's seed and an object's own index.
// Nothing is allocated in update().
import * as THREE from '../three.js';

const LEN = 520, NEAR = 100, FLOOR = -6, DOOR = 140;
const COMMON = `
#define LEN ${LEN}.0
#define NEAR ${NEAR}.0
#define FLOOR ${FLOOR}.0
#define DOOR ${DOOR}.0
uniform float uTravel, uHalf, uTime, uFog, uDoorGlow, uVoid, uGhost, uMist;
uniform vec3 uBg, uPrimary, uAccent;
// How far a fragment is toward a silhouette: there it takes the air's
// colour, so one tower does not end on another with an edge.
float gEdge = 0.0;
float zOf(float slot){ return NEAR - mod(slot + uTravel, LEN); }
float hash1(vec3 p){ p = fract(p * 0.3183099 + 0.1); p *= 17.0; return fract(p.x * p.y * p.z * (p.x + p.y + p.z)); }
// The air: the room's colour, warmer toward the doorway.
vec3 fogged(vec3 col, vec3 w, float amount){
  vec3 v = w - cameraPosition; float dist = length(v);
  float f = 1.0 - exp(-dist * uFog * amount);
  f = max(f, gEdge);
  f = max(f, smoothstep(FLOOR - 8.0, FLOOR - 70.0, w.y) * 0.9);
  float toDoor = pow(max(dot(v / dist, normalize(vec3(0.0, 2.0, -DOOR) - cameraPosition)), 0.0), 6.0);
  float drift = 0.5 + 0.5 * sin(w.z * 0.013 + uTime * 0.21 + sin(w.y * 0.03 + uTime * 0.13) * 1.5);
  vec3 hue = mix(uPrimary, uAccent, smoothstep(0.2, 0.8, drift));
  vec3 air = uBg * (1.0 - 0.85 * uVoid) + uPrimary * (0.011 * toDoor * uDoorGlow + 0.012 * uGhost) + hue * 0.010 * (1.0 - uVoid) * (0.5 + uDoorGlow * 0.5);
  return mix(col, air, f);
}`;

const MONO_V = COMMON + `
attribute vec3 iPos; attribute vec3 iSize; attribute vec4 iRnd;
uniform float uOpen, uHeave, uTilt, uDissolve, uPart, uLift, uSpring;
varying vec3 vW, vN, vL, vS; varying vec4 vRnd;
void main(){
  float z = zOf(iPos.y);
  float ahead = max(0.0, -z);
  float open = uOpen * smoothstep(30.0, 170.0, ahead);
  // Setbacks: the shaft steps in twice on its way up, and the shoulders
  // between are the chamfers.
  float l = position.y + 0.5;
  float prof = 1.0 - 0.16 * smoothstep(0.50, 0.52, l - iRnd.x * 0.12) - 0.20 * smoothstep(0.70, 0.72, l - iRnd.w * 0.1) - 0.3 * smoothstep(0.90, 0.93, l) * step(0.5, iRnd.z);
  vec3 p = position * iSize;
  p.xz *= prof;
  float a = uTilt * (iRnd.x - 0.5) * 0.55, ca = cos(a), sa = sin(a);
  p.xy = mat2(ca, sa, -sa, ca) * p.xy;
  vec3 n = normal; n.xy = mat2(ca, sa, -sa, ca) * n.xy;
  float x = iPos.x * (uHalf + iPos.z + iSize.x * 0.5 + open * 18.0 + uPart * (0.6 + iRnd.z) + uDissolve * iRnd.x * 26.0);
  float y = FLOOR - 60.0 + iSize.y * 0.5
    + uHeave * sin(z * 0.05 + iRnd.y * 6.283 + uTime * 0.7) * (0.5 + iRnd.z)
    + uLift * (1.0 + 4.0 * iRnd.w) + uDissolve * iRnd.y * 34.0;
  vec3 w = vec3(x + p.x, y + p.y, z + p.z);
  w.x += uSpring * 0.3 * sin(w.y * 0.55 + iRnd.x * 6.283);
  vW = w; vN = n; vL = position; vRnd = iRnd; vS = iSize;
  gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.0);
}`;
const MONO_F = COMMON + `
uniform float uKick, uPulse, uPulseD, uEchoGap, uPan, uDrop, uDropD, uChord, uHollow, uDissolve, uSlit, uTension, uRunaway;
varying vec3 vW, vN, vL, vS; varying vec4 vRnd;
float aaLine(float x, float w){ float d = fwidth(x) + 1e-5; return 1.0 - smoothstep(w, w + d * 1.5, abs(x)); }
void main(){
  vec3 e = abs(vL) * 2.0;
  float edge = max(max(min(e.x, e.y), min(e.y, e.z)), min(e.x, e.z));
  if (uHollow > 0.5 && edge < 0.9 && vRnd.y > 0.35) discard;
  // The wash takes the tower a cell at a time, and each cell goes dark
  // over a little while before it goes: a thing that is there one frame
  // and gone the next is a flicker, whatever drew it.
  float gone = uDissolve > 0.0 ? smoothstep(-0.12, 0.0, uDissolve * 0.92 - hash1(floor(vW * 5.0))) : 0.0;
  if (gone >= 1.0) discard;
  vec3 n = normalize(vN), v = normalize(cameraPosition - vW);
  float dist = length(vW - cameraPosition), depth = -vW.z;
  float inner = max(-n.x * sign(vW.x), 0.0);
  // Wet slate, ribbed.
  // Cast in lifts: a joint every few metres, recessed panels between,
  // and the formwork's faint vertical grain. All of it fades with distance.
  vec3 q = vL * vS;
  float across = abs(n.x) > 0.5 ? q.z : q.x;
  float near = smoothstep(260.0, 40.0, dist);
  float jointY = 0.0, jointX = 0.0;
  float panel = smoothstep(0.1, 0.5, abs(fract(vW.y / 19.0 + vRnd.y) - 0.5));
  float grain = 0.92 + 0.08 * sin(across * 9.0 + vRnd.y * 40.0) * near;
  float rib = 1.0 - (0.55 * max(jointY, jointX) + 0.18 * panel) * near;
  vec3 base = vec3(0.030, 0.034, 0.040) * (0.55 + 0.6 * vRnd.z) * rib * grain;
  vec3 col = base * (uBg * 10.0 + 0.18) * (0.6 + 0.4 * smoothstep(FLOOR, FLOOR + 60.0, vW.y));
  // The light behind the ranks wraps a little round each one's outer edges.
  float back = smoothstep(0.55, 1.0, e.z) * inner + max(n.z, 0.0) * 0.35 * smoothstep(0.5, 1.0, e.x);
  col += uPrimary * back * 0.05 * uSlit;
  // The doorway lights what faces it, and grazes the inner faces.
  vec3 toDoor = normalize(vec3(0.0, 4.0, -DOOR) - vW);
  float fall = 1.0 / (1.0 + pow(max(0.0, DOOR - depth) * 0.02, 2.0));
  float lam = max(dot(n, toDoor), 0.0);
  col += base * uPrimary * lam * uDoorGlow * 60.0 * fall;
  // The slits' own light along the inner faces, brighter low down.
  col += base * mix(uPrimary, uAccent, 0.25) * inner * uSlit * 2.2 * smoothstep(FLOOR + 70.0, FLOOR, vW.y) * smoothstep(300.0, 60.0, dist);
  float fres = pow(1.0 - max(dot(n, v), 0.0), 4.0);
  col += uPrimary * fres * inner * 0.05 * uDoorGlow * fall;
  // The edges: the architecture's own thin light.
  // The rounded corners catch the light as soft strips, not drawn lines.
  float corner = smoothstep(0.80, 0.93, min(e.x, e.z));
  float ew = fwidth(edge) * 1.5 + 0.004;
  // No drawn edges: a soft rim where the surface turns away from the eye.
  float rimV = 1.0 - abs(dot(n, v));
  float line = rimV * rimV * (1.0 - rimV) * 0.9 * smoothstep(420.0, 120.0, dist);
  col += mix(uAccent, uPrimary, 0.5 + 0.5 * sin(vW.y * 0.04 + uTime * 0.27 + vRnd.x * 6.0)) * line * (0.10 + 0.45 * uKick + 0.25 * uChord + 0.35 * uTension) * (0.4 + 0.6 * vRnd.x);
  // A slit of light down an inner face, where this monolith has one.
  float sx = (across / max(vS.x, vS.z)) - (vRnd.x - 0.5) * 0.5;
  float slit = inner * exp(-sx * sx * 5.0) * 0.5 * step(0.4, vRnd.y) * (0.6 + 0.4 * sin(vW.y * 0.09 + uTime * 0.4 + vRnd.w * 6.0));
  // Windows: a few lit cells, high up.
  vec2 cell = vec2(across / 2.1 + vRnd.y * 3.0, vW.y / 5.5 + vRnd.w);
  float lit = step(0.9, hash1(vec3(floor(cell), vRnd.x * 91.0))) * step(0.55, vRnd.w) * step(FLOOR + 14.0, vW.y) * smoothstep(0.3, 0.08, fwidth(cell.x));
  vec2 cf = abs(fract(cell) - 0.5);
  float win = lit * exp(-dot(cf, cf) * 14.0);
  float side = 0.5 + 0.5 * sign(vW.x) * uPan;
  float pd = depth - uPulseD;
  float pulse = (exp(-pd * pd / 90.0) + 0.6 * exp(-(pd + uEchoGap) * (pd + uEchoGap) / 90.0) + 0.35 * exp(-(pd + 2.0 * uEchoGap) * (pd + 2.0 * uEchoGap) / 90.0)) * uPulse * (1.0 - abs(uPan) + abs(uPan) * 2.0 * side);
  col += mix(uPrimary, uAccent, step(0.6, vRnd.z)) * slit * (0.8 * uSlit + 1.2 * uChord + 0.8 * uRunaway);
  col += uAccent * pulse * (2.2 * slit + 0.35 * inner + 0.5 * line + 1.5 * win);
  col += mix(uAccent, uPrimary, 0.5) * win * (0.12 + 0.5 * uChord + 0.3 * uKick) * uSlit;
  // The return: a sheet of light down the whole corridor.
  float sheet = exp(-pow((vW.y - (FLOOR + 7.0)) / 1.3, 2.0)) * smoothstep(uDropD, uDropD - 40.0, DOOR - depth) * uDrop;
  col += uPrimary * sheet * (4.0 * inner + 0.6);
  col *= 1.0 - 0.75 * uGhost * smoothstep(90.0, 10.0, dist);
  // No line where a tower meets the floor: its foot goes into a low
  // mist that is the floor's own colour there.
  gEdge = smoothstep(0.45, 0.97, rimV) * 0.92;
  float mist = smoothstep(FLOOR + 16.0, FLOOR + 0.5, vW.y) * uMist;
  vec3 ground = vec3(0.004, 0.0045, 0.0055) + uBg * 0.12;
  gl_FragColor = vec4(fogged(mix(col, ground, mist), vW, 1.0) * (1.0 - gone), 1.0);
}`;

const FLOOR_V = COMMON + `varying vec3 vW; void main(){ vW = (modelMatrix * vec4(position, 1.0)).xyz; gl_Position = projectionMatrix * viewMatrix * vec4(vW, 1.0); }`;
const FLOOR_F = COMMON + `
uniform float uFloor, uKick, uDrop, uDropD, uRing, uRingR, uDrone, uVoice, uSub;
varying vec3 vW;
void main(){
  float depth = -vW.z, fromDoor = DOOR - depth;
  vec3 col = vec3(0.004, 0.0045, 0.0055) + uBg * 0.12;
  vec2 g = vec2(vW.x, vW.z - uTravel) / 6.5, f = abs(fract(g) - 0.5);
  float sw = max(fwidth(g.x), fwidth(g.y));
  float seam = smoothstep(0.5 - 0.012 - sw, 0.5 - 0.004, max(f.x, f.y)) * smoothstep(0.35, 0.05, sw);
  seam = 0.0;
  float pool = 0.5 + 0.5 * sin(vW.x * 0.11 + uTime * 0.17 + sin((vW.z - uTravel) * 0.05) * 2.0) * sin((vW.z - uTravel) * 0.07 - uTime * 0.11);
  col += mix(uPrimary, uAccent, smoothstep(0.3, 0.7, pool)) * (0.012 + 0.05 * uKick) * pool * (1.0 - uVoid);
  // The doorway on a wet floor: a streak that widens toward the eye.
  float ripple = 0.75 + 0.25 * sin(vW.z * 0.9 - uTravel * 0.9 + sin(vW.x * 0.7) * 2.0);
  float w = 1.1 + max(0.0, fromDoor) * 0.035;
  float streak = exp(-vW.x * vW.x / (w * w)) / (1.0 + max(0.0, fromDoor) * 0.012) * step(0.0, fromDoor);
  col += uPrimary * streak * ripple * uDoorGlow * (0.55 + 1.2 * uVoice);
  // The slits of the two ranks, lying along the floor's edges.
  float rank = exp(-pow((abs(vW.x) - uHalf) / 2.2, 2.0));
  col += uPrimary * rank * 0.0 * (1.0 - uVoid) * (0.7 + 0.3 * sin(vW.z * 0.48 - uTravel * 0.48));
  // Rings: the drum that visits, and the sub's own slow swell.
  float r = length(vW.xz - vec2(0.0, -46.0));
  col += uAccent * exp(-pow((r - uRingR) / 1.1, 2.0)) * uRing * 0.9;
  col += uPrimary * exp(-r * r / 900.0) * (0.10 * uDrone + 0.05 * uSub);
  float front = exp(-pow((fromDoor - uDropD) / 9.0, 2.0)) + 0.25 * smoothstep(uDropD, uDropD - 60.0, fromDoor);
  col += uPrimary * front * uDrop * 1.6 * exp(-abs(vW.x) / (uHalf * 0.9));
  col *= 1.0 - 0.7 * uGhost * smoothstep(90.0, 10.0, length(vW - cameraPosition));
  gl_FragColor = vec4(fogged(col, vW, 1.0), uFloor);
}`;

// Behind each rank, the light the slits are cut out of.
const GLOW_V = COMMON + `attribute float side; varying vec3 vW;
void main(){ vW = vec3(side * (uHalf + 30.0), position.y, position.z); gl_Position = projectionMatrix * viewMatrix * vec4(vW, 1.0); }`;
const GLOW_F = COMMON + `
uniform float uSide, uApproach, uBreath, uChord, uSwell;
varying vec3 vW;
void main(){
  float depth = -vW.z;
  float zz = vW.z - uTravel;
  float band = (0.45 + 0.55 * pow(0.5 + 0.5 * sin(zz * 0.17 + sin(zz * 0.05) * 2.0), 2.0)) * (0.6 + 0.4 * sin(zz * 0.023 + 1.7));
  float up = smoothstep(FLOOR - 30.0, FLOOR + 6.0, vW.y) * smoothstep(110.0, 8.0, vW.y);
  // Eight bars out, the far passages go dark first.
  float far = 1.0 - uApproach * smoothstep(40.0, 210.0, depth);
  vec3 col = mix(uPrimary, uAccent, 0.5 + 0.5 * sin(zz * 0.013 + uTime * 0.25 + vW.y * 0.02)) * band * up * far * uSide * (1.0 + 0.8 * uChord + uSwell) * (1.0 - 0.6 * uBreath);
  col *= 0.34 * exp(-length(vW - cameraPosition) * uFog * 1.1);
  gl_FragColor = vec4(col * (1.0 - uVoid) + uPrimary * uGhost * 0.12 * up, 1.0);
}`;

const SHAFT_V = COMMON + `
attribute vec4 iA; attribute vec4 iB;
uniform float uConverge;
varying vec2 vUv; varying float vMix, vRnd; varying vec3 vP;
void main(){
  float z = zOf(iA.y);
  vec3 o = vec3(iA.x * (uHalf + 4.0), iA.z, z);
  vec3 dir = normalize(vec3(-iA.x * cos(iA.w), -sin(iA.w), 0.5 * (iB.z - 0.5)));
  vec3 tgt = normalize(vec3(0.0, FLOOR + 14.0, -DOOR) - o);
  dir = normalize(mix(dir, tgt, uConverge * step(0.0, -z - 4.0)));
  vec3 toCam = normalize(cameraPosition - o);
  vec3 sd = normalize(cross(dir, toCam));
  float u = position.y + 0.5;
  vec3 w = o + dir * u * iB.x * (1.0 + 1.6 * uConverge) + sd * position.x * iB.y * (1.0 + u * 1.8);
  vUv = vec2(position.x * 2.0, u); vMix = iB.w; vRnd = iB.z;
  vP = w;
  gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.0);
}`;
const SHAFT_F = COMMON + `
uniform float uShaft, uChop, uBreath;
varying vec2 vUv; varying float vMix, vRnd; varying vec3 vP;
void main(){
  float dist = length(vP - cameraPosition);
  float vFade = exp(-dist * uFog * 0.5) * smoothstep(30.0, 110.0, dist);
  float across = max(0.0, (exp(-vUv.x * vUv.x * 4.0) - 0.0183) / 0.9817);
  float a = across * smoothstep(0.0, 0.3, vUv.y) * smoothstep(1.0, 0.45, vUv.y) * 0.3;
  a *= 0.8 + 0.2 * sin(vUv.y * 24.0 + uTime * 0.6 + vRnd * 40.0);
  float gate = 1.0 - uChop * step(0.5, fract(vRnd * 7.0 + 0.25));
  vec3 col = mix(uPrimary, uAccent, 0.5 + 0.5 * sin(vMix * 6.283 + uTime * 0.3)) * a * vFade * uShaft * gate * (1.0 - 0.6 * uBreath) * (1.0 - uVoid);
  gl_FragColor = vec4(col, 1.0);
}`;

const DOOR_V = `uniform float uDoorW; varying vec2 vUv; void main(){ vUv = uv; vec3 p = position; p.x *= uDoorW; gl_Position = projectionMatrix * modelViewMatrix * vec4(p, 1.0); }`;
const DOOR_F = `precision highp float; uniform vec3 uPrimary, uAccent; uniform float uDoorGlow, uDoorW, uBehind, uTime; varying vec2 vUv;
void main(){
  vec2 c = vUv - 0.5;
  float x = c.x * uDoorW;
  float dw = fwidth(x) * 1.5;
  float core = exp(-x * x / 0.05) * 0.7 + exp(-x * x / 0.2) * 0.25 + dw * 0.0;
  float body = smoothstep(0.5, 0.0, length(c * vec2(1.0, 1.0)) ) * smoothstep(0.5, 0.2, abs(c.x));
  float vert = smoothstep(0.5, 0.15, abs(c.y));
  // What is behind the doorway, seen when it opens: a far colonnade of light.
  float cols = 0.7 + 0.3 * sin(x * 9.0 + uTime * 0.6) * sin(c.y * 7.0 - uTime * 0.4);
  float floorLine = exp(-pow((c.y + 0.32) / 0.09, 2.0)) * 0.5;
  vec3 col = mix(uPrimary, vec3(1.0, 0.96, 0.9), 0.55) * core * vert * 7.0;
  col += (uPrimary * (cols * vert * 2.4) + uAccent * floorLine * 1.5) * body * uBehind;
  gl_FragColor = vec4(col * uDoorGlow, 1.0);
}`;
const HALO_F = `precision highp float; uniform vec3 uPrimary; uniform float uHalo, uVoice, uTime; varying vec2 vUv;
void main(){
  vec2 c = (vUv - 0.5) * 2.0; c.x *= 1.25;
  float r = length(c);
  float g = exp(-r * r * 9.0) * 0.4 + exp(-r * 3.2) * 0.07;
  // A voice: rings that walk outward from the doorway.
  g += uVoice * 0.12 * exp(-r * 2.0) * (0.5 + 0.5 * sin(r * 34.0 - uTime * 2.4));
  gl_FragColor = vec4(uPrimary * g * uHalo * smoothstep(1.0, 0.7, r), 1.0);
}`;
const PLAIN_V = `varying vec2 vUv; void main(){ vUv = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }`;

const RING_V = COMMON + `varying vec3 vW, vN; void main(){ vW = (modelMatrix * vec4(position, 1.0)).xyz; vN = normalize(mat3(modelMatrix) * normal); gl_Position = projectionMatrix * viewMatrix * vec4(vW, 1.0); }`;
const RING_F = COMMON + `
uniform float uKick, uPulse, uPulseD, uEchoGap, uRingGlow, uTension;
varying vec3 vW, vN;
void main(){
  vec3 n = normalize(vN), v = normalize(cameraPosition - vW);
  float depth = -vW.z, pd = depth - uPulseD;
  vec3 col = vec3(0.02, 0.022, 0.026);
  vec3 toDoor = normalize(vec3(0.0, 4.0, -DOOR) - vW);
  col += uPrimary * max(dot(n, toDoor), 0.0) * uDoorGlow * 0.5 / (1.0 + pow(max(0.0, DOOR - depth) * 0.02, 2.0));
  float fr0 = 1.0 - abs(dot(n, v));
  gEdge = smoothstep(0.45, 0.97, fr0) * 0.92;
  float fres = fr0 * (1.0 - fr0) * 2.0;
  float pulse = (exp(-pd * pd / 90.0) + 0.6 * exp(-(pd + uEchoGap) * (pd + uEchoGap) / 90.0)) * uPulse;
  col += mix(uAccent, uPrimary, 0.5 + 0.5 * sin(vW.z * 0.02 + uTime * 0.3)) * (fres * (0.16 + 0.3 * uKick + 0.4 * uTension) + uRingGlow * 0.5 + pulse * 1.6);
  gl_FragColor = vec4(fogged(col, vW, 1.0), 1.0);
}`;

const DUST_V = COMMON + `
attribute float aRnd; uniform float uPx; varying float vA;
void main(){
  vec3 w = vec3(position.x, position.y + sin(uTime * 0.21 + aRnd * 40.0) * 0.8, zOf(position.z * 1.0 + aRnd * 3.0));
  vec4 mv = viewMatrix * vec4(w, 1.0);
  float dist = -mv.z;
  vA = exp(-dist * uFog * 0.6) * smoothstep(1.0, 8.0, dist) * (0.35 + 0.65 * aRnd);
  gl_PointSize = clamp(uPx * (0.5 + aRnd) * 90.0 / max(dist, 1.0), 1.0, uPx * 5.0);
  gl_Position = projectionMatrix * mv;
}`;
const DUST_F = `precision highp float; uniform vec3 uPrimary; uniform float uDust; varying float vA;
void main(){ vec2 c = gl_PointCoord - 0.5; float a = smoothstep(0.5, 0.1, length(c)); gl_FragColor = vec4((uPrimary * 0.7 + 0.12) * a * vA * uDust, 1.0); }`;

// A visitor's light: a ribbon that comes up the corridor from far off.
const RIB_V = COMMON + `
uniform float uLevel, uY, uAmp, uWide, uPhase;
varying vec2 vUv; varying float vFade;
void main(){
  float u = uv.x;
  float away = (1.0 - smoothstep(0.0, 0.4, uLevel)) * 150.0;
  float z = mix(-14.0, -128.0, u) - away;
  float t = uTime * 0.9 + uPhase;
  float y = uY + sin(u * 8.0 + t * 1.3) * 1.7 * uAmp + sin(u * 21.0 - t * 2.1) * 0.35 * uAmp;
  float x = sin(u * 5.0 + t * 0.7) * 3.2 * uAmp;
  vec3 w = vec3(x, y + (uv.y - 0.5) * uWide * (0.5 + 0.5 * sin(u * 13.0 + t)), z);
  vUv = uv;
  vFade = exp(-length(w - cameraPosition) * uFog * 0.5);
  gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.0);
}`;
const RIB_F = `precision highp float; uniform vec3 uColor; uniform float uLevel; varying vec2 vUv; varying float vFade;
void main(){
  float a = smoothstep(0.5, 0.0, abs(vUv.y - 0.5)) * smoothstep(0.0, 0.12, vUv.x) * smoothstep(1.0, 0.7, vUv.x);
  gl_FragColor = vec4(uColor * a * a * uLevel * vFade * 1.6, 1.0);
}`;
// Sconces along the walls: the horn, and the siren's sweep.
const SCONCE_V = COMMON + `
attribute vec3 iPos; varying float vGlow; varying vec2 vUv;
uniform float uHorn, uSiren;
void main(){
  float z = zOf(iPos.y);
  vec3 w = vec3(iPos.x * (uHalf - 0.6) + position.x * 0.5, FLOOR + 9.0 + position.y * 14.0, z + position.z * 0.5);
  float sweep = 0.5 + 0.5 * sin(uTime * 3.0 - z * 0.06 + iPos.x);
  vGlow = (uHorn * (0.6 + 0.4 * sin(uTime * 1.7 + iPos.z * 6.0)) + uSiren * sweep * sweep) * exp(-length(w - cameraPosition) * uFog * 0.5);
  vUv = uv;
  gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.0);
}`;
const SCONCE_F = `precision highp float; uniform vec3 uColor; varying float vGlow; varying vec2 vUv;
void main(){ gl_FragColor = vec4(uColor * vGlow * 3.0 * smoothstep(0.5, 0.2, abs(vUv.y - 0.5)), 1.0); }`;

// A tower's blank: a square column with rounded corners, in rows up its
// height so that the setbacks have somewhere to bend, and a cap.
function column(rows, r, per) {
  const ring = [], n = 4 * (per + 1), pos = [], nor = [], idx = [];
  for (let c = 0; c < 4; c++) {
    const cx = (c === 0 || c === 3 ? 1 : -1) * (0.5 - r), cz = (c < 2 ? 1 : -1) * (0.5 - r);
    for (let k = 0; k <= per; k++) { const a = (c + k / per) * Math.PI / 2; ring.push([cx + r * Math.cos(a), cz + r * Math.sin(a), Math.cos(a), Math.sin(a)]); }
  }
  for (let j = 0; j <= rows; j++) for (let i = 0; i < n; i++) { pos.push(ring[i][0], j / rows - 0.5, ring[i][1]); nor.push(ring[i][2], 0, ring[i][3]); }
  for (let j = 0; j < rows; j++) for (let i = 0; i < n; i++) { const a = j * n + i, b = j * n + (i + 1) % n, c = a + n, d = b + n; idx.push(a, c, b, b, c, d); }
  const top = pos.length / 3;
  pos.push(0, 0.5, 0); nor.push(0, 1, 0);
  for (let i = 0; i < n; i++) { pos.push(ring[i][0], 0.5, ring[i][1]); nor.push(0, 1, 0); }
  for (let i = 0; i < n; i++) idx.push(top, top + 1 + (i + 1) % n, top + 1 + i);
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.BufferAttribute(new Float32Array(pos), 3));
  g.setAttribute('normal', new THREE.BufferAttribute(new Float32Array(nor), 3));
  g.setIndex(idx);
  return g;
}
const rnd = (seed, i, k) => { const x = Math.sin(i * 127.1 + k * 311.7 + (seed % 9973) * 0.731) * 43758.5453; return x - Math.floor(x); };

function create() {
  const group = new THREE.Group();
  const owned = [];   // every geometry and material, for dispose()
  const keep = x => { owned.push(x); return x; };
  const col = { bg: new THREE.Color(), pri: new THREE.Color(), acc: new THREE.Color(), bgT: new THREE.Color(), priT: new THREE.Color(), accT: new THREE.Color(), tmp: new THREE.Color(), tmp2: new THREE.Color() };
  // One set of numbers for every shader in the world.
  const G = {
    uTravel: { value: 0 }, uHalf: { value: 10 }, uTime: { value: 0 }, uMist: { value: 1 }, uFog: { value: 0.008 }, uDoorGlow: { value: 1 }, uVoid: { value: 0 }, uGhost: { value: 0 },
    uBg: { value: new THREE.Color() }, uPrimary: { value: new THREE.Color() }, uAccent: { value: new THREE.Color() },
    uKick: { value: 0 }, uPulse: { value: 0 }, uPulseD: { value: -999 }, uEchoGap: { value: 30 }, uPan: { value: 0 },
    uDrop: { value: 0 }, uDropD: { value: 0 }, uChord: { value: 0 }, uTension: { value: 0 }, uBreath: { value: 0 },
  };
  const U = extra => Object.assign({}, G, extra);
  let sig = null, cam = null, ctx = null, rings = [], ribs = [], gate = [], bridges = [], fovBase = 58, travel = 0, ringSpin = 0, first = true;
  let mono, floor, glow, shafts, door, halo, dust, sconces;

  function init(c) {
    ctx = c; cam = c.camera;
    const seed = c.seed || 1, budget = c.tier.budget;
    fovBase = c.aspect < 1 ? 72 : 58;

    // ---- the two ranks of monoliths ----
    const n = Math.max(56, Math.round(160 * budget / 2) * 2), per = n / 2, spacing = LEN / per;
    const box = keep(new THREE.BoxGeometry(1, 1, 1));
    const tower = keep(column(40, 0.36, c.tier.budget > 0.5 ? 7 : 5));
    const g = keep(new THREE.InstancedBufferGeometry());
        const iPos = new Float32Array(n * 3), iSize = new Float32Array(n * 3), iRnd = new Float32Array(n * 4);
    for (let i = 0; i < n; i++) {
      const slot = i >> 1, sd = i & 1 ? 1 : -1;
      const deep = rnd(seed, i, 5) < 0.22;                    // some stand back, and are vast
      iPos[i * 3] = sd; iPos[i * 3 + 1] = slot * spacing + rnd(seed, i, 1) * spacing * 0.3; iPos[i * 3 + 2] = deep ? 6 + rnd(seed, i, 2) * 10 : rnd(seed, i, 2) * 2.2;
      iSize[i * 3] = (deep ? 7 : 2.6) + rnd(seed, i, 3) * 4.5; iSize[i * 3 + 1] = (deep ? 170 : 96) + rnd(seed, i, 4) * 70; iSize[i * 3 + 2] = spacing * (0.42 + 0.36 * rnd(seed, i, 6));
      for (let k = 0; k < 4; k++) iRnd[i * 4 + k] = rnd(seed, i, 10 + k);
    }
    // Three in ten are round: silos among the slabs.
    const isRound = i => rnd(seed, i, 7) < 0.55;
    const pack = (geo, blank, want) => {
      const ids = []; for (let i = 0; i < n; i++) if (isRound(i) === want) ids.push(i);
      const a = new Float32Array(ids.length * 3), b = new Float32Array(ids.length * 3), c4 = new Float32Array(ids.length * 4);
      ids.forEach((i, j) => {
        a.set(iPos.subarray(i * 3, i * 3 + 3), j * 3); b.set(iSize.subarray(i * 3, i * 3 + 3), j * 3); c4.set(iRnd.subarray(i * 4, i * 4 + 4), j * 4);
        if (want) { const d = Math.min(9, Math.max(b[j * 3], b[j * 3 + 2])) ; b[j * 3] = d; b[j * 3 + 2] = d; }
      });
      geo.index = blank.index; geo.setAttribute('position', blank.attributes.position); geo.setAttribute('normal', blank.attributes.normal);
      geo.setAttribute('iPos', new THREE.InstancedBufferAttribute(a, 3));
      geo.setAttribute('iSize', new THREE.InstancedBufferAttribute(b, 3));
      geo.setAttribute('iRnd', new THREE.InstancedBufferAttribute(c4, 4));
      geo.instanceCount = ids.length;
      return geo;
    };
    pack(g, tower, false);
    const silo = keep(column(40, 0.5, c.tier.budget > 0.5 ? 8 : 5));
    const g2 = pack(keep(new THREE.InstancedBufferGeometry()), silo, true);
    mono = new THREE.Mesh(g, keep(new THREE.ShaderMaterial({
      vertexShader: MONO_V, fragmentShader: MONO_F,
      side: THREE.DoubleSide,
      uniforms: U({ uOpen: { value: 0 }, uHeave: { value: 0 }, uTilt: { value: 0 }, uDissolve: { value: 0 }, uPart: { value: 0 }, uLift: { value: 0 }, uSpring: { value: 0 }, uHollow: { value: 0 }, uSlit: { value: 1 }, uRunaway: { value: 0 } }),
    })));
    mono.frustumCulled = false; group.add(mono);
    const round = new THREE.Mesh(g2, mono.material); round.frustumCulled = false; group.add(round);

    // ---- the light behind the ranks ----
    const gg = keep(new THREE.BufferGeometry());
    const y0 = FLOOR - 70, y1 = 150, z0 = NEAR, z1 = NEAR - LEN;
    gg.setAttribute('position', new THREE.BufferAttribute(new Float32Array([0, y0, z0, 0, y0, z1, 0, y1, z1, 0, y1, z0, 0, y0, z0, 0, y0, z1, 0, y1, z1, 0, y1, z0]), 3));
    gg.setAttribute('side', new THREE.BufferAttribute(new Float32Array([-1, -1, -1, -1, 1, 1, 1, 1]), 1));
    gg.setIndex([0, 1, 2, 0, 2, 3, 4, 6, 5, 4, 7, 6]);
    glow = new THREE.Mesh(gg, keep(new THREE.ShaderMaterial({ vertexShader: GLOW_V, fragmentShader: GLOW_F, uniforms: U({ uSide: { value: 0.5 }, uApproach: { value: 0 }, uSwell: { value: 0 } }), side: THREE.DoubleSide })));
    glow.frustumCulled = false; glow.renderOrder = -2; group.add(glow);

    // ---- the floor ----
    const fg = keep(new THREE.PlaneGeometry(900, LEN + 200));
    floor = new THREE.Mesh(fg, keep(new THREE.ShaderMaterial({
      vertexShader: FLOOR_V, fragmentShader: FLOOR_F, transparent: true,
      uniforms: U({ uFloor: { value: 1 }, uRing: { value: 0 }, uRingR: { value: 0 }, uDrone: { value: 0 }, uVoice: { value: 0 }, uSub: { value: 0 } }),
    })));
    floor.rotation.x = -Math.PI / 2; floor.position.set(0, FLOOR, NEAR - LEN / 2 - 50); floor.renderOrder = 2; group.add(floor);

    // ---- the doorway, and the glow of the air around it ----
    const add = { blending: THREE.AdditiveBlending, depthWrite: false, transparent: true };
    door = new THREE.Mesh(keep(new THREE.PlaneGeometry(9, 60)), keep(new THREE.ShaderMaterial({ vertexShader: DOOR_V, fragmentShader: DOOR_F, uniforms: { uPrimary: G.uPrimary, uAccent: G.uAccent, uDoorGlow: G.uDoorGlow, uTime: G.uTime, uDoorW: { value: 1 }, uBehind: { value: 0 } }, ...add })));
    door.position.set(0, FLOOR + 30, -DOOR); door.renderOrder = 3; group.add(door);
    halo = new THREE.Mesh(keep(new THREE.PlaneGeometry(300, 240)), keep(new THREE.ShaderMaterial({ vertexShader: PLAIN_V, fragmentShader: HALO_F, uniforms: { uPrimary: G.uPrimary, uTime: G.uTime, uHalo: { value: 1 }, uVoice: { value: 0 } }, ...add, depthTest: false })));
    halo.position.set(0, FLOOR + 22, -DOOR - 2); halo.renderOrder = 4; group.add(halo);

    // ---- the shafts through the slits ----
    const ns = Math.max(8, Math.round(22 * budget));
    const sg = keep(new THREE.InstancedBufferGeometry());
    const quad = keep(new THREE.PlaneGeometry(1, 1));
    sg.index = quad.index; sg.setAttribute('position', quad.attributes.position);
    const iA = new Float32Array(ns * 4), iB = new Float32Array(ns * 4);
    for (let i = 0; i < ns; i++) {
      iA[i * 4] = i & 1 ? 1 : -1; iA[i * 4 + 1] = (i + rnd(seed, i, 31) * 0.7) * LEN / ns; iA[i * 4 + 2] = 26 + rnd(seed, i, 32) * 44; iA[i * 4 + 3] = 0.55 + rnd(seed, i, 33) * 0.6;
      iB[i * 4] = 46 + rnd(seed, i, 34) * 50; iB[i * 4 + 1] = 6 + rnd(seed, i, 35) * 9; iB[i * 4 + 2] = rnd(seed, i, 36); iB[i * 4 + 3] = rnd(seed, i, 37);
    }
    sg.setAttribute('iA', new THREE.InstancedBufferAttribute(iA, 4)); sg.setAttribute('iB', new THREE.InstancedBufferAttribute(iB, 4));
    sg.instanceCount = ns;
    shafts = new THREE.Mesh(sg, keep(new THREE.ShaderMaterial({ vertexShader: SHAFT_V, fragmentShader: SHAFT_F, uniforms: U({ uConverge: { value: 0 }, uShaft: { value: 0.5 }, uChop: { value: 0 } }), ...add, side: THREE.DoubleSide })));
    shafts.frustumCulled = false; shafts.renderOrder = 5; group.add(shafts);

    // ---- trusses overhead ----
    const rg = keep(new THREE.TorusGeometry(1, 0.07, 14, 128));
    const rm = keep(new THREE.ShaderMaterial({ vertexShader: RING_V, fragmentShader: RING_F, uniforms: U({ uRingGlow: { value: 0 } }) }));
    for (let i = 0; i < 4; i++) { const m = new THREE.Mesh(rg, rm); m.frustumCulled = false; m.userData.slot = i * LEN / 4 + 17; m.userData.r = rnd(seed, i, 50); group.add(m); rings.push(m); }

    // ---- the gate the doorway stands in, and bridges between the ranks ----
    const arch = keep(new THREE.TorusGeometry(1, 0.13, 14, 64, Math.PI));
    const pylon = keep(new THREE.CylinderGeometry(0.5, 0.5, 1, 28, 1, true));
    for (let i = 0; i < 2; i++) { const m = new THREE.Mesh(pylon, rm); m.position.set(i ? 8.5 : -8.5, FLOOR + 40, -DOOR - 1); m.scale.set(4.5, 100, 4.5); m.frustumCulled = false; group.add(m); gate.push(m); }
    { const m = new THREE.Mesh(arch, rm); m.position.set(0, FLOOR + 62, -DOOR - 1); m.scale.set(8.5, 14, 26); m.frustumCulled = false; group.add(m); gate.push(m); }
    const nb = Math.max(4, Math.round(10 * budget));
    for (let i = 0; i < nb; i++) { const m = new THREE.Mesh(arch, rm); m.userData.arch = true; m.frustumCulled = false; m.userData.slot = (i + rnd(seed, i, 81) * 0.6) * LEN / nb; m.userData.y = FLOOR + 22 + rnd(seed, i, 82) * 52; m.userData.t = 0.5 + rnd(seed, i, 83) * 1.4; group.add(m); bridges.push(m); }

    // ---- dust ----
    const nd = Math.max(300, Math.round(1200 * budget));
    const dg = keep(new THREE.BufferGeometry());
    const dp = new Float32Array(nd * 3), dr = new Float32Array(nd);
    for (let i = 0; i < nd; i++) { dp[i * 3] = (rnd(seed, i, 61) - 0.5) * 90; dp[i * 3 + 1] = FLOOR + rnd(seed, i, 62) * 70; dp[i * 3 + 2] = rnd(seed, i, 63) * LEN; dr[i] = rnd(seed, i, 64); }
    dg.setAttribute('position', new THREE.BufferAttribute(dp, 3)); dg.setAttribute('aRnd', new THREE.BufferAttribute(dr, 1));
    dust = new THREE.Points(dg, keep(new THREE.ShaderMaterial({ vertexShader: DUST_V, fragmentShader: DUST_F, uniforms: U({ uPx: { value: 1 }, uDust: { value: 0.5 } }), ...add })));
    dust.frustumCulled = false; dust.renderOrder = 6; group.add(dust);

    // ---- the visitors' lights ----
    const ribG = keep(new THREE.PlaneGeometry(1, 1, 96, 1));
    const rib = (y, amp, wide, phase) => {
      const m = new THREE.Mesh(ribG, keep(new THREE.ShaderMaterial({ vertexShader: RIB_V, fragmentShader: RIB_F, uniforms: U({ uLevel: { value: 0 }, uY: { value: y }, uAmp: { value: amp }, uWide: { value: wide }, uPhase: { value: phase }, uColor: { value: new THREE.Color() } }), ...add, side: THREE.DoubleSide })));
      m.frustumCulled = false; m.renderOrder = 7; m.visible = false; group.add(m); ribs.push(m); return m;
    };
    rib(FLOOR + 6, 1, 0.9, 0);      // melodica
    rib(FLOOR + 15, 1.6, 5, 2.1);   // sigh
    rib(FLOOR + 9, 0.5, 2.2, 4.4);  // the voice as an instrument
    const scg = keep(new THREE.InstancedBufferGeometry());
    scg.index = box.index; scg.setAttribute('position', box.attributes.position); scg.setAttribute('uv', box.attributes.uv);
    const sp = new Float32Array(14 * 3);
    for (let i = 0; i < 14; i++) { sp[i * 3] = i & 1 ? 1 : -1; sp[i * 3 + 1] = (i >> 1) * LEN / 7 + 9; sp[i * 3 + 2] = rnd(seed, i, 71); }
    scg.setAttribute('iPos', new THREE.InstancedBufferAttribute(sp, 3)); scg.instanceCount = 14;
    sconces = new THREE.Mesh(scg, keep(new THREE.ShaderMaterial({ vertexShader: SCONCE_V, fragmentShader: SCONCE_F, uniforms: U({ uHorn: { value: 0 }, uSiren: { value: 0 }, uColor: { value: new THREE.Color() } }), ...add })));
    sconces.frustumCulled = false; sconces.renderOrder = 7; sconces.visible = false; group.add(sconces);

    applySignature(c.signature);
  }

  function applySignature(s) {
    sig = s || { bg: '#040708', primary: '#34b878', accent: '#e39a34', fog: 0.5, pace: 1, scale: 1, twist: '' };
    col.bgT.set(sig.bg); col.priT.set(sig.primary); col.accT.set(sig.accent);
    if (sig.mixWith) { col.bgT.lerp(col.tmp.set(sig.mixWith.bg), sig.mix); col.priT.lerp(col.tmp.set(sig.mixWith.primary), sig.mix); col.accT.lerp(col.tmp.set(sig.mixWith.accent), sig.mix); }
    if (first) { col.bg.copy(col.bgT); col.pri.copy(col.priT); col.acc.copy(col.accT); first = false; }
  }

  function resize(w, h) { fovBase = w / h < 1 ? 72 : 58; if (dust) dust.material.uniforms.uPx.value = Math.max(1, h / 700); }

  function update(fs, dt) {
    const F = fs.future, X = fs.fx, N = fs.notes, L = fs.live, V = F.visitors, tw = sig.twist, red = ctx.reduced;
    const k = 1 - Math.exp(-dt / 0.9);
    col.bg.lerp(col.bgT, k); col.pri.lerp(col.priT, k); col.acc.lerp(col.accT, k);
    // The key turns the light a little, before the change lands. Phrygian
    // is cooler and redder, a major key brighter.
    const hue = (F.harmonicHue + (F.chordIndex % 3 - 1) * 4) / 360;
    G.uBg.value.copy(col.bg);
    G.uPrimary.value.copy(col.pri).offsetHSL(hue, 0, 0.03 * F.major);
    G.uAccent.value.copy(col.acc).offsetHSL(hue * 0.6, 0, 0);
    const still = fs.standby, quiet = Math.max(F.airlockVoid, 0);
    const third = fs.thirdF, scale = sig.scale || 1;
    const M = mono.material.uniforms;

    // ---- the glide ----
    const pace = 9 * (sig.pace || 1) * (1 + 0.5 * F.peak + 1.2 * F.dropImpact + 0.6 * F.buildTension) * (1 - 0.5 * F.inBreakdown);
    travel += dt * fs.speed * pace;
    if (travel > LEN * 64) travel -= LEN * 64;
    G.uTravel.value = travel; G.uTime.value = fs.t;

    // ---- the architecture ----
    // Tight bulkhead, then a cathedral, then an abyss; the breakdown
    // opens it, the build closes it on the doorway.
    const half = (8.5 + 6.5 * Math.min(third, 1) + 9 * Math.max(third - 1, 0)) * scale * (tw === 'tunnel' ? 0.8 : 1);
    G.uHalf.value = half * (1 + 0.45 * F.inBreakdown * (1 - F.buildTension) - 0.22 * F.buildTension + 0.12 * X.recede) - 0.25 * N.kickAnticipate + 0.5 * N.kickImpact;
    M.uOpen.value = F.breakdownApproach;
    M.uHeave.value = (tw === 'heave' ? 1.4 : 0.45) * (0.3 + L.subRms + 0.5 * N.bassHold) * (1 - still);
    M.uTilt.value = tw === 'tilt' ? 1 : tw === 'symmetry' || tw === 'bauhaus' ? 0 : 0.12;
    M.uHollow.value = tw === 'hollow' ? 1 : 0;
    M.uDissolve.value = 0.85 * Math.max(0, (F.washDissolve - 0.4) / 0.6);
    M.uPart.value = 0.5 * N.bassHold + 0.8 * N.bassSlideLean * 0;
    M.uLift.value = 2.5 * X.sweep;
    M.uSpring.value = red ? 0 : X.springRing;
    M.uSlit.value = (0.35 + 0.65 * fs.dyn) * (1 - 0.7 * F.preDropBreath) * (1 - quiet) + 0.5 * N.hatShimmer * 0.3;
    M.uRunaway.value = X.runaway;
    G.uKick.value = N.kickImpact * (1 - 0.5 * F.half);
    G.uChord.value = N.chordBloom * (tw === 'bauhaus' ? 1.6 : 0.8) + 0.6 * F.chordTurn;
    G.uTension.value = F.buildTension;
    G.uBreath.value = F.preDropBreath;
    G.uVoid.value = quiet;
    G.uGhost.value = X.ghostThrow;

    // ---- the air ----
    const fog = (0.0035 + 0.0105 * (sig.fog === undefined ? 0.5 : sig.fog)) / Math.sqrt(scale);
    G.uFog.value = fog * (1 + 0.5 * Math.max(third - 1, 0) + 0.7 * X.recede + 0.35 * F.washDissolve + 0.1 * Math.sin(fs.t * 0.4) * still - 0.25 * F.dropImpact) * (1 + 0.3 * F.preDropBreath);

    // ---- light ----
    // The doorway: it gathers through the build, holds its breath, and
    // opens on the return to show what is behind it. A fakeout opens a
    // crack and keeps the rest.
    const doorGlow = (0.55 + 0.25 * fs.dyn + 0.9 * F.buildTension + 1.6 * F.dropImpact + 0.5 * F.peak + 0.25 * X.swell + 0.2 * L.strip.chamber) * (1 - 0.55 * F.preDropBreath * (1 - F.fakeHold)) * (1 - 0.97 * quiet) * (1 - 0.3 * F.inBreakdown * (1 - F.buildTension)) * (1 - 0.5 * F.washDissolve);
    G.uDoorGlow.value = doorGlow * (1 - 0.35 * still) * (1 + 0.3 * X.micPresence + 0.3 * X.newsPresence);
    const open = Math.max(F.dropImpact, 0.55 * F.peak);
    door.material.uniforms.uDoorW.value = Math.max(0.03, (1 + 6.5 * smooth(open) + 0.35 * F.fakeHold - 0.55 * F.buildTension * (1 - F.fakeHold)) * (1 - quiet));
    door.material.uniforms.uBehind.value = smooth(open);
    halo.material.uniforms.uHalo.value = doorGlow * (0.55 + 0.6 * F.buildTension + 0.5 * X.ghostThrow + 0.3 * X.runaway);
    halo.material.uniforms.uVoice.value = Math.max(X.micPresence, X.newsPresence);
    const gl = glow.material.uniforms;
    gl.uSide.value = (0.5 + 0.9 * fs.dyn + 0.5 * F.peak + 0.3 * X.ghostThrow) * (1 - 0.75 * F.inBreakdown * (1 - 0.6 * F.buildTension)) * (1 - 0.6 * F.washDissolve) * (1 - 0.3 * still);
    gl.uApproach.value = F.breakdownApproach; gl.uSwell.value = X.swell;
    const S = shafts.material.uniforms;
    S.uConverge.value = smooth(F.buildTension) * 0.8;
    S.uShaft.value = (0.22 + 0.3 * fs.dyn + 0.5 * F.buildTension + 0.6 * F.peak + 0.25 * L.wetness) * (1 - 0.5 * F.inBreakdown * (1 - F.buildTension)) * (tw === 'bauhaus' ? 0.6 : 1);
    S.uChop.value = X.spaceChop;

    // ---- things that travel ----
    // A throw: light that runs away down the corridor, and its echoes.
    const sps = fs.stepSec;
    G.uPulse.value = X.echoThrow * (tw === 'arches' ? 1.5 : 1);
    G.uPulseD.value = X.echoThrow > 0.001 ? X.echoAge * sps * 70 : -999;
    G.uEchoGap.value = 3 * sps * 70;
    G.uPan.value = X.echoPan;
    G.uDrop.value = Math.min(1.5, F.dropImpact * 1.6);
    G.uDropD.value = F.dropAge < 400 ? F.dropAge * sps * 150 : 9999;

    // ---- the floor ----
    const fl = floor.material.uniforms;
    fl.uFloor.value = 1 - 0.92 * F.inBreakdown * (1 - F.buildTension * 0.5) - 0.6 * X.sweep * (1 - F.inBreakdown);
    G.uMist.value = fl.uFloor.value;
    fl.uDrone.value = V.drone; fl.uVoice.value = Math.max(X.micPresence, X.newsPresence); fl.uSub.value = L.subRms;
    const beatAge = fs.beatPhase * 4 * sps;
    fl.uRing.value = V.perc * Math.exp(-beatAge * 2.5); fl.uRingR.value = 3 + beatAge * 26;

    // ---- overhead ----
    ringSpin += dt * fs.speed * (tw === 'ribs' ? 0.16 : 0.02);
    const rr = rings[0].material.uniforms; rr.uRingGlow.value = (tw === 'arches' ? 0.25 : 0.03) + (tw === 'tunnel' ? 0.3 * fs.dna.tunnel : 0) + 0.25 * F.peak;
    for (let i = 0; i < rings.length; i++) {
      const m = rings[i], z = NEAR - ((m.userData.slot + travel) % LEN + LEN) % LEN;
      const R = (tw === 'tunnel' ? half * 1.25 : half * 1.7 + 10 + m.userData.r * 8) * (1 + 0.04 * N.kickImpact);
      m.position.set(0, tw === 'tunnel' ? FLOOR + half * 0.9 : FLOOR + 4, z);
      m.scale.set(R, R * (tw === 'tunnel' ? 1 : 1.25), R);
      m.rotation.z = ringSpin * (i & 1 ? 1 : -1) + m.userData.r * 6.28;
    }
    for (let i = 0; i < bridges.length; i++) {
      const m = bridges[i], z = NEAR - ((m.userData.slot + travel) % LEN + LEN) % LEN;
      m.position.set(0, m.userData.y + 2.5 * X.sweep, z);
      if (m.userData.arch) { const R = G.uHalf.value + 3; m.scale.set(R, R * (0.35 + 0.5 * m.userData.t), R * 0.6); m.position.y = m.userData.y - 6; }
      else m.scale.set(2 * G.uHalf.value + 14, m.userData.t, m.userData.t * 1.6);
    }
    gate[0].visible = gate[1].visible = gate[2].visible = quiet < 0.98;
    dust.material.uniforms.uDust.value = 0.35 + 0.35 * F.washDissolve + 0.4 * quiet + 0.3 * X.cloudFreeze;

    // ---- the visitors ----
    const show = (m, lv, c, mixc) => { m.visible = lv > 0.004; if (m.visible) { m.material.uniforms.uLevel.value = lv; m.material.uniforms.uColor.value.copy(c).lerp(mixc, 0.3); } };
    show(ribs[0], V.melodica, G.uAccent.value, G.uPrimary.value);
    show(ribs[1], V.sigh * 0.6, G.uPrimary.value, col.tmp2.setRGB(0.7, 0.7, 0.8));
    show(ribs[2], V.voice, col.tmp2.setRGB(1, 0.8, 0.55), G.uPrimary.value);
    const horn = Math.max(V.horn, V.siren);
    sconces.visible = horn > 0.004;
    if (sconces.visible) { const su = sconces.material.uniforms; su.uHorn.value = V.horn; su.uSiren.value = V.siren; su.uColor.value.copy(G.uAccent.value); }

    // ---- the camera ----
    // The build is a dolly zoom: the view narrows and the eye goes back
    // by as much as keeps the doorway the size it was.
    const fovBuild = fovBase - (fovBase - 34) * smooth(F.buildTension) * (red ? 0.3 : 1);
    const back = DOOR * (Math.tan(fovBase * Math.PI / 360) / Math.tan(fovBuild * Math.PI / 360) - 1);
    const fov = fovBuild + (red ? 2 : 15) * F.dropImpact - 3 * F.half * F.peak + 6 * X.tapeBrake;
    if (Math.abs(cam.fov - fov) > 0.001) { cam.fov = fov; cam.updateProjectionMatrix(); }
    const sway = red ? 0 : 1;
    const ex = sway * (Math.sin(fs.t * 0.23) * 1.2 + N.bassSlideLean * 0.8);
    const ey = 1.0 + sway * Math.sin(fs.t * 0.31) * 0.5 + 5 * F.inBreakdown * (1 - F.buildTension) - 2.2 * F.half * F.peak + 0.25 * N.kickAnticipate - 0.4 * N.kickImpact * sway + 6 * quiet;
    cam.position.set(ex, ey, back + 22 * X.recede + 10 * quiet);
    cam.lookAt(ex * 0.3, FLOOR + 16 - 16 * X.tapeBrake + 6 * F.buildTension, -DOOR);
    if (!red) cam.rotateZ(0.42 * smooth(F.flip) + 0.015 * Math.sin(fs.t * 0.17) + 0.04 * N.bassSlideLean);
  }

  function dispose() {
    for (const x of owned) x.dispose();
    owned.length = 0; rings = []; ribs = []; gate = []; bridges = [];
  }

  return { group, init, applySignature, update, resize, dispose };
}
const smooth = x => { x = x < 0 ? 0 : x > 1 ? 1 : x; return x * x * (3 - 2 * x); };

export default { id: 'zion_orbital', name: 'Zion Orbital', genre: 'Deep dub and dub techno', create };
