// World 01, the Tape Cathedral: roots dub. A round vault in the dark, and
// on its floor a dub plate the size of a dance hall, turning once a bar.
// Two slotted tape reels stand in the fog beyond it with the light behind
// them, magnetic tape runs between them over the plate, and three brass
// spring coils hang across the room overhead.
//
// Who owns what when cues coincide (VISUALIZER_SPEC.md, 10.1): the
// airlock, then the return, then the build own the camera; the approach
// and the breakdown own the plate's light and the tape's slack; throws,
// strikes, chords and visitors stay on surfaces.
//
// Everything is placed from the riddim's seed and an object's own index.
// Nothing is allocated in update().
import * as THREE from '../three.js';

const DZ = -42, DR = 44, PIER_R = 150, WALL_R = 300;
const COMMON = `
#define DZ ${DZ}.0
#define DR ${DR}.0
#define TAU 6.2831853
uniform float uTime, uFog, uVoid, uGlow, uDim;
uniform vec3 uBg, uPrimary, uAccent, uGold, uReelC;
uniform vec4 uReelP[3];   // where each reel stands, and its radius
uniform vec4 uReelS[3];   // its angle, how full its pack is, its light, its turn toward the room
uniform vec3 uReelCol[3];
float hash2(vec2 p){ return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float gauss(float x, float c, float w){ float d = (x - c) / w; return exp(-d * d); }
// A slow field of colour that wanders the room, and the light it gives:
// the primary, turning to the accent where the field is high.
float drift(vec3 w){ return 0.5 + 0.5 * sin(w.x * 0.021 + uTime * 0.23 + 1.7 * sin(w.z * 0.017 - uTime * 0.13) + w.y * 0.013); }
vec3 wash(vec3 w){ return mix(uPrimary, uAccent, smoothstep(0.5, 1.0, drift(w)) * 0.8); }
// The air: the room's colour, warmer toward the reels' light.
vec3 fogged(vec3 col, vec3 w){
  vec3 v = w - cameraPosition; float dist = length(v);
  float f = 1.0 - exp(-dist * uFog);
  float g = pow(max(dot(v / dist, normalize(uReelC - cameraPosition)), 0.0), 5.0);
  vec3 air = uBg * (1.0 - 0.85 * uVoid) + wash(w) * ((0.016 * g * uGlow + 0.008 * drift(w * 1.7 + 40.0)) * uDim);
  return mix(col, air, f);
}`;
const LINES = `
// A soft band on every period of x, which melts into its own mean where
// it is too fine to draw. Nothing in this room is a hairline.
float band(float x){ float c = 0.5 + 0.5 * cos(x * TAU); return mix(c * c, 0.375, smoothstep(0.2, 0.5, fwidth(x))); }`;
const WORLD_V = COMMON + `varying vec3 vW; void main(){ vW = (modelMatrix * vec4(position, 1.0)).xyz; gl_Position = projectionMatrix * viewMatrix * vec4(vW, 1.0); }`;

// ---- the floor: the plate, and the stone round it ----
const FLOOR_F = COMMON + LINES + `
uniform float uSpin, uGroove, uDimR, uKick, uKickR, uKickW, uDrop, uDropR, uCrack, uPerc, uPercR, uBassAmp, uBassK, uHat;
uniform float uEcho, uEchoR, uEchoGap, uLabel, uMarch, uBeat, uSheen, uShadow, uSpot, uRim;
uniform vec2 uPercP; uniform vec3 uKey; uniform vec3 uSpotP[3];
varying vec3 vW;
float sheen(vec3 T, vec3 V, vec3 L){ vec3 H = normalize(normalize(L - vW) + V); float d = dot(T, H); return pow(max(1.0 - d * d, 0.0), 22.0); }
void main(){
  vec2 p = vW.xz - vec2(0.0, DZ); float r = length(p);
  float th = atan(p.y, p.x), rot = th - uSpin;
  vec3 V = normalize(cameraPosition - vW);
  float disc = smoothstep(DR + 1.2, DR - 1.2, r);
  float label = smoothstep(8.2, 5.8, r);

  // The cut: what the bass is playing, written into the groove. The
  // grooves are soft bands of light, broad ones and finer ones inside them.
  float k0 = floor(uBassK), kf = uBassK - k0;
  float wob = uBassAmp * (mix(sin(rot * k0), sin(rot * (k0 + 1.0)), kf) + 0.3 * sin(rot * k0 * 3.0 + 1.3));
  float rr = r + wob * 2.2 * smoothstep(7.0, 14.0, r);
  float groove = (band(rr * 0.62) * 0.55 + band(rr * 0.155 + 0.3) * 0.6) * (1.0 - label);
  float lit = 1.0 - 0.94 * smoothstep(uDimR - 14.0, uDimR, r);

  vec3 T = vec3(-p.y, 0.0, p.x) / max(r, 0.001);
  // Colour goes round with the plate and drifts across it.
  vec3 hue = mix(wash(vW), uGold, 0.12 + 0.12 * sin(rot * 2.0 + r * 0.08));
  vec3 col = vec3(0.0035, 0.0036, 0.004) + uBg * 0.22;
  col += hue * (0.05 + groove) * 0.07 * min(uGroove, 2.2) * lit;
  // Round grooves answer a light with a wedge: one for each reel, one for the key.
  vec3 sh = mix(uReelCol[0], uGold, 0.15) * sheen(T, V, uReelP[0].xyz) * min(uReelS[0].z, 1.6) + mix(uReelCol[1], uGold, 0.15) * sheen(T, V, uReelP[1].xyz) * min(uReelS[1].z, 1.6) + mix(hue, uGold, 0.2) * 0.7 * sheen(T, V, uKey);
  col += sh * (0.3 + 0.7 * groove) * min(uSheen, 2.0) * lit * (1.0 - 0.6 * label) * 0.6;
  // The hat: a shimmer that runs round the grooves.
  col += (hue + 0.2) * uHat * 0.25 * groove * (0.5 + 0.5 * sin(rot * 9.0 + r * 0.7)) * lit;
  // Steppers: the groove marches outward on every beat.
  col += uPrimary * gauss(fract(r / 24.0 - uBeat), 0.5, 0.16) * uMarch * (0.4 + 0.6 * groove) * 1.1 * lit;
  // The label, glowing, and the spindle.
  col += label * (hue * (0.07 + 0.03 * sin(rot * 3.0)) * uGroove + uBg * 0.3);
  col += uPrimary * exp(-r * r / 90.0) * uLabel;
  col += mix(uPrimary, vec3(1.0, 0.92, 0.8), 0.5) * exp(-r * r / 2.2) * (0.8 + 2.0 * uCrack) * uRim;

  // ---- the stone ----
  vec3 stone = vec3(0.0028, 0.003, 0.0034) + uBg * 0.16;
  stone *= 1.0 - uShadow * 0.6 * (0.5 + 0.5 * sin(th * 34.0 + 1.0)) * smoothstep(DR + 4.0, DR + 40.0, r);
  // The reels, on a floor that is a little wet.
  float wet = 0.75 + 0.25 * sin(vW.z * 0.8 + sin(vW.x * 0.6) * 2.0);
  for (int i = 0; i < 3; i++) {
    float dx = vW.x - uReelP[i].x, ahead = vW.z - uReelP[i].z, w = uReelP[i].w * 0.45 + max(ahead, 0.0) * 0.08;
    stone += uReelCol[i] * exp(-dx * dx / (w * w)) * wet * uReelS[i].z * 0.05 * smoothstep(0.0, 12.0, ahead) / (1.0 + max(ahead, 0.0) * 0.012) * step(0.5, uReelP[i].w);
  }
  // The plate's own light spills on the stone, and the room's colour pools on it.
  stone += hue * exp(-max(r - DR, 0.0) / 16.0) * 0.02 * uGroove * uSheen;
  stone += wash(vW * 1.3 + 90.0) * 0.006 * drift(vW * 0.7 + 20.0);
  col = mix(stone, col, disc);
  col += uGold * gauss(r, DR - 0.6, 1.1) * 0.3 * uRim;

  // ---- what travels over both ----
  float onPlate = 0.35 + 0.65 * disc;
  col += hue * gauss(r, uKickR, uKickW) * uKick * (0.5 + 0.5 * groove) * onPlate * lit * 1.3;
  vec3 gold = uGold;
  col += gold * (gauss(r, uDropR, 4.0 + uDropR * 0.05) * 1.6 + 0.07 * smoothstep(uDropR, uDropR - 70.0, r)) * uDrop;
  col += gold * gauss(r, 8.0, 0.9) * uCrack * 2.0;
  float e1 = uEchoR, e2 = uEchoR - uEchoGap, e3 = uEchoR - 2.0 * uEchoGap;
  col += uAccent * (gauss(r, e1, 1.8) + 0.6 * gauss(r, e2, 1.8) * step(0.0, e2) + 0.35 * gauss(r, e3, 1.8) * step(0.0, e3)) * uEcho * onPlate * 0.8;
  float rp = length(p - uPercP);
  col += uAccent * (gauss(rp, uPercR, 1.1) + 0.4 * gauss(rp, uPercR * 0.55, 0.9)) * uPerc * disc * 1.3;
  for (int i = 0; i < 3; i++) { vec2 q = vW.xz - uSpotP[i].xz; col += (uPrimary * 0.8 + 0.2) * exp(-dot(q, q) / (uSpotP[i].y * uSpotP[i].y)) * uSpot * (0.04 + 0.3 * groove); }
  gl_FragColor = vec4(fogged(col * uDim, vW), 1.0);
}`;

// ---- the vault's wall: tiers of arches, far off ----
const WALL_F = COMMON + LINES + `
uniform float uReveal, uRevealH, uChord, uApproach, uSigh, uDrone, uWall;
varying vec3 vW;
void main(){
  vec2 p = vW.xz - vec2(0.0, DZ);
  float th = atan(p.x, -p.y), y = vW.y;
  // Tiers of round-headed arches, each one a soft window of light and a
  // halo round it: no outline is drawn.
  float a = fract(th * 40.0 / TAU) - 0.5, ty = y / 78.0 + 0.04, yl = fract(ty), tier = floor(ty);
  float ax = min(abs(a) / 0.34, 1.0);
  float top = 0.48 + 0.4 * sqrt(1.0 - ax * ax);
  float f = max(max(abs(a) - 0.34, (yl - top) * 0.6), (0.1 - yl) * 0.6);
  float win = smoothstep(0.0, 0.1, yl) * smoothstep(1.0, 0.88, yl);
  float inside = smoothstep(0.03, -0.07, f) * win;
  float halo = exp(-f * f / 0.006) * win;
  float pier = gauss(abs(a), 0.5, 0.07);
  float front = smoothstep(uRevealH + 60.0, uRevealH - 60.0, y);
  float low = exp(-max(y, 0.0) / 70.0);
  // Eight bars out, the far sides of the room go first.
  float side = 1.0 - uApproach * smoothstep(0.25, 1.3, abs(th));
  float light = (0.1 * low + 0.05 * uChord * low + 0.85 * uReveal * front + 0.05 * uSigh * smoothstep(40.0, 200.0, y)) * uWall * side;
  vec3 hue = wash(vW * 0.6 + vec3(0.0, y * 2.0, 0.0));
  vec3 col = mix(hue, uGold, uReveal * front * 0.6) * (halo * 0.55 + pier * 0.25) * light;
  col += mix(hue, uAccent, 0.35 + 0.35 * sin(th * 5.0 + uTime * 0.17)) * inside * (0.1 * step(tier, 0.5) * low + 0.2 * light + 0.05 * uDrone * low) * uWall * side * (0.5 + 0.5 * yl);
  // The air in front of it: a glow behind the reels, and colour that drifts.
  col += hue * uGlow * exp(-th * th / 0.7) * exp(-max(y, 0.0) / 90.0) * 0.012;
  col += wash(vW * 0.9 + 70.0) * drift(vW * 0.8 + vec3(0.0, y, 0.0)) * 0.012 * low * uWall;
  gl_FragColor = vec4(uBg * (1.0 - 0.85 * uVoid) + col * uDim, 1.0);
}`;

// ---- the piers that hold the vault up ----
const PIER_V = COMMON + `
attribute vec4 iPier;
varying vec3 vW, vN; varying float vR;
void main(){
  float ca = cos(iPier.x), sa = sin(iPier.x);
  vec3 c = vec3(sa * iPier.y, 0.0, DZ - ca * iPier.y);
  vec3 l = position * vec3(iPier.z, 230.0, iPier.z); l.y += 111.0;
  vW = c + l;
  vN = vec3(normal.x, 0.0, normal.z); vR = iPier.w;
  gl_Position = projectionMatrix * viewMatrix * vec4(vW, 1.0);
}`;
const PIER_F = COMMON + `
uniform float uDrop, uDropR, uReveal, uRevealH, uChord, uUnder, uWall, uTension;
varying vec3 vW, vN; varying float vR;
void main(){
  // Round columns: the light wraps them, and they fade into the air at the edge.
  vec3 n = normalize(vN), V = normalize(cameraPosition - vW);
  vec3 base = (vec3(0.021, 0.019, 0.017) + uBg * 0.8) * (0.55 + 0.5 * vR);
  vec3 toC = normalize(vec3(0.0, 6.0, DZ) - vW);
  float lam = 0.5 + 0.5 * dot(n, toC); lam *= lam;
  float low = exp(-max(vW.y, 0.0) / 50.0);
  float rimL = pow(1.0 - abs(dot(n, V)), 2.5);
  vec3 hue = wash(vW);
  vec3 col = base * 0.25 * uWall;
  col += base * hue * lam * (2.6 * uUnder * low + 9.0 * uReveal * smoothstep(uRevealH + 50.0, uRevealH - 50.0, vW.y));
  col += mix(hue, uAccent, 0.4) * rimL * (0.012 + 0.08 * uChord + 0.14 * uTension) * (0.3 + 0.7 * low) * uWall;
  col += hue * pow(lam, 5.0) * (0.03 + 0.3 * uChord + 0.2 * uReveal) * (0.3 + 0.7 * low) * uWall;
  col += uGold * gauss(uDropR, PIER, 30.0) * uDrop * (0.7 * lam + 0.4 * rimL) * exp(-max(vW.y, 0.0) / 80.0);
  gl_FragColor = vec4(fogged(col * uDim, vW), 1.0);
}`.replace('PIER', PIER_R + '.0');

// ---- the reels ----
const REEL_V = COMMON + `
attribute float iReel, iLayer;
varying vec2 vQ; varying float vLayer; varying vec4 vS; varying vec3 vCol, vW;
void main(){
  int i = int(iReel + 0.5);
  vec4 P = uReelP[i]; vS = uReelS[i]; vCol = uReelCol[i];
  float cy = cos(vS.w), sy = sin(vS.w);
  vec3 right = vec3(cy, 0.0, sy), nrm = vec3(-sy, 0.0, cy);
  vW = P.xyz + (position.x * right + vec3(0.0, position.y, 0.0)) * P.w * 2.0 + nrm * (iLayer - 0.5) * P.w * 0.2;
  vQ = position.xy * 2.0; vLayer = iLayer;
  gl_Position = projectionMatrix * viewMatrix * vec4(vW, 1.0);
}`;
const REEL_F = COMMON + `
uniform float uChord, uTension;
varying vec2 vQ; varying float vLayer; varying vec4 vS; varying vec3 vCol, vW;
void main(){
  float r = length(vQ), fixedA = atan(vQ.y, vQ.x), a = fixedA - vS.x;
  float disc = smoothstep(1.0, 0.95, r);
  if (disc <= 0.0) discard;
  // Three round-cornered windows between three soft spokes, and three
  // holes in the hub. Every edge is a glow, not a line.
  float sa = fract(a * 3.0 / TAU) - 0.5;
  vec2 q2 = vec2((abs(sa) - 0.35) * r * 2.0944, abs(r - 0.615) - 0.215) + 0.15;
  float sd = min(max(q2.x, q2.y), 0.0) + length(max(q2, 0.0)) - 0.15;
  float slot = smoothstep(0.022, -0.022, sd);
  float sb = fract(a * 3.0 / TAU + 0.5) - 0.5;
  float hd = length(vec2(sb * r * 2.0944, r - 0.19)) - 0.05;
  float hole = smoothstep(0.02, -0.02, hd);
  float open = max(slot, hole);
  // The flange: spun metal, which answers a light with a wedge that stays put.
  float wedge = pow(abs(cos(fixedA - 0.9)), 18.0) + 0.5 * pow(abs(cos(fixedA + 0.5)), 30.0);
  vec3 lightc = mix(vCol, uGold, 0.15);
  vec3 metal = vec3(0.014, 0.015, 0.017) + uBg * 0.6 + lightc * wedge * 0.12 * (0.6 + vS.z);
  float bevel = exp(-sd * sd / 0.0022) + exp(-hd * hd / 0.0012);
  float glowR = gauss(r, 0.955, 0.035) + 0.6 * gauss(r, 0.31, 0.03) + gauss(r, 0.0, 0.06);
  vec3 lines = lightc * (bevel * (0.25 + 0.7 * vS.z) + glowR * (0.3 + 0.7 * vS.z + 0.8 * uChord + 0.8 * uTension));
  vec3 col; float alpha;
  if (vLayer > 0.5) {
    col = metal + lines; alpha = disc * (1.0 - open);
  } else {
    // Behind: the far flange, and the pack of tape wound on the hub.
    float pk = vS.y, pack = smoothstep(pk + 0.02, pk - 0.02, r);
    vec3 oxide = vec3(0.02, 0.012, 0.008) + vCol * 0.014 + vCol * wedge * 0.12 * (0.5 + vS.z);
    oxide += vCol * gauss(r, pk - 0.02, 0.03) * 0.35 * (0.4 + vS.z);
    col = mix(metal * 0.6 + lines * 0.35, oxide, pack * smoothstep(0.29, 0.33, r));
    alpha = disc * max(pack, 1.0 - open);
  }
  gl_FragColor = vec4(fogged(col * uDim, vW), alpha);
}`;
// The light behind each reel, and its three dark spokes turning in the air.
const HALO_V = COMMON + `
attribute float iReel;
varying vec2 vQ; varying vec4 vS; varying vec3 vCol; varying float vFade;
void main(){
  int i = int(iReel + 0.5);
  vec4 P = uReelP[i]; vS = uReelS[i]; vCol = uReelCol[i];
  vec3 w = P.xyz + vec3(position.x, position.y, 0.0) * P.w * 6.4 + vec3(0.0, 0.0, -P.w * 0.3);
  vQ = position.xy * 6.4;
  vFade = exp(-length(w - cameraPosition) * uFog * 0.45) * step(0.5, P.w);
  gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.0);
}`;
const HALO_F = COMMON + `
varying vec2 vQ; varying vec4 vS; varying vec3 vCol; varying float vFade;
void main(){
  float r = length(vQ), a = atan(vQ.y, vQ.x) - vS.x;
  float g = exp(-r * r * 0.7) * 0.85 + exp(-r * 1.0) * 0.16;
  float ray = 0.5 + 0.5 * cos(a * 3.0);
  g *= mix(1.0, 0.5 + 0.5 * ray, smoothstep(0.5, 1.4, r) * 0.7);
  // The light behind a reel is not one colour: it turns as it goes out.
  vec3 c = mix(vCol, uAccent, 0.3 * smoothstep(0.8, 2.4, r) * (0.5 + 0.5 * sin(a * 2.0 + uTime * 0.21)));
  gl_FragColor = vec4(c * g * vS.z * vFade * uDim * smoothstep(3.2, 1.8, r), 1.0);
}`;

// ---- the springs ----
const SPRING_V = COMMON + `
uniform vec3 uA, uB; uniform float uSag, uPh, uTurns, uCoil, uWire, uStrike, uStrikeT, uShiver;
varying vec3 vW, vN; varying float vU, vWave;
void main(){
  float u = position.x + 0.5, psi = (position.y + 0.5) * TAU;
  vec3 span = uB - uA; float len = length(span);
  float env = sin(3.14159 * u);
  vec3 C = uA + span * u; C.y -= uSag * 4.0 * u * (1.0 - u);
  vec3 T = normalize(span + vec3(0.0, -uSag * 4.0 * (1.0 - 2.0 * u), 0.0));
  vec3 N1 = normalize(cross(T, vec3(0.0, 0.0, 1.0))), N2 = cross(T, N1);
  // Struck, a wave runs along it and the coils crowd and part.
  float wv = sin(u * 30.0 - uStrikeT * 30.0 + uPh * 5.0), wv2 = sin(u * 13.0 + uStrikeT * 19.0 + uPh * 9.0);
  float idle = sin(uTime * 0.6 + uPh * 4.0 + u * 3.0) * 0.5;
  C += N1 * env * (uStrike * (wv * 1.5 + wv2 * 0.8) + idle + uShiver * sin(u * 40.0 + uTime * 9.0 + uPh)) + N2 * env * (uStrike * wv2 * 1.6 + idle * 0.7);
  float phi = TAU * uTurns * (u + uStrike * 0.0022 * wv * env) + uPh * 3.0;
  float cp = cos(phi), sp = sin(phi);
  vec3 e1 = cp * N1 + sp * N2;
  vec3 Ht = normalize(T * (len / (TAU * uTurns * uCoil)) + (-sp * N1 + cp * N2));
  vec3 e2 = cross(Ht, e1);
  vec3 n = cos(psi) * e1 + sin(psi) * e2;
  // A wire is never thinner than the screen can draw.
  vec3 H = C + uCoil * e1;
  float wire = max(uWire, length(H - cameraPosition) * 0.0045);
  vW = H + n * wire; vN = n; vU = u; vWave = wv * env;
  gl_Position = projectionMatrix * viewMatrix * vec4(vW, 1.0);
}`;
const SPRING_F = COMMON + `
uniform float uMolten, uUnder, uStrike, uGlint, uSpring;
varying vec3 vW, vN; varying float vU, vWave;
void main(){
  vec3 n = normalize(vN), V = normalize(cameraPosition - vW);
  vec3 brass = mix(vec3(0.78, 0.52, 0.2), uPrimary, 0.55);
  float under = max(-n.y, 0.0), back = max(dot(n, normalize(uReelC - vW)), 0.0);
  float fres = pow(1.0 - max(dot(n, V), 0.0), 3.0);
  float spec = pow(max(dot(reflect(-V, n), normalize(vec3(0.0, -1.0, 0.25))), 0.0), 10.0);
  vec3 hue = wash(vW * 1.4 + 30.0);
  vec3 col = brass * (0.02 + 0.22 * under * uUnder + 0.16 * back * uGlow + 0.5 * spec * uUnder) + hue * (0.05 + 0.2 * fres) * (0.6 + 0.4 * uGlow);
  // The build heats it from the middle outward.
  float molten = smoothstep(uMolten, uMolten - 0.3, abs(vU - 0.5) * 2.0) * step(0.001, uMolten);
  col += uGold * molten * (0.55 + 0.9 * fres + 0.5 * under) * min(1.0, uMolten * 1.6);
  col += (uPrimary + uAccent * 0.5) * (max(vWave, 0.0) * uStrike * 1.6 + uGlint * pow(under, 3.0) * 0.6) * (0.3 + fres);
  gl_FragColor = vec4(fogged(col * uDim * uSpring, vW), 1.0);
}`;

// ---- the tape ----
const TAPE_V = COMMON + `
attribute vec4 iA, iB;
uniform float uReach, uTall, uLift, uSlack, uWave, uBass, uBassF, uFlutter, uTwist, uWidth, uOdd, uLean, uUnspool;
varying vec2 vUv; varying vec4 vA; varying vec3 vN, vW;
vec3 path(float u){
  int from = (uOdd > 0.5 && iB.w > 0.62) ? 2 : 0;
  vec4 R0 = uReelP[from], R1 = uReelP[1];
  // Two families: short loops that arch high over the reels, and long
  // ones that leave from underneath and swing out low over the plate.
  float t0 = iA.x, hi = step(t0, 0.36), tl = hi > 0.5 ? t0 / 0.36 : (t0 - 0.36) / 0.64;
  float a0 = hi > 0.5 ? mix(1.5, 0.9, tl) : mix(-0.9, -1.5, tl), a1 = 3.14159 - a0;
  vec3 P0 = R0.xyz + vec3(cos(a0), sin(a0), 0.0) * R0.w * uReelS[from].y * 0.96;
  vec3 P3 = R1.xyz + vec3(cos(a1), sin(a1), 0.0) * R1.w * uReelS[1].y * 0.96;
  // A sheaf of loops: the short ones arch high between the reels, the
  // long ones hang low and come out over the plate.
  float fwd = (hi > 0.5 ? mix(18.0, 62.0, tl) : mix(70.0, 168.0, tl)) * uReach;
  float lowY = mix(8.0, -1.0, tl) + iA.y * 3.0 * uTall - min(P0.y, P3.y);
  float h = (hi > 0.5 ? mix(62.0, 22.0, tl) * uTall : lowY) + uLift * (5.0 + 20.0 * iA.z);
  float wideX = hi > 0.5 ? mix(0.0, 14.0, tl) : mix(16.0, 74.0, tl);
  vec3 c1 = P0 + vec3(-wideX, h, fwd);
  vec3 c2 = P3 + vec3(wideX, h, fwd);
  float m = 1.0 - u;
  vec3 p = m * m * m * P0 + 3.0 * m * m * u * c1 + 3.0 * m * u * u * c2 + u * u * u * P3;
  float env = sin(3.14159 * u), t = uTime * 0.4 + t0 * 5.0 + iA.w * 0.6;
  float loose = 1.0 + 2.6 * uSlack + 5.0 * uUnspool;
  p.y += env * (sin(u * 5.0 + t) * 1.1 + sin(u * 11.0 - t * 1.3) * 0.35 + (1.0 - hi) * sin(u * 9.4 + t0 * 11.0 + uTime * 0.2) * 1.7) * loose * uWave;
  p.z += env * sin(u * 4.0 - t * 0.8) * 1.6 * loose * uWave;
  p.x += env * (uLean * 2.5 + uUnspool * sin(u * 7.0 + t * 0.6 + iB.z * 9.0) * 9.0);
  p.y += env * (uBass * sin(u * uBassF - uTime * 5.0 + iA.w * 6.0) * 0.55 + uUnspool * 16.0 * iA.w);
  // Black Ark: the machine is not steady.
  p.y += env * uFlutter * (sin(u * 31.0 + uTime * 11.0 + iA.w * 50.0) * 0.5 + sin(u * 13.0 - uTime * 6.3) * 0.9 * sin(uTime * 1.7 + iA.x * 20.0));
  p.y = max(p.y, 2.0);
  return p;
}
void main(){
  float u = uv.x, v = uv.y - 0.5;
  vec3 p = path(u), T = normalize(path(u + 0.008) - p);
  vec3 S0 = normalize(cross(T, vec3(0.0, 1.0, 0.0)) + vec3(1e-4, 0.0, 0.0)), N0 = cross(T, S0);
  float tw = mix(1.25, u * TAU * 0.5 + uTime * 0.13 + iA.x * 4.0, uTwist);
  vec3 side = cos(tw) * S0 + sin(tw) * N0;
  vec3 bx = cross(T, normalize(cameraPosition - p)); float facing = length(bx);
  vec3 bill = bx / max(facing, 1e-4);
  float wide = uWidth * (0.7 + 0.6 * iB.w);
  // A ribbon of light always faces the eye: no edge-on slivers.
  vW = p + bill * v * wide * (0.8 + 0.2 * cos(tw));
  vN = vec3(facing); vUv = vec2(u, v); vA = vec4(iA.x, iA.y, iB.z, iA.w);
  gl_Position = projectionMatrix * viewMatrix * vec4(vW, 1.0);
}`;
const TAPE_F = COMMON + `
uniform float uBass, uBassF, uStep, uPulse, uPulseU, uPulseGap, uRunaway, uDissolve, uTrace, uFreeze, uChop, uUnder, uSplit;
varying vec2 vUv; varying vec4 vA; varying vec3 vN, vW;
void main(){
  // A ribbon of light: bright down its middle, gone to nothing at its
  // edges, and a slow signal swaying inside it that the bass writes.
  float u = vUv.x, v = vUv.y * 2.0;
  float ph = u * uBassF * 1.6 - uTime * (1.2 + 0.8 * vA.x) + vA.w * 30.0;
  float wv = (sin(ph) * 0.65 + sin(ph * 2.13 + 1.0) * 0.35) * (0.25 + 0.75 * uBass + 0.5 * uRunaway);
  // Digital dub: the signal holds its level for a while, then moves on.
  float st = u * 40.0, sf = fract(st), hold = sin((floor(st) + 0.5) * uBassF * 0.04 * 1.6 - uTime * 1.2 + vA.w * 30.0) * (0.4 + 0.6 * uBass);
  float gate = mix(1.0, smoothstep(0.0, 0.22, sf) * smoothstep(1.0, 0.78, sf), uStep);
  wv = mix(wv, floor(hold * 2.0 + 0.5) / 2.0, uStep);
  float dv = v - wv * 0.45;
  float core = exp(-dv * dv / 0.05) * gate;
  float body = exp(-v * v * 3.2) * (1.0 - v * v);
  float ends = smoothstep(0.0, 0.14, u) * smoothstep(1.0, 0.86, u);
  core *= 1.0 - uChop * (0.5 + 0.5 * sin(u * 75.0 + vA.z * 6.0));
  // The wash: the ribbon thins out in soft patches until it is gone.
  float thin = 0.5 + 0.5 * sin(u * 37.0 + vA.w * 30.0 + uTime * 0.3) * sin(u * 11.0 - vA.z * 9.0);
  float left = smoothstep(uDissolve * 1.25 - 0.2, uDissolve * 1.25 + 0.05, thin + 0.05);
  vec3 tint = mix(uReelCol[0], uReelCol[1], smoothstep(0.3, 0.7, u) * uSplit);
  // Its colour drifts along it and through the room.
  vec3 sigc = mix(mix(uAccent, uGold, 0.2 + 0.5 * drift(vW * 1.6 + vA.w * 90.0)), tint, uSplit);
  // A throw runs the tape, and its echoes after it.
  float pu = u - uPulseU + vA.z * 0.07;
  float pulse = (gauss(pu, 0.0, 0.05) + 0.6 * gauss(pu + uPulseGap, 0.0, 0.05) + 0.35 * gauss(pu + 2.0 * uPulseGap, 0.0, 0.05)) * uPulse;
  vec3 col = mix(tint, sigc, 0.5) * body * (0.06 + 0.05 * uUnder) + sigc * core * uTrace * (0.35 + 0.45 * vA.y) + uGold * pulse * (body * 0.8 + core * 1.5);
  float lum = dot(col, vec3(0.3, 0.6, 0.1));
  col = mix(col, vec3(0.7, 0.88, 1.0) * lum * 1.5, uFreeze * 0.8);
  float fade = exp(-length(vW - cameraPosition) * uFog * 0.7);
  // Where the tape runs straight at the eye it has no breadth: it fades there.
  gl_FragColor = vec4(col * ends * left * fade * uDim * smoothstep(0.12, 0.5, vN.x), 1.0);
}`;

// ---- the melodica: one ribbon of light up the aisle ----
const MEL_V = COMMON + `
uniform float uLevel, uBass;
varying vec2 vUv; varying float vFade;
void main(){
  float u = uv.x, t = uTime * 0.8;
  float away = (1.0 - smoothstep(0.0, 0.45, uLevel)) * 90.0;
  vec3 p = vec3(sin(u * 6.5 + t * 0.7) * 17.0 * sin(3.14159 * u), 25.0 + sin(u * 4.2 - t * 0.55) * 8.0 + sin(u * 13.0 + t * 1.6) * 1.1, mix(4.0, -125.0, u) - away);
  vec3 p2 = vec3(sin((u + 0.01) * 6.5 + t * 0.7) * 17.0 * sin(3.14159 * (u + 0.01)), 25.0 + sin((u + 0.01) * 4.2 - t * 0.55) * 8.0, mix(4.0, -125.0, u + 0.01) - away);
  vec3 side = normalize(cross(normalize(p2 - p), normalize(cameraPosition - p)));
  vec3 w = p + side * (uv.y - 0.5) * (2.6 + 3.6 * sin(3.14159 * u)) * (0.7 + 0.3 * sin(u * 17.0 + t * 2.0));
  vUv = uv; vFade = exp(-length(w - cameraPosition) * uFog * 0.5);
  gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.0);
}`;
const MEL_F = COMMON + `
uniform float uLevel; varying vec2 vUv; varying float vFade;
void main(){
  float v = abs(vUv.y - 0.5) * 2.0;
  float a = (exp(-v * v * 14.0) + 0.3 * (1.0 - v) * (1.0 - v)) * smoothstep(0.0, 0.12, vUv.x) * smoothstep(1.0, 0.75, vUv.x);
  float run = 0.7 + 0.3 * sin(vUv.x * 40.0 - uTime * 3.0);
  vec3 c = mix(uAccent, mix(uPrimary, vec3(1.0, 0.8, 0.5), 0.3), 0.5 + 0.5 * sin(vUv.x * 5.0 + uTime * 0.4));
  gl_FragColor = vec4(c * a * run * uLevel * vFade * uDim * 2.6, 1.0);
}`;

// ---- a column of light on the spindle: the voice ----
const COL_V = `varying vec2 vUv; uniform float uColW;
void main(){
  vUv = uv;
  vec3 c = vec3(0.0, 0.0, ${DZ}.0);
  vec3 side = normalize(cross(vec3(0.0, 1.0, 0.0), cameraPosition - c));
  vec3 w = c + side * position.x * uColW + vec3(0.0, (position.y + 0.5) * 150.0, 0.0);
  gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.0);
}`;
const COL_F = `precision highp float; uniform vec3 uPrimary; uniform float uLevel, uCrack, uTime, uDim, uColW; varying vec2 vUv;
void main(){
  float x = (vUv.x - 0.5) * uColW, y = vUv.y;
  float body = exp(-x * x / 14.0) * (0.55 * exp(-y * 2.6) + 0.12 * (1.0 - y)) * (0.85 + 0.15 * sin(y * 20.0 - uTime * 2.2));
  float shaft = exp(-x * x / 0.8) * smoothstep(1.0, 0.1, y);
  vec3 col = mix(uPrimary, vec3(1.0, 0.93, 0.82), 0.35) * (body * uLevel + shaft * (uCrack * 0.9 + 0.25 * uLevel));
  gl_FragColor = vec4(col * uDim * smoothstep(0.5, 0.3, abs(vUv.x - 0.5)), 1.0);
}`;

// ---- shafts from the lantern of the vault, and the sconces on its piers ----
const BEAM_V = COMMON + `
attribute vec4 iA, iB;
varying vec2 vUv; varying float vFade, vR;
void main(){
  vec3 o = vec3(iA.x, 190.0, iA.y), foot = vec3(iA.z, 0.0, iA.w), dir = foot - o;
  float u = position.y + 0.5;
  vec3 c = o + dir * u;
  vec3 sd = normalize(cross(normalize(dir), normalize(cameraPosition - c)));
  vec3 w = c + sd * position.x * iB.x * (0.35 + 0.65 * u) * 2.0;
  vUv = vec2(position.x * 2.0, u); vR = iB.y;
  vFade = exp(-length(w - cameraPosition) * uFog * 0.5);
  gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.0);
}`;
const BEAM_F = COMMON + `
uniform float uBeam, uChop; varying vec2 vUv; varying float vFade, vR;
void main(){
  float a = exp(-vUv.x * vUv.x * 4.5) * smoothstep(0.0, 0.25, vUv.y) * (0.35 + 0.65 * vUv.y) * smoothstep(1.0, 0.97, vUv.y);
  a *= 0.82 + 0.18 * sin(vUv.y * 19.0 + uTime * 0.5 + vR * 30.0);
  gl_FragColor = vec4((uPrimary * 0.85 + 0.15) * a * vFade * uBeam * uDim * (1.0 - uChop * step(0.5, vR)), 1.0);
}`;
const SCONCE_V = COMMON + `
attribute vec3 iS; uniform float uSconceA, uSconceR;
varying vec2 vUv; varying float vFade, vSide;
void main(){
  float a = iS.x * uSconceA, ca = cos(a), sa = sin(a);
  vec3 c = vec3(sa * uSconceR, iS.y, DZ - ca * uSconceR);
  vec3 side = normalize(cross(vec3(0.0, 1.0, 0.0), cameraPosition - c));
  vec3 w = c + side * position.x * 26.0 + vec3(0.0, position.y * 84.0, 0.0);
  vUv = uv; vSide = iS.x; vFade = exp(-length(w - cameraPosition) * uFog * 0.4);
  gl_Position = projectionMatrix * viewMatrix * vec4(w, 1.0);
}`;
const SCONCE_F = COMMON + `
uniform float uHorn, uSiren; uniform vec3 uColor; varying vec2 vUv; varying float vFade, vSide;
void main(){
  float x = (vUv.x - 0.5) * 26.0, y = vUv.y;
  float bar = exp(-x * x / 7.0) * smoothstep(0.08, 0.3, y) * smoothstep(0.92, 0.7, y);
  float wash = exp(-x * x / 70.0) * exp(-pow((y - 0.5) / 0.3, 2.0)) * 0.3;
  float sweep = 0.5 + 0.5 * sin(uTime * 3.2 - y * 9.0 + vSide * 1.5);
  float lv = uHorn * (0.75 + 0.25 * sin(uTime * 1.9 + vSide * 2.0)) + uSiren * sweep * sweep;
  gl_FragColor = vec4(mix(uColor, vec3(1.0, 0.85, 0.6), 0.25) * (bar * 1.6 + wash) * lv * vFade * uDim, 1.0);
}`;

// ---- dust, which the wash turns to embers ----
const DUST_V = COMMON + `
attribute vec4 aR; uniform float uPx, uEmber;
varying float vA, vHot;
void main(){
  vec3 w = position;
  w.y = mod(position.y + uTime * (0.5 + 1.6 * aR.x) * (1.0 + 2.0 * uEmber), 120.0);
  w.x += sin(uTime * 0.21 + aR.y * 40.0) * 2.5; w.z += cos(uTime * 0.17 + aR.z * 40.0) * 2.5;
  vec4 mv = viewMatrix * vec4(w, 1.0);
  float dist = -mv.z;
  vHot = step(aR.w, 0.12 + 0.88 * uEmber) * uEmber;
  float s = uPx * (0.5 + aR.z) * (150.0 + 220.0 * vHot) / max(dist, 1.0);
  vA = exp(-dist * uFog * 0.6) * smoothstep(1.0, 10.0, dist) * (0.3 + 0.7 * aR.y) * min(1.0, s / 2.5) * 0.7;
  gl_PointSize = clamp(s, 2.5, uPx * 12.0);
  gl_Position = projectionMatrix * mv;
}`;
const DUST_F = `precision highp float; uniform vec3 uPrimary; uniform float uDust, uTime; varying float vA, vHot;
void main(){
  vec2 c = gl_PointCoord - 0.5; float a = exp(-dot(c, c) * 14.0) * smoothstep(0.5, 0.3, length(c));
  vec3 col = mix(uPrimary * 0.6 + 0.1, mix(uPrimary, vec3(1.0, 0.75, 0.35), 0.5) * 2.4, vHot);
  gl_FragColor = vec4(col * a * a * vA * uDust, 1.0);
}`;

const rnd = (seed, i, k) => { const x = Math.sin(i * 127.1 + k * 311.7 + (seed % 9973) * 0.731) * 43758.5453; return x - Math.floor(x); };
const smooth = x => { x = x < 0 ? 0 : x > 1 ? 1 : x; return x * x * (3 - 2 * x); };
const frac = x => x - Math.floor(x);

function create() {
  const group = new THREE.Group();
  const owned = [];   // every geometry and material, for dispose()
  const keep = x => { owned.push(x); return x; };
  const col = { bg: new THREE.Color(), pri: new THREE.Color(), acc: new THREE.Color(), bgT: new THREE.Color(), priT: new THREE.Color(), accT: new THREE.Color(), tmp: new THREE.Color() };
  // One set of numbers for every shader in the world.
  const G = {
    uTime: { value: 0 }, uFog: { value: 0.004 }, uVoid: { value: 0 }, uGlow: { value: 1 }, uDim: { value: 1 },
    uBg: { value: new THREE.Color() }, uPrimary: { value: new THREE.Color() }, uAccent: { value: new THREE.Color() }, uGold: { value: new THREE.Color() }, uReelC: { value: new THREE.Vector3(0, 36, -125) },
    uReelP: { value: [new THREE.Vector4(-40, 36, -125, 32), new THREE.Vector4(40, 36, -125, 32), new THREE.Vector4(0, 88, -145, 0)] },
    uReelS: { value: [new THREE.Vector4(0, 0.8, 1, 0.16), new THREE.Vector4(0, 0.5, 1, -0.16), new THREE.Vector4(0, 0.6, 1, 0)] },
    uReelCol: { value: [new THREE.Color(), new THREE.Color(), new THREE.Color()] },
    uDrop: { value: 0 }, uDropR: { value: 9999 }, uReveal: { value: 0 }, uRevealH: { value: 0 }, uChord: { value: 0 }, uTension: { value: 0 },
    uUnder: { value: 1 }, uWall: { value: 1 }, uBass: { value: 0 }, uBassF: { value: 30 }, uChop: { value: 0 },
  };
  const U = extra => Object.assign({}, G, extra);
  const reelT = new Float32Array(12);       // where the reels are going: x, y, z, radius
  const ang = new Float32Array(3);
  let sig = null, cam = null, ctx = null, aspect = 1.78, first = true, spinIdle = 0, nTape = 1, strikeT = 9;
  let floor, wall, piers, reels, halos, tape, mel, column, beams, sconces, dust;
  const springs = [];
  let FU, WU, PU, RU, TU, MU, CU, BU, SU, DU;

  const setReel = (i, x, y, z, r) => { reelT[i * 4] = x; reelT[i * 4 + 1] = y; reelT[i * 4 + 2] = z; reelT[i * 4 + 3] = r; };
  // Landscape: the two reels side by side. Portrait: one high, one low,
  // as a tape machine stands on end. Odd time: a third, and no two alike.
  function layout() {
    const port = aspect < 0.85, s = sig ? sig.scale || 1 : 1, odd = sig && sig.twist === 'odd';
    if (!port) {
      if (odd) { setReel(0, -46, 33, -125, 33); setReel(1, 31, 28, -120, 24); setReel(2, 12, 82, -150, 17); }
      else { setReel(0, -40, 35 * s, -125, 31 * s); setReel(1, 40, 35 * s, -125, 31 * s); setReel(2, 0, 90, -150, 0); }
    } else if (odd) { setReel(0, -13, 58, -125, 19); setReel(1, 14, 22, -120, 16); setReel(2, 15, 92, -150, 11); }
    else { setReel(0, -13, 60 * s, -125, 20 * s); setReel(1, 14, 24 * s, -125, 20 * s); setReel(2, 0, 100, -150, 0); }
    if (first) for (let i = 0; i < 3; i++) G.uReelP.value[i].set(reelT[i * 4], reelT[i * 4 + 1], reelT[i * 4 + 2], reelT[i * 4 + 3]);
  }

  function init(c) {
    ctx = c; cam = c.camera; aspect = c.aspect || 1.78;
    const seed = c.seed || 1, budget = c.tier.budget;
    const add = { blending: THREE.AdditiveBlending, depthWrite: false, transparent: true };
    const quad = keep(new THREE.PlaneGeometry(1, 1));
    const inst = (base, n, attrs) => {
      const g = keep(new THREE.InstancedBufferGeometry());
      g.index = base.index;
      for (const k in base.attributes) g.setAttribute(k, base.attributes[k]);
      for (const k in attrs) g.setAttribute(k, new THREE.InstancedBufferAttribute(attrs[k][0], attrs[k][1]));
      g.instanceCount = n;
      return g;
    };
    const mesh = (g, m, order) => { const x = new THREE.Mesh(g, keep(m)); x.frustumCulled = false; x.renderOrder = order; group.add(x); return x; };

    // ---- the wall of the vault ----
    wall = mesh(keep(new THREE.CylinderGeometry(WALL_R, WALL_R, 520, 72, 1, true)), new THREE.ShaderMaterial({
      vertexShader: WORLD_V, fragmentShader: WALL_F, side: THREE.BackSide, depthWrite: false,
      uniforms: U({ uApproach: { value: 0 }, uSigh: { value: 0 }, uDrone: { value: 0 } }),
    }), -10);
    wall.position.set(0, 250, DZ); WU = wall.material.uniforms;

    // ---- the floor ----
    floor = mesh(keep(new THREE.PlaneGeometry(900, 900)), new THREE.ShaderMaterial({
      vertexShader: WORLD_V, fragmentShader: FLOOR_F,
      uniforms: U({
        uSpin: { value: 0 }, uGroove: { value: 1 }, uDimR: { value: 99 }, uKick: { value: 0 }, uKickR: { value: 0 }, uKickW: { value: 1.4 }, uCrack: { value: 0 },
        uPerc: { value: 0 }, uPercR: { value: 0 }, uPercP: { value: new THREE.Vector2() }, uBassAmp: { value: 0 }, uBassK: { value: 9 }, uHat: { value: 0 },
        uEcho: { value: 0 }, uEchoR: { value: -99 }, uEchoGap: { value: 10 }, uLabel: { value: 0 }, uMarch: { value: 0 }, uBeat: { value: 0 }, uSheen: { value: 1 },
        uShadow: { value: 0 }, uSpot: { value: 0 }, uRim: { value: 1 }, uKey: { value: new THREE.Vector3(0, 90, DZ) },
        uSpotP: { value: [new THREE.Vector3(), new THREE.Vector3(), new THREE.Vector3()] },
      }),
    }), -5);
    floor.rotation.x = -Math.PI / 2; floor.position.set(0, 0, DZ); FU = floor.material.uniforms;

    // ---- the piers ----
    const np = budget < 0.5 ? 20 : budget < 0.9 ? 26 : 34;
    const pa = new Float32Array(np * 4);
    for (let i = 0; i < np; i++) { pa[i * 4] = (i + 0.5) / np * Math.PI * 2; pa[i * 4 + 1] = PIER_R + (rnd(seed, i, 1) - 0.5) * 6; pa[i * 4 + 2] = 9 + rnd(seed, i, 2) * 3; pa[i * 4 + 3] = rnd(seed, i, 3); }
    piers = mesh(inst(keep(new THREE.CylinderGeometry(0.5, 0.5, 1, 20, 1, true)), np, { iPier: [pa, 4] }), new THREE.ShaderMaterial({ vertexShader: PIER_V, fragmentShader: PIER_F, uniforms: U({}) }), -4);
    PU = piers.material.uniforms;

    // ---- the springs ----
    const perTurn = budget < 0.5 ? 10 : budget < 0.9 ? 14 : 18, around = budget < 0.5 ? 6 : 8, turns = 52;
    const sg = keep(new THREE.PlaneGeometry(1, 1, turns * perTurn, around));
    for (let i = 0; i < 3; i++) {
      const z = -58 - i * 26, y = 70 + i * 5, skew = (rnd(seed, i, 11) - 0.5) * 36;
      const m = mesh(sg, new THREE.ShaderMaterial({
        vertexShader: SPRING_V, fragmentShader: SPRING_F,
        uniforms: U({
          uA: { value: new THREE.Vector3(-92, y + rnd(seed, i, 12) * 8, z + skew) }, uB: { value: new THREE.Vector3(92, y + rnd(seed, i, 13) * 8, z - skew) },
          uSag: { value: 22 - i * 2.5 }, uPh: { value: i * 2.1 + rnd(seed, i, 14) }, uTurns: { value: turns }, uCoil: { value: 2.7 }, uWire: { value: 0.62 },
          uStrike: { value: 0 }, uStrikeT: { value: 0 }, uShiver: { value: 0 }, uMolten: { value: 0 }, uGlint: { value: 0 }, uSpring: { value: 1 },
        }),
      }), -3);
      springs.push(m);
    }

    // ---- the tape ----
    nTape = budget < 0.5 ? 10 : budget < 0.9 ? 14 : 20;
    const ta = new Float32Array(nTape * 4), tb = new Float32Array(nTape * 4);
    for (let i = 0; i < nTape; i++) { for (let k = 0; k < 4; k++) { ta[i * 4 + k] = rnd(seed, i, 20 + k); tb[i * 4 + k] = rnd(seed, i, 30 + k); } ta[i * 4] = (i * 11 % nTape + 0.2 + 0.6 * rnd(seed, i, 20)) / nTape; }
    // The first is the one a bare room keeps: long, low and down the middle.
    ta[0] = 0.8; ta[1] = 0.5; ta[2] = 0.45; ta[3] = 0.1; tb[0] = 0.5; tb[1] = 0.8; tb[2] = 0.85; tb[3] = 0.5;
    tape = mesh(inst(keep(new THREE.PlaneGeometry(1, 1, budget < 0.5 ? 56 : 88, 1)), nTape, { iA: [ta, 4], iB: [tb, 4] }), new THREE.ShaderMaterial({
      vertexShader: TAPE_V, fragmentShader: TAPE_F, side: THREE.DoubleSide, ...add,
      uniforms: U({
        uReach: { value: 1 }, uTall: { value: 1 }, uLift: { value: 0 }, uSlack: { value: 0 }, uWave: { value: 1 }, uFlutter: { value: 0 }, uTwist: { value: 1 }, uWidth: { value: 7 },
        uOdd: { value: 0 }, uLean: { value: 0 }, uUnspool: { value: 0 }, uStep: { value: 0 }, uPulse: { value: 0 }, uPulseU: { value: -9 }, uPulseGap: { value: 0.2 },
        uRunaway: { value: 0 }, uDissolve: { value: 0 }, uTrace: { value: 1 }, uFreeze: { value: 0 }, uSplit: { value: 0 },
      }),
    }), 3);
    TU = tape.material.uniforms;

    // ---- the reels, and the light behind them ----
    halos = mesh(inst(quad, 3, { iReel: [new Float32Array([0, 1, 2]), 1] }), new THREE.ShaderMaterial({ vertexShader: HALO_V, fragmentShader: HALO_F, uniforms: U({}), ...add }), 1);
    reels = mesh(inst(quad, 6, { iReel: [new Float32Array([0, 1, 2, 0, 1, 2]), 1], iLayer: [new Float32Array([0, 0, 0, 1, 1, 1]), 1] }), new THREE.ShaderMaterial({
      vertexShader: REEL_V, fragmentShader: REEL_F, transparent: true, depthWrite: false, uniforms: U({}),
    }), 2);
    RU = reels.material.uniforms;

    // ---- the visitors' lights ----
    mel = mesh(keep(new THREE.PlaneGeometry(1, 1, 120, 1)), new THREE.ShaderMaterial({ vertexShader: MEL_V, fragmentShader: MEL_F, uniforms: U({ uLevel: { value: 0 } }), ...add, side: THREE.DoubleSide }), 5);
    mel.visible = false; MU = mel.material.uniforms;
    column = mesh(quad, new THREE.ShaderMaterial({ vertexShader: COL_V, fragmentShader: COL_F, uniforms: { uPrimary: G.uPrimary, uTime: G.uTime, uDim: G.uDim, uLevel: { value: 0 }, uCrack: { value: 0 }, uColW: { value: 22 } }, ...add }), 4);
    CU = column.material.uniforms;
    const ba = new Float32Array(12), bb = new Float32Array(12);
    for (let i = 0; i < 3; i++) {
      const a = (i - 1) * 1.9 + rnd(seed, i, 41) * 0.8, r = 8 + rnd(seed, i, 42) * 20;
      const fx = Math.sin(a) * r, fz = DZ + Math.cos(a) * r * 0.8 - 6;
      ba[i * 4] = fx * 0.3 + (i - 1) * 18; ba[i * 4 + 1] = fz - 30 - rnd(seed, i, 43) * 40; ba[i * 4 + 2] = fx; ba[i * 4 + 3] = fz;
      bb[i * 4] = 7 + rnd(seed, i, 44) * 4; bb[i * 4 + 1] = rnd(seed, i, 45);
      FU.uSpotP.value[i].set(fx, bb[i * 4] * 1.1, fz);
    }
    beams = mesh(inst(quad, 3, { iA: [ba, 4], iB: [bb, 4] }), new THREE.ShaderMaterial({ vertexShader: BEAM_V, fragmentShader: BEAM_F, uniforms: U({ uBeam: { value: 0 } }), ...add, side: THREE.DoubleSide }), 3);
    BU = beams.material.uniforms;
    sconces = mesh(inst(quad, 2, { iS: [new Float32Array([-1, 40, 0, 1, 40, 0]), 3] }), new THREE.ShaderMaterial({
      vertexShader: SCONCE_V, fragmentShader: SCONCE_F, uniforms: U({ uHorn: { value: 0 }, uSiren: { value: 0 }, uColor: { value: new THREE.Color() }, uSconceA: { value: 0.6 }, uSconceR: { value: PIER_R - 8 } }), ...add,
    }), 5);
    sconces.visible = false; SU = sconces.material.uniforms;

    // ---- dust ----
    const nd = Math.max(260, Math.round(1100 * budget));
    const dg = keep(new THREE.BufferGeometry());
    const dp = new Float32Array(nd * 3), dr = new Float32Array(nd * 4);
    for (let i = 0; i < nd; i++) {
      dp[i * 3] = (rnd(seed, i, 61) - 0.5) * 200; dp[i * 3 + 1] = rnd(seed, i, 62) * 120; dp[i * 3 + 2] = 30 - rnd(seed, i, 63) * 190;
      for (let k = 0; k < 4; k++) dr[i * 4 + k] = rnd(seed, i, 64 + k);
    }
    dg.setAttribute('position', new THREE.BufferAttribute(dp, 3)); dg.setAttribute('aR', new THREE.BufferAttribute(dr, 4));
    dust = new THREE.Points(dg, keep(new THREE.ShaderMaterial({ vertexShader: DUST_V, fragmentShader: DUST_F, uniforms: U({ uPx: { value: 1 }, uDust: { value: 0.4 }, uEmber: { value: 0 } }), ...add })));
    dust.frustumCulled = false; dust.renderOrder = 6; group.add(dust); DU = dust.material.uniforms;

    applySignature(c.signature);
  }

  function applySignature(s) {
    sig = s || { bg: '#070605', primary: '#e89b3c', accent: '#38b87c', fog: 0.5, pace: 1, scale: 1, bloom: 1, twist: '' };
    col.bgT.set(sig.bg); col.priT.set(sig.primary); col.accT.set(sig.accent);
    if (sig.mixWith) { col.bgT.lerp(col.tmp.set(sig.mixWith.bg), sig.mix); col.priT.lerp(col.tmp.set(sig.mixWith.primary), sig.mix); col.accT.lerp(col.tmp.set(sig.mixWith.accent), sig.mix); }
    layout();
    if (first) { col.bg.copy(col.bgT); col.pri.copy(col.priT); col.acc.copy(col.accT); first = false; }
    if (tape) tape.geometry.instanceCount = sig.twist === 'sparse' ? 1 : nTape;
  }

  function resize(w, h) { aspect = w / h; layout(); if (dust) DU.uPx.value = Math.max(1, h / 700); }

  function update(fs, dt) {
    const F = fs.future, X = fs.fx, N = fs.notes, L = fs.live, V = F.visitors, tw = sig.twist, red = ctx.reduced;
    const k = 1 - Math.exp(-dt / 0.9);
    col.bg.lerp(col.bgT, k); col.pri.lerp(col.priT, k); col.acc.lerp(col.accT, k);
    // The key turns the light a little, before the change lands.
    const hue = (F.harmonicHue * 0.5 + (F.chordIndex % 3 - 1) * 3) / 360;
    G.uBg.value.copy(col.bg);
    G.uPrimary.value.copy(col.pri).offsetHSL(hue, 0, 0.03 * F.major);
    // A pale light is held to what an amber one gives: the room stays dark.
    const pc = G.uPrimary.value, lum = 0.2126 * pc.r + 0.7152 * pc.g + 0.0722 * pc.b;
    if (lum > 0.4) pc.multiplyScalar(0.55 / (lum + 0.15));
    G.uAccent.value.copy(col.acc).offsetHSL(hue * 0.6, 0, 0);
    G.uGold.value.copy(G.uPrimary.value).lerp(col.tmp.setRGB(1, 0.84, 0.58), 0.4);
    const still = fs.standby, quiet = F.airlockVoid, ten = F.buildTension, imp = F.dropImpact, breath = F.preDropBreath, wash = F.washDissolve;
    const inB = F.inBreakdown * (1 - ten), sps = fs.stepSec, scale = sig.scale || 1, pace = sig.pace || 1, soft = (sig.bloom || 1) > 1.2 ? 1 : 0;
    const sparse = tw === 'sparse' ? 1 : 0, split = tw === 'split' ? 1 : 0, odd = tw === 'odd' ? 1 : 0, port = aspect < 0.85;
    const open = Math.max(imp, 0.5 * F.peak);
    G.uTime.value = fs.t;
    G.uVoid.value = quiet;
    G.uDim.value = (1 - 0.965 * quiet) * (1 - 0.3 * still);
    G.uTension.value = ten;
    G.uChop.value = X.spaceChop;

    // ---- the air ----
    const fog = 0.0024 + 0.0052 * (sig.fog === undefined ? 0.5 : sig.fog);
    G.uFog.value = fog * (1 + 0.8 * X.recede + 0.5 * wash + 0.25 * X.cloudFreeze + 0.12 * Math.sin(fs.t * 0.4) * still - 0.3 * imp + 0.25 * breath);

    // ---- the reels ----
    // The light behind them gathers through the build, holds its breath,
    // and lets go on the return. The tape goes from the left to the right
    // as the track goes, so the packs say how far in we are.
    const glow = (0.7 + 0.35 * fs.dyn + 0.55 * ten + 1.5 * imp + 0.45 * F.peak + 0.3 * X.swell + 0.25 * X.ghostThrow + 0.2 * L.strip.chamber)
      * (1 - 0.6 * breath * (1 - F.fakeHold)) * (1 - 0.55 * inB) * (1 - 0.6 * wash) * (sparse ? 0.45 : 1);
    G.uGlow.value = glow;
    const kr = 1 - Math.exp(-dt / 0.7), P = G.uReelP.value, S = G.uReelS.value, RC = G.uReelCol.value;
    const flutter = tw === 'flutter' ? 1 + 0.55 * Math.sin(fs.t * 7.3) * Math.sin(fs.t * 2.1) : 1;
    const rate = 0.75 * pace * flutter * (1 + 2.6 * ten + 1.1 * F.peak + 0.8 * imp) * (1 - 0.65 * inB) * (1 - breath) * (1 - 0.9 * smooth((wash - 0.4) / 0.6)) * (1 - quiet);
    const prog = fs.trackProgress, talk = 0.5 + 0.5 * Math.cos(fs.barF * Math.PI);
    for (let i = 0; i < 3; i++) {
      const p = P[i];
      p.x += (reelT[i * 4] - p.x) * kr; p.z += (reelT[i * 4 + 2] - p.z) * kr; p.w += (reelT[i * 4 + 3] - p.w) * kr;
      // Under the brake the machine sags on its mounts.
      p.y += (reelT[i * 4 + 1] - 5 * X.tapeBrake + 1.2 * X.brakeSnap * Math.sin(X.brakeSnap * 12) - p.y) * (first ? 1 : Math.min(1, kr * 4));
      const pack = i === 0 ? 0.88 - 0.42 * prog : i === 1 ? 0.46 + 0.42 * prog : 0.6;
      ang[i] += dt * fs.speed * rate * 0.55 / pack;
      if (ang[i] > 6283.18) ang[i] -= 6283.18;
      S[i].x = ang[i]; S[i].y = pack;
      S[i].w = port ? 0 : i === 0 ? 0.16 : i === 1 ? -0.16 : 0;
    }
    // Call and answer: amber on the left, cyan on the right, and they take turns.
    const pan = X.echoPan * X.echoThrow;
    S[0].z = glow * (split ? 0.3 + 0.9 * talk + 0.5 * N.chordBloom : 1) * (1 - 0.4 * pan);
    S[1].z = glow * (split ? 0.3 + 0.9 * (1 - talk) + 0.8 * V.horn : 1) * (1 + 0.4 * pan);
    S[2].z = glow * (0.7 + 0.5 * N.snareCrack);
    RC[0].copy(G.uPrimary.value); RC[1].copy(split ? G.uAccent.value : G.uPrimary.value); RC[2].copy(odd ? G.uAccent.value : G.uPrimary.value);
    G.uReelC.value.set((P[0].x + P[1].x) * 0.5, (P[0].y + P[1].y) * 0.5, P[0].z);
    G.uChord.value = N.chordBloom * 0.8 + 0.6 * F.chordTurn;

    // ---- the plate ----
    // It turns once a bar, so the step the listener is at says where it is.
    spinIdle += dt * 0.25 * still;
    FU.uSpin.value = (frac(fs.barF) * Math.PI * 2 + spinIdle) % (Math.PI * 2);
    // Eight bars out the grooves go dark from the rim inward; the
    // breakdown leaves the label; the build relights them from the middle.
    const dimApp = DR + 12 - (DR - 10) * F.breakdownApproach;
    const dimBrk = 11 + (DR + 4) * smooth(ten * 1.15);
    FU.uDimR.value = (F.inBreakdown > 0.001 ? dimApp + (dimBrk - dimApp) * F.inBreakdown : dimApp) + 80 * open - 30 * smooth((wash - 0.4) / 0.6) * (1 - open);
    const grooveLv = (0.75 + 0.6 * fs.dyn + 0.9 * ten + 0.7 * F.peak + 0.8 * imp) * (1 - 0.45 * breath) * (1 - 0.5 * wash) * (sig.bloom < 0.7 ? 0.8 : 1);
    FU.uGroove.value = grooveLv;
    FU.uSheen.value = (0.55 + 0.5 * fs.dyn + 0.8 * ten + 0.6 * F.peak + 0.5 * X.sweep + 0.25 * L.subRms) * (1 - 0.3 * breath) * (1 - 0.5 * wash);
    FU.uKey.value.set(Math.sin(X.sweep * 2.4 + fs.t * 0.05) * 70, 90, DZ + 40 - 60 * X.sweep);
    FU.uRim.value = 0.5 + 0.5 * fs.dyn + 0.6 * ten + 0.5 * N.kickImpact * 0.4;
    const rings = tw === 'rings' ? 1 : 0, half = 1 - 0.5 * F.half;
    const ka = N.kickImpact > 0.02 ? -1.1 * Math.log(N.kickImpact) : 90;
    FU.uKick.value = N.kickImpact * (rings ? 1.5 : 0.7) * half;
    FU.uKickR.value = 7 + ka * sps * (rings ? 80 : 62);
    FU.uKickW.value = rings ? 5 : 2.6;
    FU.uBassAmp.value = 0.05 + 0.32 * N.bassHold + 0.1 * L.subRms;
    FU.uBassK.value = 5 + 15 * N.bassPitch;
    FU.uHat.value = N.hatShimmer;
    FU.uMarch.value = tw === 'march' ? (0.5 + 0.9 * N.kickImpact) * (1 - F.inBreakdown) : 0;
    FU.uBeat.value = fs.beatPhase;
    FU.uLabel.value = 0.012 + 0.1 * V.drone + 0.04 * L.subRms + 0.05 * N.bassHold + 0.05 * inB;
    FU.uCrack.value = F.fakeHold;
    FU.uShadow.value = tw === 'low' ? 1 : 0;
    FU.uEcho.value = X.echoThrow; FU.uEchoR.value = X.echoThrow > 0.001 ? 7 + X.echoAge * sps * 34 : -99; FU.uEchoGap.value = 3 * sps * 34;
    // The drum that visits: a ring let fall somewhere on the plate, every beat.
    const bi = Math.floor(fs.stepF / 4), pa = frac(Math.sin(bi * 12.9898) * 43758.5453) * 6.2832, pr = 10 + 24 * frac(Math.sin(bi * 78.233) * 43758.5453);
    const beatAge = fs.beatPhase * 4 * sps;
    FU.uPercP.value.set(Math.cos(pa) * pr, Math.sin(pa) * pr);
    FU.uPerc.value = V.perc * Math.exp(-beatAge * 2.4); FU.uPercR.value = 0.5 + beatAge * (rings ? 30 : 20);
    // The return: a golden ring out of the spindle, over the plate, over
    // the stone, up the piers and up the wall.
    G.uDrop.value = Math.min(1.5, imp * 1.7);
    G.uDropR.value = F.dropAge < 400 ? F.dropAge * sps * 95 : 9999;
    G.uReveal.value = smooth(open) * (1 - 0.5 * wash);
    G.uRevealH.value = F.dropAge < 400 ? -40 + Math.max(0, F.dropAge * sps * 95 - 40) * 2.4 : 900;
    G.uUnder.value = grooveLv * (1 - 0.8 * inB) * (0.7 + 0.5 * N.kickImpact * half);
    G.uWall.value = (0.6 + 0.5 * fs.dyn + 0.5 * F.peak) * (1 - 0.6 * inB) * (1 - 0.4 * breath) * (sparse ? 0.3 : 1) * (tw === 'low' ? 0.7 : 1);
    WU.uApproach.value = Math.max(F.breakdownApproach, 0.8 * wash);
    WU.uSigh.value = V.sigh; WU.uDrone.value = V.drone;

    // ---- the springs ----
    // A strike runs down all three; the snare only shivers them; the
    // return rings them together.
    let strike = X.springStrike;
    if (strike > 0.01) strikeT = -Math.log(strike) / 3.5; else strikeT += dt;
    const dropRing = F.dropAge < 64 ? Math.exp(-F.dropAge * sps * 1.6) * 0.9 : 0;
    if (dropRing > strike) { strike = dropRing; strikeT = F.dropAge * sps; }
    const spot = tw === 'spot' ? 1 : 0;
    for (let i = 0; i < 3; i++) {
      const u = springs[i].material.uniforms;
      u.uStrike.value = red ? strike * 0.3 : strike;
      u.uStrikeT.value = strikeT;
      u.uShiver.value = (0.1 * L.strip.spring + 0.05 * N.hatShimmer + (spot ? 0.28 : 0.13) * N.snareCrack + 0.2 * X.runaway) * (red ? 0.3 : 1);
      u.uMolten.value = Math.max(ten * 1.15, 0.5 * imp, 0.25 * F.peak, 0.35 * X.runaway) * (1 - 0.3 * breath);
      u.uGlint.value = N.snareCrack * (spot ? 1.6 : 0.7) + 0.5 * N.hatShimmer;
      u.uSpring.value = sparse && i !== 1 ? 0.12 : 1;
    }

    // ---- the tape ----
    const stepped = tw === 'stepped' ? 1 : 0, unspool = smooth((wash - 0.35) / 0.65);
    TU.uReach.value = (port ? 1.15 : 1) * (1 - 0.5 * smooth(ten)) * (1 + 0.12 * imp);
    TU.uTall.value = scale > 1.05 ? 1.9 : stepped ? 0.8 : 1;
    TU.uLift.value = F.breakdownApproach * 0.5 + 1.1 * inB + 0.6 * unspool + 0.3 * X.sweep;
    TU.uSlack.value = Math.min(1.6, 0.8 * F.breakdownApproach + 0.8 * inB + 0.9 * X.tapeBrake + 0.3 * still);
    TU.uWave.value = stepped ? 0.12 : soft ? 1.5 : scale > 1.05 ? 1.5 : 1;
    TU.uTwist.value = stepped ? 0 : 1;
    TU.uWidth.value = (soft ? 10 : sparse ? 9 : 7) * (port ? 0.75 : 1);
    TU.uFlutter.value = tw === 'flutter' ? 1 : 0.1 * X.runaway;
    TU.uOdd.value = odd; TU.uSplit.value = split; TU.uStep.value = stepped;
    TU.uLean.value = N.bassSlideLean;
    TU.uUnspool.value = unspool;
    TU.uDissolve.value = unspool;
    G.uBass.value = N.bassHold;
    G.uBassF.value = 14 + 30 * N.bassPitch;
    TU.uTrace.value = (0.35 + 0.5 * fs.dyn + 0.5 * F.peak + 0.6 * ten + 0.5 * X.runaway + 0.5 * N.chordBloom * 0.5) * (1 - 0.6 * inB) * (1 - 0.5 * breath) * (sig.bloom < 0.7 ? 0.75 : 1);
    TU.uPulse.value = Math.max(X.echoThrow, 0.7 * X.runaway);
    TU.uPulseU.value = X.echoThrow > 0.001 ? X.echoAge * sps * 0.4 : X.runaway > 0.01 ? frac(fs.stepF / 12) * 1.3 : -9;
    TU.uPulseGap.value = 3 * sps * 0.4;
    TU.uRunaway.value = X.runaway;
    TU.uFreeze.value = X.cloudFreeze;

    // ---- the visitors, and what stands on the spindle ----
    mel.visible = V.melodica > 0.004;
    if (mel.visible) MU.uLevel.value = V.melodica;
    const horn = Math.max(V.horn, V.siren);
    sconces.visible = horn > 0.004;
    if (sconces.visible) { SU.uHorn.value = V.horn; SU.uSiren.value = V.siren; SU.uColor.value.copy(split ? G.uAccent.value : G.uPrimary.value); SU.uSconceA.value = port ? 0.21 : 0.62; }
    const voice = Math.max(X.micPresence, X.newsPresence, 0.7 * V.voice);
    const colTw = tw === 'column' ? 1 : 0;
    CU.uLevel.value = (colTw ? 0.22 + 0.12 * Math.sin(fs.t * 0.9) : 0.03) + voice * (colTw ? 1.5 : 0.8) * (0.8 + 0.2 * Math.sin(fs.t * 2.3)) + 0.25 * ten + 0.5 * imp;
    CU.uCrack.value = F.fakeHold + 0.6 * breath * (1 - F.fakeHold);
    BU.uBeam.value = (spot ? 1.1 + 0.6 * N.chordBloom + 0.5 * N.snareCrack : 0.07 + 0.1 * F.peak) * (1 - 0.7 * inB) * (1 - 0.6 * breath) * (1 - 0.6 * wash) * (sparse ? 0 : 1);
    FU.uSpot.value = spot ? 1.2 * (1 - 0.7 * inB) : 0.1;
    DU.uDust.value = 0.32 + 0.9 * unspool + 0.35 * X.cloudFreeze + 0.25 * quiet / Math.max(0.05, G.uDim.value) * 0.1 + 0.2 * imp;
    DU.uEmber.value = unspool;

    // ---- the camera ----
    // It stands at the plate's edge and swings a little round it. The
    // build takes it down and in over the grooves, looking up at the
    // reels; the return throws it back and up to see the whole vault.
    const low = tw === 'low' ? 1 : 0, b = smooth(ten), fovBase = port ? 70 : 56;
    const swing = red ? 0 : Math.sin(fs.t * 0.06 * pace) * (port ? 0.16 : rings ? 0.42 : soft ? 0.36 : 0.28) * (1 - 0.8 * b) + 0.02 * N.bassSlideLean;
    let dist = (port ? 96 : 70) * (1 - b) + 37 * b + 9 * inB + (red ? 4 : 13) * smooth(imp) + 7 * F.peak * (1 - imp) + 30 * X.recede + 16 * quiet + 8 * wash;
    if (dist > 138) dist = 138;
    const cyBase = port ? 22 : low ? 4.2 : 12.5;
    const cy = cyBase * (1 - b) + 2.3 * b + 11 * inB + 9 * smooth(imp) + 3 * F.peak * (1 - imp) + 7 * quiet + 4 * wash - 1.6 * F.half * F.peak
      + (red ? 0 : 0.5 * Math.sin(fs.t * 0.23) + 0.2 * N.kickAnticipate - 0.32 * N.kickImpact * half);
    const fov = fovBase - (red ? 3 : 10) * b + (red ? 2 : 15) * imp + 4 * F.peak * (1 - imp) + 5 * X.tapeBrake - 2 * breath;
    if (Math.abs(cam.fov - fov) > 0.001) { cam.fov = fov; cam.updateProjectionMatrix(); }
    cam.position.set(Math.sin(swing) * dist, cy, DZ + Math.cos(swing) * dist);
    const ly = (port ? 26 : low ? 24 : 15) * (1 - b) + 31 * b - 9 * inB - 9 * X.tapeBrake + 5 * imp + 8 * quiet;
    cam.lookAt(Math.sin(swing) * -8, ly, DZ - 62);
    if (!red) cam.rotateZ(0.36 * smooth(F.flip) + 0.012 * Math.sin(fs.t * 0.17) + 0.035 * N.bassSlideLean);
  }

  function dispose() {
    for (const x of owned) x.dispose();
    owned.length = 0; springs.length = 0;
  }

  return { group, init, applySignature, update, resize, dispose };
}

export default { id: 'tape_cathedral', name: 'Tape Cathedral', genre: 'Roots dub', create };
