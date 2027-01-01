// World 04, Chromatic Pavilion: house and garage. A round modernist
// pavilion standing in black water at midnight, with a sun that never
// quite sets behind it: three concentric rings of slender light-columns,
// two tiers of dichroic glass louvers that pivot inside the first ring,
// a thin roof canopy with an open oculus, and everything doubled in the
// water (the mirror is real geometry, drawn upside down under the floor).
//
// Who owns what when cues coincide (VISUALIZER_SPEC.md, 10.1): the
// airlock, then the return, then the build own the camera; the approach,
// the breakdown and the wash own which columns are alight; the louvers'
// angle belongs to the build, the breath and the return; kicks, chords,
// throws and visitors stay on surfaces.
//
// Everything is placed from the riddim's seed and an object's own index.
// Nothing is allocated in update().
import * as THREE from '../three.js';

const R0 = 26, R1 = 50, R2 = 78, RL = 19, COLH = 24, RIN = 11, ROUT = 31;
const COMMON = `
#define PI 3.14159265
#define R0 ${R0}.0
#define COLH ${COLH}.0
#define RIN ${RIN}.0
#define ROUT ${ROUT}.0
uniform float uTime, uFog, uVoid, uSun, uMirror, uExpand, uSH, uLiftC, uTension, uRiseY, uKick, uSnare, uWaveP, uGhost, uFreeze;
uniform vec3 uBg, uPrimary, uAccent;
// The air: the room's colour, and the glow that lies along the horizon
// under the low sun (which is at -z, for ever).
vec3 air(vec3 d){
  vec2 h = normalize(d.xz + vec2(0.0, -1e-4));
  float az = max(-h.y, 0.0);
  float g = exp(-abs(d.y) * 4.5) * (0.10 + 0.90 * az * az * az);
  return uBg * (1.0 - 0.85 * uVoid) + uPrimary * g * 0.07 * uSun;
}
vec3 fogged(vec3 col, vec3 w, float amount){
  vec3 v = w - cameraPosition; float dist = length(v);
  float f = 1.0 - exp(-dist * uFog * amount);
  return mix(col, air(v / dist), f);
}
// What the water gives back: less of it, and less the deeper it goes.
float mirrorGain(vec3 w){ return uMirror < 0.0 ? 0.9 * exp(w.y * 0.018) : 1.0; }
float a01of(vec2 xz){ return abs(atan(xz.x, -xz.y)) / PI; }
`;

// ---- the sky: the room, the horizon, the sun lying on it ----
const SKY_V = `varying vec3 vDir; void main(){ vDir = position; vec4 p = projectionMatrix * vec4(mat3(viewMatrix) * position * 600.0, 1.0); gl_Position = p; }`;
const SKY_F = COMMON + `
uniform float uStrata;
varying vec3 vDir;
void main(){
  vec3 d = normalize(vDir); float ay = abs(d.y);
  vec2 h = normalize(d.xz + vec2(0.0, -1e-4)); float az = max(-h.y, 0.0);
  float side = atan(d.x, -d.z);
  vec3 col = air(d);
  float core = exp(-ay * ay * 1400.0) * pow(az, 160.0);
  float sdist = length(vec2(side, d.y));
  float disc = 1.0 - smoothstep(0.033, 0.033 + fwidth(sdist) * 1.5, sdist);
  float halo = exp(-ay * 16.0) * pow(az, 14.0);
  float band = exp(-ay * 34.0) * (0.12 + 0.88 * pow(az, 5.0));
  float line = exp(-ay * ay * 52000.0) * (0.25 + 0.75 * az * az);
  // Thin strata of haze above the horizon, each a little out of level.
  float st = 0.5 + 0.5 * sin(ay * 84.0 + sin(side * 2.0 + 0.6) * 1.7 + sin(side * 5.0) * 0.5);
  float strata = st * st * exp(-ay * 8.0) * (0.25 + 0.75 * az * az) * smoothstep(0.0, 0.05, ay);
  col += uPrimary * (core * 0.7 + halo * 0.5 + band * 0.30 + line * 0.55 + strata * uStrata) * uSun;
  col += mix(uPrimary, vec3(1.0, 0.95, 0.88), 0.55) * disc * (2.2 + 1.2 * uSun);
  col += uAccent * exp(-ay * 9.0) * 0.016 * (1.0 - az) * (0.4 + 0.6 * uSun) * (1.0 - uVoid);
  gl_FragColor = vec4(col, 1.0);
}`;

// ---- the columns ----
const COL_V = COMMON + `
attribute vec4 iA; attribute vec4 iRnd;
uniform float uWave, uDim, uOuter1, uOuter2, uBase, uStep, uHat, uSpring, uChop, uSiren, uSirenA, uPulse, uPulseD, uEchoGap, uPan, uSparse;
varying vec3 vW, vN, vL, vNL; varying vec4 vRnd; varying vec4 vLit; varying vec2 vHA;
void main(){
  float ring = iA.y, ang = iA.x, a01 = abs(ang) / PI;
  float rad = iA.z * (1.0 + (uExpand - 1.0) * (ring < 0.5 ? 1.0 : 0.5));
  vec2 rd = vec2(sin(ang), -cos(ang));
  vec3 base = vec3(rd.x * rad, 0.0, rd.y * rad);
  float h = iA.w * uSH;
  float dcam = distance(base.xz, cameraPosition.xz);
  float wd = (0.36 + 0.2 * ring) * smoothstep(13.0, 21.0, dcam);
  if (uSparse > 0.5 && iRnd.w > 0.5) wd = 0.0;
  float y01 = position.y + 0.5;
  float ca = cos(ang), sa = sin(ang);
  vec2 q = mat2(ca, sa, -sa, ca) * (position.xz * wd);
  vec3 w = base + vec3(q.x, y01 * h, q.y);
  w.x += uSpring * 0.22 * sin(y01 * 9.0 + iRnd.x * 6.283) * y01;
  if (uMirror < 0.0) w.x += 0.07 * sin(w.y * 1.1 + uTime * 1.3 + base.z * 0.3) * smoothstep(0.0, 6.0, w.y);
  w.y *= uMirror;
  vec2 nq = mat2(ca, sa, -sa, ca) * normal.xz;
  vN = vec3(nq.x, normal.y * uMirror, nq.y); vNL = normal; vL = position; vRnd = iRnd; vHA = vec2(h, ang); vW = w;
  // Which are alight: the far ones go out first, one column at a time.
  float farK = clamp(dcam / 130.0, 0.0, 1.0);
  float gate = 1.0 - smoothstep(-0.05, 0.0, farK - (1.0 - uDim) * 1.06);
  float lvl = ring < 0.5 ? 1.0 : ring < 1.5 ? uOuter1 : uOuter2;
  gate *= 1.0 - uChop * step(0.5, iRnd.w);
  // The kick: a wave that leaves the far centre and runs round both arms.
  float wp = a01 + ring * 0.07 - uWaveP;
  float wave = exp(-wp * wp / 0.012) + 0.5 * exp(-(wp + 1.0) * (wp + 1.0) / 0.012);
  // A throw: light that runs the other way, and its echoes after it.
  float pd = (1.0 - a01) - uPulseD;
  float side = 0.5 + 0.5 * sign(ang) * uPan;
  float pulse = (exp(-pd * pd / 0.004) + 0.6 * exp(-(pd + uEchoGap) * (pd + uEchoGap) / 0.004) + 0.35 * exp(-(pd + 2.0 * uEchoGap) * (pd + 2.0 * uEchoGap) / 0.004)) * uPulse * (1.0 - abs(uPan) + abs(uPan) * 2.0 * side);
  float siren = pow(0.5 + 0.5 * cos(ang - uSirenA), 14.0) * uSiren;
  float hat = uHat * smoothstep(0.5, 0.9, fract(sin(iRnd.y * 91.7 + uStep * 12.9898) * 43758.5453));
  vLit = vec4(uBase * lvl * gate * (0.7 + 0.3 * iRnd.x), wave * uWave * gate * max(lvl, 0.25), (pulse + siren) * gate, (0.25 + hat * 1.7) * gate * lvl);
  gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.0);
}`;
const COL_F = COMMON + `
uniform float uThin, uCasc, uChordC, uBass, uBassY, uLean, uSweep, uSweepY, uFill, uMech, uChordPick;
varying vec3 vW, vN, vL, vNL; varying vec4 vRnd; varying vec4 vLit; varying vec2 vHA;
void main(){
  vec3 n = normalize(vN), v = normalize(cameraPosition - vW);
  float y01 = vL.y + 0.5, yW = y01 * vHA.x;
  float top = step(0.5, abs(vNL.y));
  float u = abs(vNL.x) > 0.5 ? vL.z : vL.x;
  // A frosted tube in an obsidian frame; thinned to a filament when the
  // room is holding back.
  float core = exp(-u * u * mix(16.0, 260.0, uThin));
  float fil = 1.0 - smoothstep(0.02, 0.02 + fwidth(u) * 1.5, abs(u));
  // The joints between its lengths.
  float seg = mix(8.0, 2.0, uMech);
  float jd = (0.5 - abs(fract(yW / seg) - 0.5)) * seg;
  float joint = smoothstep(0.015, 0.03 + fwidth(yW) * 1.5, jd);
  float env = mix(1.0, 0.62, y01) * (0.7 + 0.3 * joint) * smoothstep(uFill + 0.12, uFill - 0.12, y01);
  // A chord falls down the columns it picks.
  float c = fract(yW * 0.04 + uCasc + vRnd.x * 3.0);
  float pick = smoothstep(0.35, 0.6, fract(vRnd.y * 7.0 + uChordPick * 0.381));
  float casc = smoothstep(0.0, 0.06, c) * smoothstep(0.55, 0.06, c) * pick * uChordC;
  // The bass: one band of light round the whole ring, at the note's height.
  float by = yW - uBassY - uLean * sin(vHA.y);
  float bass = exp(-by * by / 1.6) * uBass;
  float sy = yW - uSweepY;
  float sweep = exp(-sy * sy / 2.5) * uSweep;
  float rise = uTension * smoothstep(uRiseY + 3.0, uRiseY - 3.0, yW);
  float lit = vLit.x * (1.0 - 0.7 * uThin);
  vec3 tube = uPrimary * lit * env * (0.30 + 1.5 * core + 0.8 * fil * uThin) * (1.0 + 1.6 * rise);
  tube += mix(uAccent, vec3(1.0), 0.25) * vLit.y * env * (0.5 + 1.8 * core);
  tube += uAccent * (vLit.z * 2.6 + casc * 3.6 + bass * 1.5 + sweep * 2.0) * (0.35 + core) * step(0.001, vLit.x + vLit.y + vLit.z);
  // The cap: a point of light at the head, where the hats land.
  float cap = smoothstep(0.965, 0.99, y01) * vLit.w;
  tube += mix(uPrimary, uAccent, 0.5) * cap * 1.6;
  tube = mix(tube, vec3(dot(tube, vec3(0.33))) * vec3(0.8, 0.92, 1.1), 0.6 * uFreeze);
  vec3 col = (vec3(0.010, 0.011, 0.013) + uBg * 0.35) * (0.5 + 0.5 * joint);
  col += air(reflect(-v, n)) * pow(1.0 - max(dot(n, v), 0.0), 3.0) * 0.8;
  col += tube * (1.0 - top) + uPrimary * top * lit * 0.6;
  col *= 1.0 - 0.55 * uGhost;
  gl_FragColor = vec4(fogged(col, vW, 1.0) * mirrorGain(vW), 1.0);
}`;

// ---- the louvers: dichroic glass ----
const LOU_V = COMMON + `
attribute vec4 iA; attribute vec4 iRnd;
uniform float uFace, uPhi, uFanT, uYaw, uLWave, uSkip, uTilt, uSag, uCrack, uMicro, uSpread, uFloat, uSparse, uLW, uLH, uSpring;
varying vec3 vW, vN; varying vec2 vUv, vSize; varying vec4 vRnd; varying vec4 vFx;
void main(){
  float ang = iA.x, tier = iA.y, a01 = abs(ang) / PI, sg = ang < 0.0 ? -1.0 : 1.0, td = tier < 0.5 ? 1.0 : -1.0;
  vec2 rd = vec2(sin(ang), -cos(ang));
  float rad = iA.z * uExpand + uSpread * (0.4 + iRnd.x);
  float yc = iA.w * uSH + uFloat * sin(uTime * 0.45 + iRnd.y * 6.283) + uSpread * 0.5 * tier;
  vec3 c = vec3(rd.x * rad, yc, rd.y * rad);
  float wp = a01 - uWaveP + tier * 0.06;
  float wave = exp(-wp * wp / 0.017);
  float g = ang + td * uYaw + uMicro * (uLWave * wave * sg + uSkip * (iRnd.w * 2.0 - 1.0) * td);
  vec2 ng = vec2(sin(g), -cos(g));
  vec2 tc = normalize(cameraPosition.xz - c.xz);
  if (dot(ng, tc) < 0.0) ng = -ng;
  // Facing the eye, edge-on to it, and the fan that opens from the far
  // centre outward on the return.
  float open = smoothstep(a01 * 0.9, a01 * 0.9 + 0.3, uFanT);
  float crack = uCrack * smoothstep(0.2, 0.0, a01);
  float phi = sg * uPhi * (1.0 - open) * (1.0 - 0.42 * crack);
  float cp = cos(phi), sp = sin(phi);
  vec2 nc = mat2(cp, sp, -sp, cp) * tc;
  vec2 nn = normalize(mix(ng, nc, uFace) + vec2(1e-4, 0.0));
  vec2 tg = vec2(-nn.y, nn.x);
  float wd = uLW, ht = uLH * uSH;
  if (uSparse > 0.5 && iRnd.w > 0.5) wd = 0.0;
  vec2 p = position.xy * vec2(wd, ht);
  float lean = uTilt * (iRnd.z - 0.5) * 0.95 + uTilt * 0.08 * sin(uTime * 0.6 + iRnd.x * 6.283);
  float cl = cos(lean), sl = sin(lean);
  p = mat2(cl, sl, -sl, cl) * p;
  float sag = uSag * (0.6 + 0.8 * iRnd.y);
  float cs = cos(sag), ss = sin(sag);
  vec3 w = c + vec3(tg.x, 0.0, tg.y) * p.x + vec3(0.0, 1.0, 0.0) * p.y * cs + vec3(nn.x, 0.0, nn.y) * p.y * ss;
  w.x += uSpring * 0.3 * sin(w.y * 0.7 + iRnd.x * 6.283);
  w.y = max(w.y, 0.05);
  if (uMirror < 0.0) w.x += 0.06 * sin(w.y * 1.1 + uTime * 1.3 + c.z * 0.3) * smoothstep(0.0, 6.0, w.y);
  w.y *= uMirror;
  vN = vec3(nn.x * cs, -ss * uMirror, nn.y * cs);
  vW = w; vUv = uv; vSize = vec2(wd, ht); vRnd = iRnd;
  float flare = exp(-pow((uFanT - a01 * 0.9 - 0.3) * 2.2, 2.0)) * step(uFanT, 4.0);
  vFx = vec4(smoothstep(22.0, 34.0, distance(c.xz, cameraPosition.xz)), flare, wave * uLWave, crack);
  gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.0);
}`;
const LOU_F = COMMON + `
uniform float uGlass, uDissolve, uPrism, uColLevel, uHold, uFlare, uChordL, uFlute;
varying vec3 vW, vN; varying vec2 vUv, vSize; varying vec4 vRnd; varying vec4 vFx;
void main(){
  vec3 n = normalize(vN), v = normalize(cameraPosition - vW);
  if (dot(n, v) < 0.0) n = -n;
  float c = dot(n, v);
  float fres = 0.04 + 0.96 * pow(1.0 - c, 5.0);
  vec3 r = reflect(-v, n);
  // The film: what it gives back and what it lets through are opposite
  // colours, and both turn with the angle.
  float film = c * 1.45 + vRnd.x * 0.4 + vUv.y * 0.14;
  float s = 0.5 + 0.5 * cos(6.2832 * film);
  vec3 back = mix(uPrimary, uAccent, s), thru = mix(uAccent, uPrimary, s);
  vec3 iris = 0.5 + 0.5 * cos(6.2832 * (film * 1.7 + vec3(0.0, 0.33, 0.67)));
  back = mix(back, iris * (0.4 + dot(back, vec3(0.4))), 0.16 + 0.5 * uPrism);
  // What it reflects: the sun, the horizon, the ring of columns.
  vec3 S = normalize(vec3(0.0, 0.05, -1.0));
  float sd = max(dot(r, S), 0.0);
  vec3 spec = vec3(pow(sd, 70.0));
  if (uPrism > 0.0) spec = mix(spec, vec3(pow(max(dot(normalize(r + vec3(0.05, 0.0, 0.0)), S), 0.0), 70.0), spec.g, pow(max(dot(normalize(r - vec3(0.05, 0.0, 0.0)), S), 0.0), 70.0)), uPrism);
  float azr = atan(r.x, -r.z) * 40.0 / 6.2832;
  float cd = abs(fract(azr) - 0.5);
  float cols = (1.0 - smoothstep(0.05, 0.09 + fwidth(azr) * 1.5, cd)) * smoothstep(-0.04, 0.03, r.y) * smoothstep(0.55, 0.15, r.y) * clamp(1.0 - fwidth(azr), 0.0, 1.0);
  float hz = exp(-abs(r.y) * 10.0);
  vec3 refl = uPrimary * (spec * 5.0 * uSun + hz * 0.22 * uSun) + mix(uPrimary, vec3(1.0), 0.3) * cols * 0.55 * uColLevel;
  // Fluted, faintly: the glass has a grain.
  float fa = vUv.x * vSize.x * 9.0;
  float flute = 1.0 + uFlute * 0.22 * cos(fa * 6.2832) * clamp(1.0 - fwidth(fa) * 2.0, 0.0, 1.0);
  float rise = uTension * smoothstep(uRiseY + 2.5, uRiseY - 2.5, abs(vW.y));
  float hold = mix(1.0 - 0.9 * uHold, 1.6, vFx.w);
  // A sheen that slides across the pane as the angle turns, and a bevel.
  float sh = vUv.x + vUv.y * 0.35 - c * 1.3 + vRnd.z * 0.4;
  float sheen = exp(-pow(fract(sh) - 0.5, 2.0) * 40.0);
  float grade = 0.55 + 0.45 * smoothstep(0.0, 1.0, vUv.y) + 0.35 * exp(-vUv.y * 5.0);
  vec3 body = back * (0.05 + 0.34 * c * c + 0.2 * sheen * c) * grade * uGlass * flute * mix(1.0, 0.22 + 3.0 * rise, uTension) * hold;
  body += mix(uAccent, vec3(1.0), 0.3) * vFx.z * (0.25 + 0.5 * sheen) * hold;
  body += thru * 0.05 * uGlass * (1.0 - c) * hold;
  body += mix(back, vec3(1.0, 0.97, 0.92), 0.35) * vFx.y * uFlare * (0.35 + 1.0 * c * c);
  body += uAccent * uChordL * 0.35 * exp(-pow((vUv.y - 0.5) * 3.0, 2.0)) * c;
  vec3 col = body + refl * (0.25 + 0.75 * fres) * hold;
  // The polished edge.
  float d = min(min(vUv.x, 1.0 - vUv.x) * vSize.x, min(vUv.y, 1.0 - vUv.y) * vSize.y);
  float edge = 1.0 - smoothstep(0.035, 0.035 + fwidth(d) * 1.5, d);
  float bev = (1.0 - smoothstep(0.0, 0.02 + fwidth(d) * 1.5, abs(d - 0.22))) * 0.22;
  col += back * bev * uGlass * hold * 0.5;
  col += mix(uAccent, vec3(1.0), 0.3) * edge * (0.16 + 1.6 * uSnare + 0.7 * uTension + 0.5 * uGhost + 0.25 * uKick) * (0.5 + 0.5 * hold);
  // Frozen: the colour drains and a lattice of frost shows.
  if (uFreeze > 0.0) {
    float l1 = (vUv.x * vSize.x + vUv.y * vSize.y * 0.6) * 1.3, l2 = (vUv.x * vSize.x - vUv.y * vSize.y * 0.6) * 1.3;
    float lat = (1.0 - smoothstep(0.0, fwidth(l1) * 1.5 + 0.02, abs(fract(l1) - 0.5))) + (1.0 - smoothstep(0.0, fwidth(l2) * 1.5 + 0.02, abs(fract(l2) - 0.5)));
    col = mix(col, vec3(dot(col, vec3(0.4))) * vec3(0.78, 0.92, 1.12) * 1.3 + vec3(0.5, 0.65, 0.8) * lat * 0.10, uFreeze);
  }
  col *= 1.0 - 0.5 * uGhost * (1.0 - edge);
  // The wash: each pane melts from its head down, in its own time.
  float vis = 1.0 - smoothstep(vRnd.y * 0.7, vRnd.y * 0.7 + 0.3, uDissolve);
  float melt = smoothstep(vUv.y - 0.25, vUv.y, vis * 1.5 - 0.25);
  float a = (0.20 + 0.55 * fres) * vFx.x * melt;
  float f = 1.0 - exp(-length(vW - cameraPosition) * uFog);
  float mg = mirrorGain(vW);
  gl_FragColor = vec4(mix(col, air(-v) * a, f) * vFx.x * melt * mg, a * mg);
}`;

// ---- the water ----
const FLOOR_V = `varying vec3 vW; void main(){ vW = vec3(position.x, 0.0, -position.y); gl_Position = projectionMatrix * viewMatrix * vec4(vW, 1.0); }`;
const FLOOR_F = COMMON + `
uniform float uDrop, uDropR, uSub, uDrone, uVoice, uStrike, uHorn, uCalm, uInlay, uPulse, uPulseD;
uniform vec4 uRings[4];
varying vec3 vW;
void main(){
  vec3 tv = cameraPosition - vW; float dist = length(tv); vec3 v = tv / dist;
  float c = max(v.y, 0.0);
  float fres = 0.02 + 0.98 * pow(1.0 - c, 5.0);
  float r = length(vW.xz), aa = length(fwidth(vW.xz));
  // The swell: two sets of long ripples, faded out before they can shimmer
  // into noise far off.
  float a1 = vW.z * 1.9 + uTime * 0.9 + sin(vW.x * 0.31 + uTime * 0.27) * 1.6;
  float a2 = vW.z * 0.63 - uTime * 0.5 + sin(vW.x * 0.12 - uTime * 0.19) * 2.2;
  float k1 = clamp(1.0 - fwidth(a1) * 0.7, 0.0, 1.0), k2 = clamp(1.0 - fwidth(a2) * 0.7, 0.0, 1.0);
  float rip = (0.5 + 0.5 * sin(a1)) * k1 * 0.6 + (0.5 + 0.5 * sin(a2)) * k2 * 0.4 + 0.5 * (1.0 - 0.6 * k1 - 0.4 * k2);
  rip = mix(rip, 0.5, uCalm);
  float R = (0.70 + 0.28 * fres) * (0.84 + 0.16 * rip);
  vec3 col = vec3(0.0015, 0.0017, 0.002) + uBg * 0.06;
  // The sun's road across the water, broken by the swell.
  float dx = vW.x - cameraPosition.x, ahead = cameraPosition.z - vW.z;
  float wd = 0.5 + max(ahead, 0.0) * 0.028;
  float sp = pow(rip, 3.0) * (0.55 + 0.45 * sin(vW.x * 2.3 + sin(vW.z * 0.8 + uTime) * 2.0) * k1);
  float road = exp(-dx * dx / (wd * wd)) * smoothstep(2.0, 40.0, ahead) * (0.35 + 1.3 * sp);
  col += mix(uPrimary, vec3(1.0, 0.95, 0.88), 0.25) * road * 0.55 * uSun;
  // Under the surface, the pavilion's plan: inlaid rings and spokes.
  float rr = r / uExpand;
  float dr = abs(fract(rr / 6.5) - 0.5) * 6.5;
  float ringL = 1.0 - smoothstep(0.03, 0.03 + aa * 1.5, dr);
  float th = atan(vW.x, -vW.z) * 40.0 / 6.2832;
  float da = abs(fract(th) - 0.5) * (6.2832 / 40.0) * r;
  float spoke = (1.0 - smoothstep(0.02, 0.02 + aa * 1.5, da)) * smoothstep(RIN, RIN + 2.0, rr);
  float plan = max(ringL, spoke) * smoothstep(84.0, 40.0, rr) * clamp(1.0 - aa * 0.8, 0.0, 1.0);
  float wp = a01of(vW.xz) - uWaveP;
  col += uAccent * plan * uInlay * (0.022 + 0.06 * uKick + 0.12 * exp(-wp * wp / 0.012) * uKick + 0.05 * uTension);
  // The return: a wall of water-light leaving the centre, ripples behind it.
  float dd = r - uDropR, dw = 1.4 + uDropR * 0.035;
  float shock = exp(-dd * dd / (dw * dw)) + 0.22 * (0.5 + 0.5 * sin(dd * 0.9)) * smoothstep(-40.0, 0.0, dd) * step(dd, 0.0) * clamp(1.0 - aa * 0.9, 0.0, 1.0);
  col += mix(uPrimary, uAccent, 0.3) * shock * uDrop * 2.2;
  // Rings: the log drum's, the visiting drum's.
  for (int i = 0; i < 4; i++) {
    float q = length(vW.xz - uRings[i].xy) - uRings[i].z;
    float w = 0.35 + uRings[i].z * 0.02 + aa;
    col += uAccent * exp(-q * q / (w * w)) * uRings[i].w * 1.5;
  }
  // A throw crosses the water too.
  float pq = r - uPulseD * 90.0;
  col += uAccent * exp(-pq * pq / 3.0) * uPulse * 0.35 * smoothstep(100.0, 30.0, r);
  // Voices walk outward from the middle; the drone and the sub lie under it.
  float vk = clamp(1.0 - aa * 1.4, 0.0, 1.0);
  col += uPrimary * uVoice * 0.16 * exp(-r * 0.045) * (0.5 + 0.5 * sin(r * 1.4 - uTime * 2.6)) * vk;
  col += uAccent * abs(uStrike) * 0.5 * exp(-r * 0.04) * (0.5 + 0.5 * sin(r * 2.6)) * vk;
  col += uPrimary * exp(-r * r / 520.0) * (0.13 * uDrone * (0.8 + 0.2 * sin(uTime * 0.7)) + 0.05 * uSub);
  float hq = r - 8.0;
  col += uAccent * uHorn * 0.10 * exp(-hq * hq / 9.0);
  col *= 1.0 - 0.4 * uGhost;
  float a = 1.0 - R;
  float f = 1.0 - exp(-dist * uFog);
  gl_FragColor = vec4(mix(col, air(-v), f), mix(a, 1.0, f));
}`;

// ---- the canopy, and the fascia round its edge ----
const CAN_V = COMMON + `varying vec3 vW;
void main(){ vW = vec3(position.x * uExpand, (COLH * uSH + uLiftC) * uMirror, -position.y * uExpand); gl_Position = projectionMatrix * viewMatrix * vec4(vW, 1.0); }`;
const CAN_F = COMMON + `
uniform float uCanopy, uBand, uBandI, uArc, uArcI, uColLevel, uRunaway;
varying vec3 vW;
void main(){
  float r = length(vW.xz) / uExpand, aa = length(fwidth(vW.xz)) / uExpand;
  float th = atan(vW.x, -vW.z);
  vec3 v = normalize(cameraPosition - vW);
  vec3 col = vec3(0.006, 0.0065, 0.008) + uBg * 0.25;
  col += air(reflect(-v, vec3(0.0, -1.0, 0.0))) * pow(1.0 - abs(v.y), 3.0) * 0.5;
  // Coffers: a rib to every column, and rings between.
  float cells = th * 40.0 / 6.2832;
  float da = abs(fract(cells) - 0.5) * (6.2832 / 40.0) * r;
  float rib = 1.0 - smoothstep(0.04, 0.04 + aa * 1.5, da);
  float dr = abs(fract(r / 2.5) - 0.5) * 2.5;
  float ringL = 1.0 - smoothstep(0.03, 0.03 + aa * 1.5, dr);
  float wp = a01of(vW.xz) - uWaveP;
  float wave = exp(-wp * wp / 0.012);
  col += uAccent * max(rib, ringL) * (0.012 + 0.07 * uKick * wave + 0.04 * uTension) * uCanopy * clamp(1.0 - aa * 1.2, 0.0, 1.0);
  // The downlight over each column head.
  float hd = r - R0;
  col += uPrimary * exp(-hd * hd / 2.2) * pow(0.5 + 0.5 * cos(cells * 6.2832 + PI), 6.0) * 0.16 * uColLevel;
  // Bands of light that glide outward across the roof on a chord.
  float bands = 0.0;
  for (int i = 0; i < 3; i++) {
    float ph = fract(uBand + float(i) / 3.0);
    float rb = mix(RIN, ROUT, ph), q = r - rb;
    bands += exp(-q * q / 0.28) * sin(PI * ph);
  }
  col += mix(uPrimary, uAccent, 0.25) * bands * uBandI * 1.5;
  // Arc lights that sweep the ceiling.
  float ar = pow(0.5 + 0.5 * cos(th - uArc), 40.0) + pow(0.5 + 0.5 * cos(th + uArc * 0.7 + 2.0), 40.0);
  col += uAccent * ar * uArcI * (0.6 + 0.4 * sin(r * 2.0)) * 0.9;
  // The rims of the oculus and the eave.
  float rim = 1.0 - smoothstep(0.07, 0.07 + aa * 1.5, min(r - RIN, ROUT - r));
  col += mix(uAccent, uPrimary, 0.5) * rim * (0.35 + 1.2 * uKick * wave + 1.0 * uSnare + 0.8 * uRunaway) * uCanopy;
  col *= 1.0 - 0.5 * uGhost;
  gl_FragColor = vec4(fogged(col, vW, 1.0) * mirrorGain(vW), 1.0);
}`;
const FAS_V = COMMON + `varying vec3 vW; varying vec2 vUv;
void main(){ vW = vec3(position.x * ROUT * uExpand, (COLH * uSH + uLiftC + (position.y + 0.5) * 1.1) * uMirror, position.z * ROUT * uExpand); vUv = uv; gl_Position = projectionMatrix * viewMatrix * vec4(vW, 1.0); }`;
const FAS_F = COMMON + `
uniform float uCanopy, uBandI, uRunaway;
varying vec3 vW; varying vec2 vUv;
void main(){
  float d = abs(vUv.y - 0.5);
  float line = 1.0 - smoothstep(0.10, 0.10 + fwidth(vUv.y) * 1.5, d);
  float wp = a01of(vW.xz) - uWaveP;
  float wave = exp(-wp * wp / 0.012);
  vec3 col = vec3(0.008, 0.009, 0.011) + uBg * 0.3;
  col += mix(uPrimary, uAccent, 0.35) * line * (0.30 + 1.8 * uKick * wave + 0.9 * uSnare + 0.7 * uBandI + 0.8 * uTension + uRunaway) * uCanopy;
  col *= 1.0 - 0.5 * uGhost;
  gl_FragColor = vec4(fogged(col, vW, 1.0) * mirrorGain(vW), 1.0);
}`;

// ---- beams: a crown of them standing in the water at the centre, up
// through the oculus, that opens like a flower on the return ----
const BEAM_V = COMMON + `
attribute vec4 iA;
uniform float uFan, uSway, uBeamLen;
varying vec2 vUv; varying vec3 vB;
void main(){
  float ang = iA.x;
  vec2 rd = vec2(sin(ang), -cos(ang));
  vec3 o = vec3(rd.x * 4.5, 0.0, rd.y * 4.5);
  float fan = uFan * (0.75 + 0.5 * iA.y) + uSway * sin(uTime * 0.55 + iA.w * 6.283);
  float tw = uSway * 0.8 * sin(uTime * 0.37 + iA.y * 6.283);
  vec3 dir = normalize(vec3(rd.x * sin(fan) - rd.y * tw, cos(fan), rd.y * sin(fan) + rd.x * tw));
  float u = position.y + 0.5;
  vec3 mid = o + dir * u * uBeamLen;
  vec3 o2 = o, m2 = mid; o2.y *= uMirror; m2.y *= uMirror; dir.y *= uMirror;
  vec3 sd = normalize(cross(dir, cameraPosition - o2));
  vec3 w = m2 + sd * position.x * (0.7 + u * 7.0);
  vUv = vec2(position.x * 2.0, u);
  float wp = abs(ang) / PI - uWaveP;
  vB = vec3(iA.z, exp(-length(w - cameraPosition) * uFog * 0.4) * (uMirror < 0.0 ? 0.45 : 1.0), exp(-wp * wp / 0.02));
  gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.0);
}`;
const BEAM_F = COMMON + `
uniform float uBeam;
varying vec2 vUv; varying vec3 vB;
void main(){
  float a = exp(-vUv.x * vUv.x * 5.5) * smoothstep(0.0, 0.03, vUv.y) * pow(1.0 - vUv.y, 1.7);
  vec3 col = mix(uPrimary, uAccent, step(0.5, vB.x)) * a * vB.y * uBeam * (0.7 + 0.8 * uKick * vB.z);
  gl_FragColor = vec4(col, 1.0);
}`;

// ---- the visitors' lights ----
// A ribbon that circles inside the ring (the melodica, low; the sigh, a veil high up).
const RIB_V = COMMON + `
uniform float uLevel, uY, uAmp, uWide, uPhase, uR;
varying vec2 vUv; varying float vFade;
void main(){
  float u = uv.x, t = uTime * 0.9 + uPhase;
  float away = 1.0 - smoothstep(0.0, 0.4, uLevel);
  float th = (u - 0.5) * 4.4 + sin(t * 0.21) * 0.8;
  float r = uR + sin(u * 9.0 + t) * uAmp;
  float y = uY * uSH + sin(u * 12.0 - t * 1.3) * uAmp * 0.6 + sin(u * 31.0 + t * 2.1) * uAmp * 0.12 + away * 30.0;
  vec3 w = vec3(sin(th) * r, y + (uv.y - 0.5) * uWide * (0.55 + 0.45 * sin(u * 13.0 + t)), -cos(th) * r);
  vUv = uv; vFade = exp(-length(w - cameraPosition) * uFog * 0.5);
  gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.0);
}`;
const RIB_F = `uniform vec3 uColor; uniform float uLevel; varying vec2 vUv; varying float vFade;
void main(){
  float a = smoothstep(0.5, 0.0, abs(vUv.y - 0.5)) * smoothstep(0.0, 0.15, vUv.x) * smoothstep(1.0, 0.85, vUv.x);
  gl_FragColor = vec4(uColor * a * a * uLevel * vFade * 1.7, 1.0);
}`;
// A halo hung in the oculus: the horn; the siren runs a hot point round it.
const HALO_V = COMMON + `uniform float uHR; varying vec2 vP;
void main(){ vP = position.xy; vec3 w = vec3(position.x * uHR, COLH * uSH + uLiftC - 2.5, -position.y * uHR); gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.0); }`;
const HALO_F = COMMON + `uniform vec3 uColor; uniform float uHorn, uSiren, uSirenA; varying vec2 vP;
void main(){
  float r = length(vP), th = atan(vP.x, vP.y), q = r - 1.0;
  float ring = exp(-q * q / 0.0009) * 2.2 + exp(-q * q / 0.02) * 0.25;
  float breathe = 0.7 + 0.3 * sin(uTime * 1.7 + th * 3.0);
  float hot = pow(0.5 + 0.5 * cos(th - uSirenA), 24.0);
  gl_FragColor = vec4(uColor * ring * (uHorn * breathe + uSiren * (0.25 + 3.0 * hot)), 1.0);
}`;
// A standing form of light on the water at the centre: a voice.
const SPIN_V = COMMON + `varying vec2 vUv;
void main(){
  vec3 rt = normalize(vec3(cameraPosition.z, 0.0, -cameraPosition.x));
  vec3 w = rt * position.x * 7.0 + vec3(0.0, (position.y + 0.5) * 17.0 * uSH, 0.0);
  vUv = vec2(position.x * 2.0, position.y + 0.5);
  gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.0);
}`;
const SPIN_F = COMMON + `uniform vec3 uColor; uniform float uLevel; varying vec2 vUv;
void main(){
  float y = vUv.y, s = sin(PI * y);
  float wd = 0.05 + 0.26 * s * s * (1.0 + 0.25 * sin(y * 19.0 - uTime * 3.1) + 0.15 * sin(y * 43.0 + uTime * 4.3));
  float a = exp(-vUv.x * vUv.x / (wd * wd)) * sqrt(max(s, 0.0)) + 0.12 * exp(-vUv.x * vUv.x * 6.0) * s;
  gl_FragColor = vec4(uColor * a * uLevel * 1.1, 1.0);
}`;

const rnd = (seed, i, k) => { const x = Math.sin(i * 127.1 + k * 311.7 + (seed % 9973) * 0.731) * 43758.5453; return x - Math.floor(x); };
const smooth = x => { x = x < 0 ? 0 : x > 1 ? 1 : x; return x * x * (3 - 2 * x); };
const even = x => Math.max(2, Math.round(x / 2) * 2);
// The two-step's skips, as sixteenths of the bar.
const SKIPS = new Uint8Array([1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 1, 0]);

function create() {
  const group = new THREE.Group();
  const owned = [];   // every geometry and material, for dispose()
  const keep = x => { owned.push(x); return x; };
  const col = { bg: new THREE.Color(), pri: new THREE.Color(), acc: new THREE.Color(), bgT: new THREE.Color(), priT: new THREE.Color(), accT: new THREE.Color(), tmp: new THREE.Color(), tmp2: new THREE.Color() };
  const rings = [new THREE.Vector4(), new THREE.Vector4(), new THREE.Vector4(), new THREE.Vector4()];
  // One set of numbers for every shader in the world.
  const G = {
    uTime: { value: 0 }, uFog: { value: 0.005 }, uVoid: { value: 0 }, uSun: { value: 1 }, uExpand: { value: 1 }, uSH: { value: 1 }, uLiftC: { value: 0 },
    uTension: { value: 0 }, uRiseY: { value: 0 }, uKick: { value: 0 }, uSnare: { value: 0 }, uWaveP: { value: 0 }, uGhost: { value: 0 }, uFreeze: { value: 0 },
    uBg: { value: new THREE.Color() }, uPrimary: { value: new THREE.Color() }, uAccent: { value: new THREE.Color() },
    uPulse: { value: 0 }, uPulseD: { value: -9 }, uEchoGap: { value: 0.2 }, uPan: { value: 0 },
    uSiren: { value: 0 }, uSirenA: { value: 0 }, uColLevel: { value: 1 }, uSparse: { value: 0 }, uSpring: { value: 0 },
    uCanopy: { value: 1 }, uBandI: { value: 0 }, uRunaway: { value: 0 },
  };
  const UP = { value: 1 }, DOWN = { value: -1 };
  const U = (extra, mirror) => Object.assign({}, G, { uMirror: mirror ? DOWN : UP }, extra);
  let sig = null, cam = null, ctx = null, first = true, portrait = false;
  let fovBase = 50, camR = 37;
  let colU, louU, floorU, canU, skyU, beamU, ribs = [], halo, spin;
  const meshes = { beams: null, beamsM: null };
  // Decoration's own state: none of it is structure.
  let kickE = 0, yaw = 0, band = 0, casc = 0, arc = 0, orbit = 0, wasBass = 0, slot = 0;
  const ringAge = new Float32Array([99, 99]);

  function init(c) {
    ctx = c; cam = c.camera;
    const seed = c.seed || 1, budget = c.tier.budget, f = 0.5 + 0.5 * budget;
    resize(c.aspect, 1);
    const add = { blending: THREE.AdditiveBlending, depthWrite: false, transparent: true };

    // ---- the sky ----
    const sky = new THREE.Mesh(keep(new THREE.IcosahedronGeometry(1, 4)), keep(new THREE.ShaderMaterial({ vertexShader: SKY_V, fragmentShader: SKY_F, uniforms: U({ uStrata: { value: 0.05 } }), side: THREE.BackSide, depthWrite: false, depthTest: false })));
    sky.frustumCulled = false; sky.renderOrder = -10; group.add(sky); skyU = sky.material.uniforms;

    // ---- three rings of columns, and the same again in the water ----
    const n0 = even(40 * f), n1 = even(56 * f), n2 = even(72 * f), nc = n0 + n1 + n2;
    const box = keep(new THREE.BoxGeometry(1, 1, 1, 1, 10, 1));
    const cg = keep(new THREE.InstancedBufferGeometry());
    cg.index = box.index; cg.setAttribute('position', box.attributes.position); cg.setAttribute('normal', box.attributes.normal);
    const cA = new Float32Array(nc * 4), cR = new Float32Array(nc * 4);
    for (let i = 0; i < nc; i++) {
      const ring = i < n0 ? 0 : i < n0 + n1 ? 1 : 2, j = ring === 0 ? i : ring === 1 ? i - n0 : i - n0 - n1, n = ring === 0 ? n0 : ring === 1 ? n1 : n2;
      cA[i * 4] = (j + 0.5) / n * Math.PI * 2 - Math.PI; cA[i * 4 + 1] = ring;
      cA[i * 4 + 2] = ring === 0 ? R0 : ring === 1 ? R1 : R2;
      cA[i * 4 + 3] = COLH + (ring === 0 ? 0 : ring === 1 ? 8 + 6 * rnd(seed, i, 2) : 20 + 14 * rnd(seed, i, 2));
      cR[i * 4] = rnd(seed, i, 3); cR[i * 4 + 1] = rnd(seed, i, 4); cR[i * 4 + 2] = rnd(seed, i, 5); cR[i * 4 + 3] = j & 1;
    }
    cg.setAttribute('iA', new THREE.InstancedBufferAttribute(cA, 4)); cg.setAttribute('iRnd', new THREE.InstancedBufferAttribute(cR, 4));
    cg.instanceCount = nc;
    colU = {
      uWave: { value: 0 }, uDim: { value: 0 }, uOuter1: { value: 0.1 }, uOuter2: { value: 0.1 }, uBase: { value: 1 }, uStep: { value: 0 }, uHat: { value: 0 }, uChop: { value: 0 },
      uThin: { value: 0 }, uCasc: { value: 0 }, uChordC: { value: 0 }, uBass: { value: 0 }, uBassY: { value: 8 }, uLean: { value: 0 }, uSweep: { value: 0 }, uSweepY: { value: 0 }, uFill: { value: 1.3 }, uMech: { value: 0 }, uChordPick: { value: 0 },
    };
    for (let m = 0; m < 2; m++) {
      const mesh = new THREE.Mesh(cg, keep(new THREE.ShaderMaterial({ vertexShader: COL_V, fragmentShader: COL_F, uniforms: U(colU, m), side: m ? THREE.DoubleSide : THREE.FrontSide })));
      mesh.frustumCulled = false; mesh.renderOrder = m ? -6 : 1; group.add(mesh);
    }

    // ---- two tiers of louvers ----
    const nl = even(48 * f), nlt = nl * 2;
    const quad = keep(new THREE.PlaneGeometry(1, 1));
    const lg = keep(new THREE.InstancedBufferGeometry());
    lg.index = quad.index; lg.setAttribute('position', quad.attributes.position); lg.setAttribute('uv', quad.attributes.uv);
    const lA = new Float32Array(nlt * 4), lR = new Float32Array(nlt * 4);
    for (let i = 0; i < nlt; i++) {
      const tier = i < nl ? 0 : 1, j = i % nl;
      lA[i * 4] = (j + 0.5) / nl * Math.PI * 2 - Math.PI; lA[i * 4 + 1] = tier; lA[i * 4 + 2] = RL + tier * 1.5; lA[i * 4 + 3] = tier ? 15.2 : 6.2;
      lR[i * 4] = rnd(seed, i, 11); lR[i * 4 + 1] = rnd(seed, i, 12); lR[i * 4 + 2] = rnd(seed, i, 13); lR[i * 4 + 3] = j & 1;
    }
    lg.setAttribute('iA', new THREE.InstancedBufferAttribute(lA, 4)); lg.setAttribute('iRnd', new THREE.InstancedBufferAttribute(lR, 4));
    lg.instanceCount = nlt;
    louU = {
      uFace: { value: 0 }, uPhi: { value: 0 }, uFanT: { value: 9 }, uYaw: { value: 0 }, uLWave: { value: 0 }, uSkip: { value: 0 }, uTilt: { value: 0 }, uSag: { value: 0 }, uCrack: { value: 0 }, uMicro: { value: 1 },
      uSpread: { value: 0 }, uFloat: { value: 0.3 }, uLW: { value: 2 * Math.PI * RL / nl * 0.56 }, uLH: { value: 7.6 },
      uGlass: { value: 1 }, uDissolve: { value: 0 }, uPrism: { value: 0 }, uHold: { value: 0 }, uFlare: { value: 0 }, uChordL: { value: 0 }, uFlute: { value: 1 },
    };
    for (let m = 0; m < 2; m++) {
      const mesh = new THREE.Mesh(lg, keep(new THREE.ShaderMaterial({ vertexShader: LOU_V, fragmentShader: LOU_F, uniforms: U(louU, m), side: THREE.DoubleSide, transparent: true, premultipliedAlpha: true, depthWrite: false })));
      mesh.frustumCulled = false; mesh.renderOrder = m ? -4 : 3; group.add(mesh);
    }

    // ---- the water ----
    floorU = { uDrop: { value: 0 }, uDropR: { value: 0 }, uSub: { value: 0 }, uDrone: { value: 0 }, uVoice: { value: 0 }, uStrike: { value: 0 }, uHorn: { value: 0 }, uCalm: { value: 0 }, uInlay: { value: 1 }, uRings: { value: rings } };
    const floor = new THREE.Mesh(keep(new THREE.CircleGeometry(900, 48)), keep(new THREE.ShaderMaterial({ vertexShader: FLOOR_V, fragmentShader: FLOOR_F, uniforms: U(floorU), transparent: true, premultipliedAlpha: true, depthWrite: false, side: THREE.DoubleSide })));
    floor.frustumCulled = false; floor.renderOrder = 0; group.add(floor);

    // ---- the canopy and its fascia ----
    canU = { uBand: { value: 0 }, uArc: { value: 0 }, uArcI: { value: 0 } };
    const ringG = keep(new THREE.RingGeometry(RIN, ROUT, 96, 1)), cylG = keep(new THREE.CylinderGeometry(1, 1, 1, 96, 1, true));
    for (let m = 0; m < 2; m++) {
      const can = new THREE.Mesh(ringG, keep(new THREE.ShaderMaterial({ vertexShader: CAN_V, fragmentShader: CAN_F, uniforms: U(canU, m), side: THREE.DoubleSide })));
      can.frustumCulled = false; can.renderOrder = m ? -6 : 1; group.add(can);
      const fas = new THREE.Mesh(cylG, keep(new THREE.ShaderMaterial({ vertexShader: FAS_V, fragmentShader: FAS_F, uniforms: U({}, m), side: THREE.DoubleSide })));
      fas.frustumCulled = false; fas.renderOrder = m ? -6 : 1; group.add(fas);
    }

    // ---- beams ----
    const nb = even(14 * f);
    const bg = keep(new THREE.InstancedBufferGeometry());
    bg.index = quad.index; bg.setAttribute('position', quad.attributes.position);
    const bA = new Float32Array(nb * 4);
    for (let i = 0; i < nb; i++) { bA[i * 4] = (i + 0.5) / nb * Math.PI * 2 - Math.PI; bA[i * 4 + 1] = rnd(seed, i, 21); bA[i * 4 + 2] = i & 1; bA[i * 4 + 3] = rnd(seed, i, 22); }
    bg.setAttribute('iA', new THREE.InstancedBufferAttribute(bA, 4)); bg.instanceCount = nb;
    beamU = { uFan: { value: 0.1 }, uSway: { value: 0 }, uBeamLen: { value: 90 }, uBeam: { value: 0 } };
    for (let m = 0; m < 2; m++) {
      const mesh = new THREE.Mesh(bg, keep(new THREE.ShaderMaterial({ vertexShader: BEAM_V, fragmentShader: BEAM_F, uniforms: U(beamU, m), ...add, side: THREE.DoubleSide })));
      mesh.frustumCulled = false; mesh.renderOrder = m ? -3 : 5; mesh.visible = false; group.add(mesh);
      if (m) meshes.beamsM = mesh; else meshes.beams = mesh;
    }

    // ---- the visitors' lights ----
    const ribG = keep(new THREE.PlaneGeometry(1, 1, 120, 1));
    const rib = (y, amp, wide, phase, r) => {
      const m = new THREE.Mesh(ribG, keep(new THREE.ShaderMaterial({ vertexShader: RIB_V, fragmentShader: RIB_F, uniforms: U({ uLevel: { value: 0 }, uY: { value: y }, uAmp: { value: amp }, uWide: { value: wide }, uPhase: { value: phase }, uR: { value: r }, uColor: { value: new THREE.Color() } }), ...add, side: THREE.DoubleSide })));
      m.frustumCulled = false; m.renderOrder = 7; m.visible = false; group.add(m); ribs.push(m);
    };
    rib(9.5, 1.5, 0.5, 0, 12);       // melodica
    rib(31, 3.2, 9, 2.1, 30);        // sigh: a veil above the roof
    halo = new THREE.Mesh(keep(new THREE.RingGeometry(0.55, 1.45, 96, 1)), keep(new THREE.ShaderMaterial({ vertexShader: HALO_V, fragmentShader: HALO_F, uniforms: U({ uHR: { value: 7 }, uHorn: { value: 0 }, uColor: { value: new THREE.Color() } }), ...add, side: THREE.DoubleSide })));
    halo.frustumCulled = false; halo.renderOrder = 7; halo.visible = false; group.add(halo);
    spin = new THREE.Mesh(quad, keep(new THREE.ShaderMaterial({ vertexShader: SPIN_V, fragmentShader: SPIN_F, uniforms: U({ uLevel: { value: 0 }, uColor: { value: new THREE.Color() } }), ...add, side: THREE.DoubleSide })));
    spin.frustumCulled = false; spin.renderOrder = 7; spin.visible = false; group.add(spin);

    applySignature(c.signature);
  }

  function applySignature(s) {
    sig = s || { bg: '#060710', primary: '#e8964c', accent: '#c95b7a', fog: 0.5, pace: 1, scale: 1, twist: '' };
    col.bgT.set(sig.bg); col.priT.set(sig.primary); col.accT.set(sig.accent);
    if (sig.mixWith) { col.bgT.lerp(col.tmp.set(sig.mixWith.bg), sig.mix); col.priT.lerp(col.tmp.set(sig.mixWith.primary), sig.mix); col.accT.lerp(col.tmp.set(sig.mixWith.accent), sig.mix); }
    if (first) { col.bg.copy(col.bgT); col.pri.copy(col.priT); col.acc.copy(col.accT); first = false; }
  }

  function resize(w, h) { portrait = w / h < 1; fovBase = portrait ? 64 : 48; camR = portrait ? 47 : 37; }

  function update(fs, dt) {
    const F = fs.future, X = fs.fx, N = fs.notes, L = fs.live, V = F.visitors, tw = sig.twist || '', red = ctx.reduced;
    const k = 1 - Math.exp(-dt / 0.9);
    col.bg.lerp(col.bgT, k); col.pri.lerp(col.priT, k); col.acc.lerp(col.accT, k);
    const hue = (F.harmonicHue + (F.chordIndex % 3 - 1) * 4) / 360;
    G.uBg.value.copy(col.bg);
    G.uPrimary.value.copy(col.pri).offsetHSL(hue, 0, 0.03 * F.major);
    G.uAccent.value.copy(col.acc).offsetHSL(hue * 0.6, 0, 0);

    const still = fs.standby, live = 1 - still, quiet = F.airlockVoid, sps = fs.stepSec;
    const ten = F.buildTension, imp = F.dropImpact, fake = F.fakeHold, peak = F.peak;
    const breath = Math.max(F.preDropBreath, fake * 0.8);
    const bd = F.inBreakdown * (1 - ten) * (1 - fake);          // the open, quiet part of a breakdown
    const wash = smooth((F.washDissolve - 0.35) / 0.65);
    const third = fs.thirdF, scale = sig.scale || 1, pace = sig.pace || 1;
    const mech = tw === 'mech', sparse = tw === 'sparse', beams = tw === 'beams', skip = tw === 'skip' || tw === 'rings';
    const sH = Math.sqrt(scale);
    // Seconds since the return, while there is one to speak of.
    const dropT = F.dropAge < 1e8 ? F.dropAge * sps : 99;
    const held = F.preDropBreath > 0.01 || fake > 0;
    G.uTime.value = fs.t; G.uSH.value = sH;

    // ---- the groove ----
    kickE = Math.max(kickE * Math.exp(-dt / 0.45), N.kickImpact * live);
    G.uKick.value = N.kickImpact * live * (1 - 0.5 * F.half);
    G.uSnare.value = N.snareCrack * live;
    G.uWaveP.value = fs.beatPhase * 1.15 - 0.05;
    G.uTension.value = ten * (1 - 0.8 * F.preDropBreath);
    G.uRiseY.value = -3 + smooth(ten) * (COLH * sH + 8);
    G.uGhost.value = X.ghostThrow; G.uFreeze.value = X.cloudFreeze;
    G.uVoid.value = quiet; G.uSparse.value = sparse ? 1 : 0;
    G.uSpring.value = red ? 0 : X.springRing;
    G.uRunaway.value = X.runaway;

    // ---- the architecture ----
    // The build draws the ring in; the return throws it open and lifts
    // the roof; the rings beyond, dark till then, come alight in turn.
    const reach = beams ? 1.45 : 1;
    G.uExpand.value = 1 + 0.15 * smooth(imp) * reach + 0.04 * peak - 0.08 * smooth(ten) + 0.05 * bd + 0.05 * X.recede + (red ? 0 : 0.006 * N.kickImpact * live - 0.004 * N.kickAnticipate * live);
    G.uLiftC.value = 5 * imp * reach + 1.2 * peak - 2.2 * X.tapeBrake + 1.5 * bd;
    const hold = Math.max(imp, 0.6 * peak);
    const outer = (0.07 + 0.06 * Math.min(third, 2)) * (0.5 + 0.5 * fs.dyn) * (1 - 0.6 * breath);
    colU.uOuter1.value = outer + smooth((dropT - 0.12) / 0.45) * hold * 1.1;
    colU.uOuter2.value = outer * 0.8 + smooth((dropT - 0.55) / 0.8) * hold;
    const base = (0.5 + 0.45 * fs.dyn + 0.4 * peak + 0.7 * imp + 0.35 * ten + 0.5 * X.brakeSnap) * (1 - 0.82 * breath) * (1 - quiet) * (1 - 0.45 * bd) * (1 - 0.4 * still) * (0.75 + 0.25 * (1 - F.arrive));
    colU.uBase.value = base;
    colU.uThin.value = Math.max(bd * 0.9, breath, 0.5 * F.hollow);
    colU.uDim.value = Math.max(0.6 * F.breakdownApproach, wash * 0.97, quiet, 0.35 * F.arrive);
    colU.uWave.value = kickE * (0.7 + 0.5 * fs.dyn) * (1 - breath) * (sparse ? 0.5 : 1);
    colU.uStep.value = Math.floor(fs.stepF); colU.uHat.value = N.hatShimmer * live;
    colU.uChop.value = X.spaceChop;
    colU.uMech.value = mech ? 1 : 0;
    casc += dt * fs.speed * 0.8; if (casc > 64) casc -= 64;
    colU.uCasc.value = casc; colU.uChordPick.value = Math.floor(fs.stepF / 8);
    colU.uChordC.value = (N.chordBloom * (tw === 'cascade' ? 1.7 : 0.45) + 0.5 * F.chordTurn) * live * (1 - breath);
    colU.uBass.value = N.bassHold * live * (1 - breath) * 0.85;
    colU.uBassY.value = (2.5 + N.bassPitch * (COLH - 6)) * sH;
    colU.uLean.value = red ? 0 : N.bassSlideLean * 1.8;
    colU.uSweep.value = X.sweep; colU.uSweepY.value = X.sweep * COLH * sH;
    colU.uFill.value = 1.3 - 1.22 * X.tapeBrake;
    G.uColLevel.value = base;
    // A throw runs the ring the other way; the siren is a lighthouse.
    G.uPulse.value = X.echoThrow;
    G.uPulseD.value = X.echoThrow > 0.001 ? X.echoAge * sps * 0.45 : -9;
    G.uEchoGap.value = 3 * sps * 0.45;
    G.uPan.value = X.echoPan;
    G.uSiren.value = V.siren; G.uSirenA.value = fs.t * 1.8;

    // ---- the louvers ----
    // Groove: they idle round their own axes and flick as the wave passes.
    // Build: all turn to face the eye and fill with light from the water
    // up. Breath: edge-on, every one. Return: they fan open from the far
    // centre outward. A fakeout opens only the middle pair, a crack.
    if (mech) {
      // Eighths of a turn, snapped on the beat.
      const beats = fs.stepF / 4, b0 = Math.floor(beats);
      yaw = (b0 + smooth((beats - b0) * 3.5)) * Math.PI / 4;
    } else {
      yaw += dt * fs.speed * (0.1 * pace + 1.6 * X.runaway + 0.25 * peak) * (sparse ? 0.3 : 1);
      if (yaw > Math.PI * 64) yaw -= Math.PI * 64;
    }
    louU.uYaw.value = yaw + (tw === 'tilt' ? 0.35 * Math.sin(fs.t * 0.5) : 0);
    louU.uFace.value = Math.max(smooth(ten) * 0.96, breath > 0 ? Math.min(1, breath * 1.4) : 0, Math.exp(-Math.max(0, dropT - 1.5) / 1.6), 0.2 * peak);
    louU.uPhi.value = Math.PI / 2 * Math.max(Math.min(1, breath * 1.25), held ? 0 : dropT < 2.6 ? 1 : 0);
    louU.uFanT.value = held ? 0 : dropT / 0.85;
    louU.uCrack.value = fake;
    louU.uHold.value = breath;
    louU.uFlare.value = Math.min(1.6, imp * 2.2) * reach;
    louU.uLWave.value = kickE * 0.75 * (1 - breath);
    let sk = 0;
    if (skip && fs.playing) {
      // The last skip, and which way it threw them.
      const s = fs.stepF, s0 = Math.floor(s);
      for (let b = 0; b < 6; b++) {
        const st = ((s0 - b) % 16 + 16) % 16;
        if (SKIPS[st]) { const age = s - (s0 - b); sk = ((s0 - b) & 1 ? -1 : 1) * Math.exp(-age * 0.55) * Math.cos(age * 0.9); break; }
      }
      sk *= 0.95 * (1 - F.inBreakdown);
    } else sk = 0.22 * N.snareCrack * live * (Math.floor(fs.barF) & 1 ? -1 : 1);
    louU.uSkip.value = sk;
    louU.uMicro.value = sparse ? 0.25 : mech ? 0.6 : 1;
    louU.uTilt.value = tw === 'tilt' ? 1 : 0;
    louU.uSag.value = red ? 0 : 0.75 * X.tapeBrake - 0.3 * X.brakeSnap * Math.sin(X.brakeSnap * 9);
    louU.uSpread.value = 3.5 * bd + 2 * X.recede + 5 * wash;
    louU.uFloat.value = 0.25 + 1.1 * bd + 0.6 * wash;
    louU.uGlass.value = (0.45 + 0.45 * fs.dyn + 1.3 * ten + 0.9 * imp + 0.5 * peak + 0.4 * X.runaway) * (1 - quiet) * (1 - 0.5 * bd) * (1 - 0.45 * still) * (1 - 0.5 * F.arrive) * (sig.bloom > 1 ? 1.2 : 1);
    louU.uDissolve.value = Math.max(wash, quiet);
    louU.uPrism.value = tw === 'prism' ? 1 : 0;
    louU.uChordL.value = N.chordBloom * live * (1 - breath);
    louU.uFlute.value = mech || sparse ? 0 : 1;

    // ---- the air, the sun ----
    const fog = 0.0022 + 0.0066 * (sig.fog === undefined ? 0.5 : sig.fog);
    G.uFog.value = fog * (1 + 0.6 * X.recede + 0.5 * wash + 0.3 * F.preDropBreath - 0.25 * imp + 0.1 * Math.sin(fs.t * 0.4) * still);
    G.uSun.value = (0.55 + 0.22 * fs.dyn + 0.45 * ten + 0.8 * imp + 0.3 * peak + 0.3 * X.swell + 0.2 * bd + 0.2 * L.strip.chamber) * (1 - 0.5 * F.preDropBreath) * (1 - 0.72 * quiet) * (1 - 0.25 * still);
    skyU.uStrata.value = (tw === 'tilt' ? 0.14 : 0.05) + 0.05 * wash;

    // ---- the roof ----
    band += dt * fs.speed * (0.03 + 0.55 * N.chordBloom * live + 1.2 * X.runaway); if (band > 64) band -= 64;
    arc += dt * fs.speed * 0.5; if (arc > Math.PI * 64) arc -= Math.PI * 64;
    canU.uBand.value = band; canU.uArc.value = arc;
    canU.uArcI.value = (tw === 'prism' ? 0.8 : 0) * (0.4 + 0.6 * fs.dyn) * (1 - quiet) * (1 - breath) * (1 - wash);
    G.uBandI.value = (0.12 + 0.9 * N.chordBloom * live + 0.5 * F.chordTurn + 0.7 * X.runaway) * (1 - breath) * (1 - quiet) * (1 - 0.6 * bd) * (1 - wash);
    G.uCanopy.value = (0.5 + 0.5 * fs.dyn + 0.5 * peak) * (1 - 0.85 * breath) * (1 - quiet) * (1 - 0.6 * bd) * (1 - wash) * (1 - 0.4 * still);

    // ---- beams ----
    const bm = ((beams ? 0.22 + 0.25 * fs.dyn : 0) + 0.5 * peak + 0.9 * imp + 0.25 * X.runaway) * reach * (1 - quiet) * (1 - breath) * (1 - wash) * (1 - bd);
    meshes.beams.visible = meshes.beamsM.visible = bm > 0.004;
    beamU.uBeam.value = bm;
    beamU.uFan.value = 0.08 + (0.62 * reach) * smooth(Math.min(1, imp * 1.3)) + 0.16 * peak * reach;
    beamU.uSway.value = red ? 0 : beams ? 0.22 : 0.08;
    beamU.uBeamLen.value = 80 * scale;

    // ---- the water ----
    floorU.uDrop.value = Math.min(1.5, imp * 1.7);
    floorU.uDropR.value = dropT < 60 ? dropT * 62 : 9999;
    floorU.uSub.value = L.subRms; floorU.uDrone.value = V.drone;
    floorU.uVoice.value = Math.max(X.micPresence, X.newsPresence, V.voice);
    floorU.uStrike.value = X.springStrike;
    floorU.uHorn.value = Math.max(V.horn, V.siren);
    floorU.uCalm.value = Math.max(0.8 * F.preDropBreath, 0.7 * X.cloudFreeze, 0.5 * bd);
    floorU.uInlay.value = (1 - quiet) * (1 - 0.8 * wash) * (1 - 0.6 * breath);
    // The bass note opens a ring at the centre (the log drum, with its twist).
    const bassAmp = (tw === 'rings' ? 1 : 0.28) * live * (1 - quiet);
    if (N.bassHold > wasBass + 0.3) { slot ^= 1; ringAge[slot] = 0; }
    wasBass = N.bassHold;
    for (let i = 0; i < 2; i++) {
      ringAge[i] += dt * fs.speed;
      const a = ringAge[i];
      rings[i].set(0, 0, 1.5 + a * 24, a < 6 ? Math.exp(-a * 1.1) * bassAmp : 0);
    }
    // The drum that visits: a ring a beat, each somewhere of its own.
    const bi = Math.floor(fs.stepF / 4), bAge = fs.beatPhase * 4 * sps;
    for (let i = 0; i < 2; i++) {
      const a = bAge + i * 4 * sps, j = bi - i;
      rings[2 + i].set((rnd(fs.seed, j, 91) - 0.5) * 30, -(rnd(fs.seed, j, 92) - 0.5) * 26, 0.8 + a * 15, V.perc * Math.exp(-a * 1.7));
    }

    // ---- the visitors ----
    let m = ribs[0], lv = V.melodica;
    m.visible = lv > 0.004; if (m.visible) { m.material.uniforms.uLevel.value = lv; m.material.uniforms.uColor.value.copy(G.uAccent.value).lerp(G.uPrimary.value, 0.3); }
    m = ribs[1]; lv = V.sigh * 0.35;
    m.visible = lv > 0.004; if (m.visible) { m.material.uniforms.uLevel.value = lv; m.material.uniforms.uColor.value.copy(G.uPrimary.value).lerp(col.tmp2.setRGB(0.7, 0.7, 0.8), 0.3); }
    lv = Math.max(V.horn, V.siren);
    halo.visible = lv > 0.004;
    if (halo.visible) { const hu = halo.material.uniforms; hu.uHorn.value = V.horn; hu.uHR.value = 7 + 1.2 * V.horn + 0.4 * N.kickImpact; hu.uColor.value.copy(G.uAccent.value).lerp(G.uPrimary.value, 0.4); }
    lv = Math.max(V.voice, X.micPresence, X.newsPresence);
    spin.visible = lv > 0.004;
    if (spin.visible) { spin.material.uniforms.uLevel.value = lv; spin.material.uniforms.uColor.value.copy(G.uPrimary.value).lerp(col.tmp2.setRGB(1, 0.86, 0.66), 0.5); }

    // ---- the camera ----
    // It orbits a little, low over the water. The build lifts it and
    // narrows the view; the return drops it back, wide and low; the
    // breakdown lays it down by the water; the airlock lets it drift off.
    const sway = red ? 0 : 1;
    orbit += dt * fs.speed * 0.045 * pace * (tw === '' ? 1.5 : 1);
    if (orbit > Math.PI * 64) orbit -= Math.PI * 64;
    const az = (red ? 0.1 : tw === '' ? 0.62 : mech || sparse ? 0.2 : 0.38) * Math.sin(orbit) + sway * 0.03 * N.bassSlideLean;
    const fovBuild = fovBase - 11 * smooth(ten) * (red ? 0.3 : 1);
    const fov = fovBuild + (red ? 2 : 13 * reach) * imp + 3 * peak - 2.5 * F.half * peak + 4 * X.tapeBrake - 2 * bd;
    if (Math.abs(cam.fov - fov) > 0.001) { cam.fov = fov; cam.updateProjectionMatrix(); }
    const r = camR * (portrait ? 1 : 1) - 5 * smooth(ten) + 7 * imp + 4 * bd + 16 * X.recede + 14 * quiet + 6 * wash + 2 * still;
    const y = Math.max(1.1, 3.3 + 8.5 * smooth(ten) - 1.3 * imp - 1.9 * bd - 1.2 * F.half * peak + 1.0 * peak + 4 * quiet + 2 * wash
      + sway * (0.35 * Math.sin(fs.t * 0.23) + 0.12 * N.kickAnticipate * live - 0.2 * N.kickImpact * live));
    cam.position.set(Math.sin(az) * r, y, Math.cos(az) * r);
    cam.lookAt(0, (portrait ? 8.5 : 7.2) * sH + 3.5 * smooth(ten) + 2.5 * imp * reach + 2 * peak - 5 * X.tapeBrake - 2.5 * quiet - 1.5 * bd, -6);
    if (!red) cam.rotateZ(0.4 * smooth(F.flip) + 0.012 * Math.sin(fs.t * 0.17) + 0.03 * N.bassSlideLean);
  }

  function dispose() {
    for (const x of owned) x.dispose();
    owned.length = 0; ribs = [];
  }

  return { group, init, applySignature, update, resize, dispose };
}

export default { id: 'chromatic_pavilion', name: 'Chromatic Pavilion', genre: 'House and garage', create };
