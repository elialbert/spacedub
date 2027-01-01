// World 08, the tide: a black aperture hanging above a tide of iron
// filings, seen from low across it. Beside the Well of solid things (08)
// and the painted one (08b) for Eli to compare; CRITIQUE.md is the brief.
//
// Three things the other two tie together are decided apart here:
//   - how hard an edge is: every form is a soft one (a fold is a bell, the
//     hole's edge a ramp, a fleck a blurred dot), and the softness dial
//     sets their widths;
//   - how much detail there is: the flecks and the fine folds in the tide
//     are drawn at the pixels of the screen, out of a small texture of
//     soft dots read at the surface's own flowing coordinates, with its
//     mip levels (so what is too far to resolve fades to its average and
//     never crawls);
//   - how sharp it is in motion: what an attack does is a function of its
//     AGE (the director's events), worked out every frame of the display,
//     so a kick's trough is there on the first frame after it sounds.
//
// The picture, far to near:
//   - the aperture, off centre, with light on one side of its rim only;
//     rays that pass it are bent toward it once, which lifts the far side
//     of the tide up behind it;
//   - the tide: a plane round the hole's foot. Two unequal broken streams
//     go round, with a dark lane between them that nothing fills, and a
//     basin under the hole;
//   - a near fold: a raised swell of the outer stream that crosses the
//     bottom of the frame and runs off one side. It is a real height: the
//     ray is stepped through its band, so it has a silhouette and can
//     rise in front of the hole.
//
// What the music does (each is one verb, and shows without colour):
//   kick      a dimple that snaps into a trough in the fold; a ridge runs out from it
//   bass      its note slides the fold sideways and deepens the basin; a held note keeps the fold taut
//   snare     parts a fan of the fold's material, which closes slowly
//   hats      catch small patches along the crest
//   chord     turns the light (the flecks that glint, the lit side of the rim)
//   visitor   colour let in at one side, carried round the hole by the flow
//   throw     smaller copies of the parting, stepping away across the lane
//   build     the fold rises until it almost covers the hole; the breath holds it there
//   fake      one slit opens in the fold and shuts
//   return    the fold drops and one wave crosses the basin; behind it a second
//             current, going the other way, shows in the foreground and stays
//
// The small canvas (canvas.js) keeps only what must last and travel: the
// warmth an attack leaves, and a visitor's colour. It is stepped sixty
// times a second whatever the display does, and the view carries it
// forward by the part of a step left over.
//
// Nothing is allocated in update().
import * as THREE from '../three.js';
import { tail, KICK, SNARE, HAT, CHORD, ECHO } from '../director.js';

const RIN = 0.8, RMAX = 40;
const SHARED = `
#define TAU 6.2831853
#define LRIN ${Math.log(RIN).toFixed(5)}
#define LSPAN ${Math.log(RMAX / RIN).toFixed(5)}
// Where things are, by the log of the radius: the inner stream, the
// outer one (the fold's), the second current nearest the eye, the lane.
uniform vec4 uLay;
// How fast the tide goes round at a radius: quicker toward the hole, and
// beyond the outer stream the other way.
float omK(float lr){ return (0.06 + exp(-0.9 * max(lr, 0.0))) * (1.0 - 1.5 * smoothstep(uLay.z - 0.11, uLay.z - 0.04, lr)); }
float nearK(float lr){ return smoothstep(uLay.w + 0.1, uLay.y - 0.1, lr); }
float inK(float lr){ return 0.02 + 0.3 * exp(-1.2 * max(lr, 0.0)); }
float sq(float x){ return x * x; }
float band(float x, float at, float w){ return exp(-sq((x - at) / w)); }`;

// One step of the canvas: vUv.x the angle, vUv.y the log of the radius.
// r: what was left (material), g: warmth, b: material times its colour.
const ADVECT = `precision highp float; varying vec2 vUv;
uniform sampler2D tPrev; uniform vec2 uTexel; uniform float uDt, uFloor;
uniform float uOmega, uBassOm, uIn, uKeepD, uKeepH, uSeed;
uniform vec4 uSA[8], uSB[8];
${SHARED}
void main(){
  float th = vUv.x * TAU, lr = vUv.y * LSPAN + LRIN, r = exp(lr);
  float om = uOmega * omK(lr) + uBassOm * nearK(lr);
  vec2 back = vUv - vec2(om / TAU, -uIn * inK(lr) / LSPAN) * uDt;
  vec4 c = texture2D(tPrev, back) * step(0.0, back.y) * step(back.y, 1.0);
  c.rb *= uKeepD; c.g *= uKeepH;
  c.rgb = max(c.rgb - uFloor * min(1.0, uDt * 20.0), 0.0);
  vec2 P = r * vec2(cos(th), sin(th));
  for (int i = 0; i < 8; i++) {
    vec4 a = uSA[i], b = uSB[i];
    float d = length(P - a.xy) - a.z, g = exp(-d * d / (a.w * a.w));
    c.r += b.x * g; c.g += b.y * g; c.b += b.x * b.z * g;
  }
  c.rgb *= smoothstep(0.0, 0.03, vUv.y) * (1.0 - smoothstep(0.97, 1.0, vUv.y));
  if (uSeed > 0.5) c = vec4(0.0);
  gl_FragColor = vec4(min(c.rgb, vec3(6.0)), 1.0);
}`;

const VIEW = `precision highp float; varying vec2 vUv;
uniform sampler2D tCanvas, tFleck;
uniform float uAspect, uFov, uYh, uLens, uSoft, uDetail, uOct2, uGain, uVoid, uT, uResid, uOmega, uBassOm, uIn;
uniform float uAntic, uLightAz, uChord, uRing, uSlit, uFrost, uWash, uWobPh, uBgAmt, uWnorm, uFlat;
uniform int uSteps;
uniform vec3 uO, uFwd, uRight, uUp, uBg, uPale, uPrimary, uAccent, uTint2;
uniform vec2 uCentre, uF2, uR2, uKickAt, uFt;
uniform vec4 uFold, uFold2, uBasin, uStream, uWave, uMean;
uniform vec4 uWin[2], uWoff[2];
uniform vec4 uKick[4], uSnare[3], uHat[4], uEcho[4];
${SHARED}
// A colour turned round the grey axis: what makes a fleck iridescent.
vec3 turn(vec3 c, float a){ vec3 k = vec3(0.57735); float cs = cos(a); return c * cs + cross(k, c) * sin(a) + k * dot(k, c) * (1.0 - cs); }
vec3 drift(float f){ f = clamp(f, 0.0, 1.0); return f < 0.5 ? mix(uPrimary, uTint2, f * 2.0) : mix(uTint2, uAccent, f * 2.0 - 1.0); }

// ---- the near surface, in the eye's own frame on the ground ----
// uw.x: how far ahead of the eye's foot; uw.y: how far to its right.
float crestU(float w){ return uFold.x + uFold.y * (w - uFold2.x) + 0.35 * sin(w * 0.55 + uT * 0.13); }
float foldH(vec2 uw){
  float d = (uw.x - crestU(uw.y)) / uFold.w;
  float amp = uFold.z * (1.0 + uFold2.w * sin(uw.y * 1.5 + uWobPh));
  // (The fake's slit: the fold let down over a short stretch.)
  amp *= 1.0 - uFold2.y * exp(-sq((uw.y - uFold2.z) / 0.5));
  return amp * exp(-d * d);
}
float rippleH(vec2 uw){
  vec2 a = uw - uKickAt;
  float h = -0.1 * uAntic * exp(-dot(a, a) / 0.5);
  for (int i = 0; i < 4; i++) {
    vec4 k = uKick[i];
    if (k.w <= 0.0) continue;
    float d = length(uw - k.xy), rr = 3.2 * k.z;
    // The trough where it lands, and the ridge that runs out from it.
    h += k.w * (-0.55 * exp(-k.z / 0.26) * exp(-d * d / 1.1) + 0.3 * exp(-k.z / 0.7) * (1.0 - exp(-k.z / 0.05)) * exp(-sq((d - rr) / (0.5 + 0.22 * k.z))));
  }
  h += uWave.w * exp(-sq((length(uw - uWave.xy) - uWave.z) / (0.6 + 0.08 * uWave.z)));
  return h * (1.0 - uFlat);
}
float nearH(vec2 uw){ return foldH(uw) + rippleH(uw); }

// ---- the tide's light at a place on it ----
// P: the place (the hole's foot is the origin). gx, gy: how its angle and
// log radius change across a pixel, for reading the fleck texture at the
// right mip level across the seam where the angle wraps.
vec3 shade(vec2 P, float dist, float farK, vec2 gx, vec2 gy, vec3 rd){
  float r = max(length(P), 1e-3), lr = log(r), th = atan(P.y, P.x);
  vec2 uw = vec2(dot(P - uO.xz, uF2), dot(P - uO.xz, uR2));
  // The slope of the near surface, for the light.
  vec3 n = vec3(0.0, 1.0, 0.0);
  float crest = 0.0, rip = 0.0, heap = 0.0, spill = 0.0;
  if (farK < 0.5 && dist < 26.0) {
    float e = 0.12, h0 = nearH(uw);
    vec2 g = vec2(nearH(uw + vec2(e, 0.0)) - h0, nearH(uw + vec2(0.0, e)) - h0) / e;
    n = normalize(vec3(-(g.x * uF2.x + g.y * uR2.x), 1.0, -(g.x * uF2.y + g.y * uR2.y)));
    float dc = (uw.x - crestU(uw.y)) / uFold.w;
    crest = exp(-sq(dc / 0.55));
    // The fold is where the outer stream is heaped: thin to either side of it.
    // (A fold that has risen is heaped wider: its near side is what is seen.)
    heap = exp(-dc * dc / sq(max(1.0, uFold.z / 0.5)));
    // The light the fake's slit lets through, down the near side.
    spill = uSlit * exp(-sq(dc + 0.8) / 3.0) * exp(-sq((uw.y - uFold2.z) / (0.7 + 0.25 * max(-dc, 0.0))));
    rip = rippleH(uw);
  }
  // What the canvas kept, carried forward by the part of a step since.
  float v = (lr - LRIN) / LSPAN, om = uOmega * omK(lr) + uBassOm * nearK(lr);
  vec2 fuv = vec2(th / TAU - om * uResid / TAU, clamp(v + uIn * inK(lr) * uResid / LSPAN, 0.0, 1.0));
  // (Four readings a texel apart: close to the eye one texel of the canvas
  // is many pixels, and a single reading shows its squares.)
  vec4 fld = 0.25 * (texture2D(tCanvas, fuv + uFt * vec2(0.8, 0.5)) + texture2D(tCanvas, fuv + uFt * vec2(-0.5, 0.8)) + texture2D(tCanvas, fuv - uFt * vec2(0.8, 0.5)) + texture2D(tCanvas, fuv - uFt * vec2(-0.5, 0.8)));
  fld *= step(0.0, v) * step(v, 1.0);

  // The flecks: the texture read at the flowing coordinates, twice, each
  // reading started afresh in its turn before the flow has sheared it far.
  // (Each reading's grid is turned a little, by whole numbers so that it
  // still meets itself where the angle wraps: seen this low, a grid that
  // lay along the flow would show its rows.)
  const vec2 S0 = vec2(3.0, 4.5) / TAU;
  const mat2 M1 = mat2(10.0, 4.0, -4.0, 10.0) / TAU, M2 = mat2(31.0, -12.0, 12.0, 31.0) / TAU;
  vec4 a0 = vec4(0.0), a1 = vec4(0.0), a2 = vec4(0.0);
  for (int k = 0; k < 2; k++) {
    vec4 W = uWin[k];
    vec2 q = vec2(th - W.x * omK(lr) - W.z * nearK(lr), lr + W.y * inK(lr));
    a0 += W.w * textureGrad(tFleck, q * S0 + uWoff[k].xy, gx * S0, gy * S0);
    a1 += W.w * textureGrad(tFleck, M1 * q + uWoff[k].zw, M1 * gx, M1 * gy);
    if (uOct2 > 0.0) a2 += W.w * textureGrad(tFleck, M2 * q + uWoff[k].yx, M2 * gx, M2 * gy);
  }
  // (Two readings at a half each are flatter than either: put back the contrast.)
  a0 = uMean + (a0 - uMean) / uWnorm; a1 = uMean + (a1 - uMean) / uWnorm; a2 = uOct2 > 0.0 ? uMean + (a2 - uMean) / uWnorm : uMean;
  // Seen edge on, a fleck is a line: there the tide is its average.
  float wash = max(0.8 * uWash, 1.0 - smoothstep(0.035, 0.15, -rd.y));
  float fl = mix(max(a1.r, 0.0) + 0.7 * uOct2 * max(a2.r, 0.0), uMean.r * 1.5, wash) * uDetail + uMean.r * (1.0 - uDetail);
  float id = a1.r > 0.08 ? a1.g : a2.g;
  float cluster = smoothstep(0.34, 0.7, a0.b), fil = mix(a0.a, a1.a, 0.45);

  // The streams, the lane between them, and what the attacks part.
  float lane = band(lr, uLay.w, 0.17);
  float eA = uStream.x * band(lr, uLay.x, 0.27) * smoothstep(0.28, 0.6, a0.b + 0.25 * sin(th * 2.0 - uT * 0.05));
  float eB = uStream.y * band(lr, uLay.y, 0.2 * uBasin.z) * (0.45 + 0.55 * smoothstep(0.22, 0.55, a0.a));
  // The second current shows behind the return's wave and not ahead of it.
  float shown = uWave.z > 60.0 ? 1.0 : 1.0 - smoothstep(uWave.z - 1.5, uWave.z, length(uw - uWave.xy));
  float eC = uStream.z * band(lr, uLay.z, 0.06) * smoothstep(0.3, 0.6, 1.0 - a0.b) * shown;
  float open = 0.0, lip = 0.0, glint = 0.0;
  for (int i = 0; i < 3; i++) {
    vec4 s = uSnare[i];
    if (s.w <= 0.0) continue;
    // A fan from a place on the crest, opening away from the eye.
    vec2 a = uw - vec2(crestU(s.x) - 0.5 * uFold.w, s.x);
    float side = s.y, along = a.x * 0.94 + a.y * side * 0.34, across = a.y * 0.94 - a.x * side * 0.34;
    float len = 3.4 * s.w * (1.0 - exp(-s.z / 0.05)), hw = 0.14 + 0.42 * max(along, 0.0);
    float m = smoothstep(-0.1, 0.3, along) * (1.0 - smoothstep(0.6 * len, len + 0.01, along));
    float o = s.w * (1.0 - exp(-s.z / 0.02)) * exp(-s.z / 1.1) * m;
    open = max(open, o * (1.0 - smoothstep(0.55 * hw, hw, abs(across))));
    lip += o * exp(-s.z / 0.22) * exp(-sq((abs(across) - hw) / (0.12 + 0.1 * uSoft)));
  }
  for (int i = 0; i < 4; i++) {
    vec4 e = uEcho[i];
    if (e.w <= 0.0) continue;
    // A throw's repeat: the same parting, smaller, further across the lane.
    vec2 a = uw - e.xy;
    float size = 0.75 * pow(0.9, e.z), d = length(a), age = fract(e.w) * 4.0, str = floor(e.w) / 100.0;
    float o = str * (1.0 - exp(-age / 0.03)) * exp(-age / 0.9);
    open = max(open, 0.85 * o * exp(-d * d / (size * size)));
    lip += 0.8 * o * exp(-age / 0.4) * exp(-sq((d - size) / (0.14 + 0.1 * uSoft)));
  }
  for (int i = 0; i < 4; i++) {
    vec4 hcat = uHat[i];
    if (hcat.w <= 0.0) continue;
    vec2 a = uw - vec2(crestU(hcat.x), hcat.x);
    glint += hcat.w * exp(-hcat.z / 0.085) * exp(-dot(a, a) / 0.4);
  }
  float kg = 0.0;
  for (int i = 0; i < 4; i++) { vec4 k = uKick[i]; if (k.w > 0.0) { vec2 a = uw - k.xy; kg += k.w * exp(-k.z / 0.25) * exp(-dot(a, a) / 0.9); } }

  float base = eA + eB + eC;
  // (Ahead of the fold the outer stream is heaped on it; behind the hole
  // it lies as it fell.)
  eB *= mix(0.1 + 1.25 * heap, 0.8, max(farK, smoothstep(20.0, 28.0, dist)));
  base = eA + eB + eC;
  float dens = (base + fld.r) * (1.0 - open);
  // The lane is kept dark whatever is laid on it.
  dens *= 1.0 - 0.93 * lane * uStream.w;
  // Thin: a haze with flecks in it. Thick: it hides itself and deepens.
  float fine = smoothstep(0.35, 0.9, a1.a);
  float body = 0.04 + 0.45 * fil * fil * fine + (0.25 + 0.75 * cluster) * (3.2 * fl + 0.4 * fine);
  float lum = 1.0 - exp(-1.5 * dens * body);
  lum /= 1.0 + 0.35 * dens * dens;
  // Colour by thickness, by the fleck, and by which stream it is.
  // The light, low and from one side; it turns with the chord.
  vec3 L = normalize(vec3(cos(uLightAz), 0.5, sin(uLightAz)));
  float hue = 0.12 + 0.3 * id + 0.22 * dens + 0.3 * eA / (base + 0.05) + 0.2 * fil;
  vec3 col = drift(hue);
  col = max(turn(col, 1.5 * (id - 0.5) * fl + 0.7 * (dot(n, L) - 0.45)), vec3(0.0));
  col = mix(col, mix(uAccent, uTint2, 0.35 + 0.3 * id), clamp(eC / (base + 0.05) + fld.b / (fld.r + base + 0.05), 0.0, 1.0));
  float diff = 0.3 + 1.1 * clamp(dot(n, L) * 1.5, 0.0, 1.6);
  // Each fleck glints when the light comes round to it.
  float spark = fl * pow(0.5 + 0.5 * cos(TAU * id * 3.0 + 2.0 * (uLightAz - th)), 7.0);
  col = col * lum * diff * 0.85 + uPale * spark * lum * (0.3 + 0.4 * uChord * farK);
  // What is fresh is pale and what is old has cooled: the warmth an attack
  // left, on the flecks that are there.
  float heat = fld.g + 2.6 * max(rip, 0.0) + kg * (0.9 + 0.4 * uFlat);
  float lit = 0.2 + 0.8 * cluster * (0.35 + fl);
  col += mix(drift(hue + 0.2), uPale, clamp(heat * 0.6, 0.0, 0.85)) * 0.6 * min(heat, 1.5) * lit * (0.35 + 0.65 * min(1.0, dens * 2.0 + 0.3));
  col += uPale * (lip * (0.25 + fl) + glint * cluster * (0.3 + 2.2 * fl)) * (0.3 + min(1.0, base * 1.5));
  // The fold's crest against the hole's light, and the light through the slit.
  col += mix(uPale, uAccent, 0.5) * (crest * 0.12 * uRing * (1.0 + 7.0 * (uLens - 1.0)) * (0.3 + fl) + 1.3 * spill * (0.25 + 0.75 * cluster * (0.3 + fl))) * min(1.0, base + 0.25);
  col *= 0.8 + 0.8 * uChord * farK;
  // The fold's own outline is a ramp: where the surface turns away from
  // the eye it goes dark before it ends.
  col *= mix(1.0, smoothstep(0.0, 0.1 + 0.25 * uSoft, dot(n, -rd)), heap);
  // Far away it goes into the air.
  return col * exp(-0.012 * dist) * (1.0 - smoothstep(0.82, 1.0, v));
}

void main(){
  vec2 p = (vUv - 0.5) * vec2(uAspect, 1.0) / min(uAspect, 1.0) - uCentre;
  vec3 rd = normalize(uFwd + (p.x * uRight + p.y * uUp) * uFov);
  vec2 d2 = vec2(dot(rd.xz, uF2), dot(rd.xz, uR2));
  // ---- the near fold: the ray stepped through its band ----
  float tHit = -1.0;
  float tPlane = rd.y < -1e-4 ? -uO.y / rd.y : 1e5;
  float q = d2.x - uFold.y * d2.y, B = 2.4 * uFold.w + 0.5, c0 = uFold.x - uFold.y * uFold2.x;
  float maxH = uFold.z * (1.0 + abs(uFold2.w)) + 0.3;
  if (q > 1e-4) {
    float ta = max((c0 - B) / q, 0.0), tb = min((c0 + B) / q, tPlane);
    if (tb > ta && min(uO.y + rd.y * ta, uO.y + rd.y * tb) < maxH) {
      float tp = ta, fp = uO.y + rd.y * ta - nearH(d2 * ta), dtm = (tb - ta) / float(uSteps);
      float lo = ta, hi = -1.0, tm = ta, fm = fp;
      if (fp < 0.0) tHit = ta;
      else {
        for (int i = 0; i < 12; i++) {
          if (i >= uSteps) break;
          float t = tp + dtm, f = uO.y + rd.y * t - nearH(d2 * t);
          if (f < 0.0) { lo = tp; hi = t; break; }
          if (f < fm) { fm = f; tm = t; }
          tp = t; fp = f;
        }
        // A ray that only grazes the fold can pass between two steps: look
        // closer round the nearest it came, so the fold's outline is a
        // curve and not the steps' staircase.
        if (hi < 0.0) {
          float hstep = 0.5 * dtm;
          for (int j = 0; j < 4; j++) {
            float t1 = tm - hstep, t2 = tm + hstep;
            float f1 = uO.y + rd.y * t1 - nearH(d2 * t1), f2 = uO.y + rd.y * t2 - nearH(d2 * t2);
            if (f1 < fm) { fm = f1; tm = t1; }
            if (f2 < fm) { fm = f2; tm = t2; }
            hstep *= 0.5;
          }
          if (fm < 0.0) { lo = tm - dtm; hi = tm; }
        }
        if (hi > 0.0) {
          for (int j = 0; j < 5; j++) { float m = 0.5 * (lo + hi); if (uO.y + rd.y * m - nearH(d2 * m) < 0.0) hi = m; else lo = m; }
          tHit = 0.5 * (lo + hi);
        }
      }
    }
  }
  // ---- the tide's plane, and the basin under the hole ----
  if (tHit < 0.0 && tPlane < 1e4) {
    float t = tPlane;
    for (int i = 0; i < 2; i++) {
      vec2 Pb = uO.xz + rd.xz * t;
      t = mix(t, (-uBasin.x * exp(-dot(Pb, Pb) / sq(uBasin.y)) - uO.y) / rd.y, 0.8);
    }
    tHit = t;
  }
  // ---- the hole ----
  vec3 oc = uO - vec3(0.0, uYh, 0.0);
  float tc = -dot(oc, rd);
  vec3 C = oc + rd * tc;
  float rho = length(C);
  bool front = tHit > 0.0 && tHit < tc;
  vec2 P = vec2(1.0, 0.0);
  float dist = 0.0, farK = 0.0, clearK = 1.0, surf = 0.0, bend = 0.0;
  vec3 sky = rd;
  if (front) { P = uO.xz + rd.xz * tHit; dist = tHit; surf = 1.0; }
  else {
    // Past the hole a ray goes on bent toward it, once.
    clearK = smoothstep(1.0, 1.16 + 0.3 * uSoft, rho);
    bend = uLens / max(rho, 0.6) / (1.0 + 0.07 * rho * rho);
    vec3 D2 = normalize(rd - bend * C / max(rho, 1e-3));
    vec3 Cw = C + vec3(0.0, uYh, 0.0);
    sky = D2;
    if (D2.y < -2e-3) {
      float t2 = -Cw.y / D2.y; P = Cw.xz + D2.xz * t2; dist = tc + t2; surf = 1.0; farK = smoothstep(0.03, 0.3, bend);
      // (Under the hole the whole far side is pressed into a sliver, which
      // would be lines: it fades there.)
      clearK *= mix(1.0, smoothstep(-0.25, 0.5, dot(C, uUp) / max(rho, 1e-3)), farK);
    }
  }
  // (Taken here, outside any branch, where a derivative is defined.)
  vec2 dx = dFdx(P), dy = dFdy(P);
  float ir2 = 1.0 / max(dot(P, P), 1e-4);
  vec2 gx = clamp(vec2(P.x * dx.y - P.y * dx.x, dot(P, dx)) * ir2, -0.5, 0.5), gy = clamp(vec2(P.x * dy.y - P.y * dy.x, dot(P, dy)) * ir2, -0.5, 0.5);
  vec3 col = vec3(0.0);
  if (surf > 0.5) col = shade(P, dist, farK, gx, gy, front ? rd : sky) * clearK * smoothstep(0.004, mix(0.03, 0.4, farK), -sky.y + (front ? 1.0 : 0.0));
  // The room: nearly black, a slow colour in it, bent round the hole too.
  vec2 sb = sky.xz / (abs(sky.y) + 0.35);
  float fog = texture2D(tFleck, sb * 0.05 + vec2(uT * 0.003, 0.0)).b * texture2D(tFleck, sb * 0.021 - vec2(0.0, uT * 0.002)).a;
  col += (uBg + drift(0.3 + 0.5 * fog) * 0.06 * uBgAmt * smoothstep(0.1, 0.5, fog)) * (front ? 0.0 : clearK) * (1.0 - 0.8 * surf * (1.0 - farK));
  // The rim's light: on the side the light is, a gradient of colour, and
  // the rest of the way round lost in the dark.
  if (!front) {
    vec2 cs = vec2(dot(C, uRight), dot(C, uUp));
    float az = atan(cs.y, cs.x), side = 0.5 + 0.5 * cos(az - uLightAz * 0.5 - 0.6);
    float rg = (rho - 1.1) / (0.09 + 0.16 * uSoft);
    col += mix(uPrimary, mix(uTint2, uAccent, side * side), side) * pow(side, 2.6) * uRing * exp(-rg * rg) * (1.0 + 1.5 * uChord);
  }
  col *= uGain * (1.0 - 0.97 * uVoid);
  col = mix(col, vec3(dot(col, vec3(0.333))) * vec3(0.85, 0.95, 1.1), 0.4 * uFrost);
  gl_FragColor = vec4(max(col, vec3(0.0)), 1.0);
}`;

const c01 = x => x < 0 ? 0 : x > 1 ? 1 : x;
const smooth = x => { x = c01(x); return x * x * (3 - 2 * x); };
const TAU = Math.PI * 2;

// The flecks: a small picture that tiles, made once from the track's seed.
// r: soft dots of several sizes. g: each dot's own number. b: a slow
// noise (where the flecks cluster). a: soft curled filaments.
function fleckTexture(seed) {
  const N = 512, CELL = 16, G = N / CELL, data = new Uint8Array(N * N * 4);
  let s = (seed >>> 0) || 1;
  const rnd = () => { s |= 0; s = s + 0x6D2B79F5 | 0; let t = Math.imul(s ^ s >>> 15, 1 | s); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
  const dots = new Float32Array(G * G * 5);
  for (let i = 0; i < G * G; i++) { dots[i * 5] = rnd(); dots[i * 5 + 1] = rnd(); dots[i * 5 + 2] = rnd() < 0.78 ? 3.6 + 4.6 * rnd() * rnd() : 0; dots[i * 5 + 3] = 0.45 + 0.55 * rnd(); dots[i * 5 + 4] = rnd(); }
  const lattice = n => { const a = new Float32Array(n * n); for (let i = 0; i < a.length; i++) a[i] = rnd(); return a; };
  const l8 = lattice(8), l16 = lattice(16), l6 = lattice(6), l12 = lattice(12);
  const noise = (lat, n, x, y) => {
    const fx = x / N * n, fy = y / N * n, ix = Math.floor(fx), iy = Math.floor(fy);
    let tx = fx - ix, ty = fy - iy; tx = tx * tx * (3 - 2 * tx); ty = ty * ty * (3 - 2 * ty);
    const a = lat[(iy % n) * n + ix % n], b = lat[(iy % n) * n + (ix + 1) % n], c = lat[((iy + 1) % n) * n + ix % n], d = lat[((iy + 1) % n) * n + (ix + 1) % n];
    return a + (b - a) * tx + (c - a + (a - b + d - c) * tx) * ty;
  };
  const mean = [0, 0, 0, 0];
  for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) {
    const cx = Math.floor(x / CELL), cy = Math.floor(y / CELL);
    let r = 0, g = 0.5;
    for (let j = -1; j <= 1; j++) for (let i = -1; i <= 1; i++) {
      const gx = cx + i, gy = cy + j, k = (((gy + G) % G) * G + (gx + G) % G) * 5, rad = dots[k + 2];
      if (!rad) continue;
      const dx = x - (gx + dots[k]) * CELL, dy = y - (gy + dots[k + 1]) * CELL, d2 = (dx * dx + dy * dy) / (rad * rad);
      if (d2 < 1) { const v = dots[k + 3] * (1 - d2) * (1 - d2) * (1 - d2); if (v > r) { r = v; g = dots[k + 4]; } }
    }
    const b = 0.6 * noise(l8, 8, x, y) + 0.4 * noise(l16, 16, x, y);
    const f1 = 1 - Math.abs(2 * noise(l6, 6, x, y) - 1), f2 = 1 - Math.abs(2 * noise(l12, 12, x + 40, y + 90) - 1);
    const a = 0.65 * f1 * f1 + 0.35 * f2 * f2;
    const o = (y * N + x) * 4;
    data[o] = Math.round(255 * r); data[o + 1] = Math.round(255 * g); data[o + 2] = Math.round(255 * b); data[o + 3] = Math.round(255 * a);
    mean[0] += r; mean[1] += g; mean[2] += b; mean[3] += a;
  }
  const tex = new THREE.DataTexture(data, N, N, THREE.RGBAFormat, THREE.UnsignedByteType);
  tex.wrapS = tex.wrapT = THREE.RepeatWrapping;
  tex.minFilter = THREE.LinearMipmapLinearFilter; tex.magFilter = THREE.LinearFilter; tex.generateMipmaps = true;
  tex.needsUpdate = true;
  return { tex, mean: mean.map(m => m / (N * N)) };
}

function create() {
  const u = v => ({ value: v }), v4s = n => Array.from({ length: n }, () => new THREE.Vector4());
  const shared = { uLay: u(new THREE.Vector4(1.1, 2.2, 2.5, 1.6)), uPrimary: u(new THREE.Color()), uAccent: u(new THREE.Color()), uTint2: u(new THREE.Color()) };
  const A = Object.assign({ uOmega: u(0), uBassOm: u(0), uIn: u(0), uKeepD: u(1), uKeepH: u(1), uSeed: u(1), uSA: u(v4s(8)), uSB: u(v4s(8)) }, shared);
  const V = Object.assign({
    tFleck: u(null), uFov: u(0.93), uYh: u(1.3), uLens: u(1), uSoft: u(0.5), uDetail: u(1), uOct2: u(1), uGain: u(1), uVoid: u(0), uT: u(0), uResid: u(0),
    uOmega: A.uOmega, uBassOm: A.uBassOm, uIn: A.uIn,
    uAntic: u(0), uLightAz: u(0), uChord: u(0), uRing: u(0.5), uSlit: u(0), uFrost: u(0), uWash: u(0), uWobPh: u(0), uBgAmt: u(0.5), uWnorm: u(1), uFlat: u(0),
    uSteps: u(8),
    uO: u(new THREE.Vector3()), uFwd: u(new THREE.Vector3()), uRight: u(new THREE.Vector3()), uUp: u(new THREE.Vector3()), uBg: u(new THREE.Color()), uPale: u(new THREE.Color()),
    uFt: u(new THREE.Vector2(1 / 768, 1 / 384)), uCentre: u(new THREE.Vector2()), uF2: u(new THREE.Vector2(1, 0)), uR2: u(new THREE.Vector2(0, 1)), uKickAt: u(new THREE.Vector2()),
    uFold: u(new THREE.Vector4()), uFold2: u(new THREE.Vector4()), uBasin: u(new THREE.Vector4(0.3, 3, 1, 0)), uStream: u(new THREE.Vector4(1, 1, 0, 1)), uWave: u(new THREE.Vector4(0, 0, 99, 0)), uMean: u(new THREE.Vector4()),
    uWin: u(v4s(2)), uWoff: u(v4s(2)), uKick: u(v4s(4)), uSnare: u(v4s(3)), uHat: u(v4s(4)), uEcho: u(v4s(4)),
  }, shared);
  // Sixty steps of the canvas a second, whatever the display does.
  const paint = { size: [768, 384], wrapX: true, rate: 60, advect: { fragment: ADVECT, uniforms: A }, view: { fragment: VIEW, uniforms: V } };
  const col = { bg: new THREE.Color(), pri: new THREE.Color(), acc: new THREE.Color(), bgT: new THREE.Color(), priT: new THREE.Color(), accT: new THREE.Color(), tmp: new THREE.Color() };
  let ctx = null, sig = null, tw = '', first = true, aspect = 1.6, fleck = null, seed = 1;
  // What is integrated from frame to frame, all of it decoration or the
  // canvas's own: the two readings of the flecks, the bass's follower,
  // the composition pinned, and the marks waiting for the canvas's step.
  const win = [{ ix: -1, phi: 0, psi: 0, phb: 0 }, { ix: -1, phi: 0, psi: 0, phb: 0 }];
  let wp = 0, flowT = 0, taut = 0, shiftWas = 0, shift = 0, dropWas = 1e9, reseed = true, lightAz = 0;
  const comp = { sd: -1, az: 0, hc: 2.2, cx: 0.16, cy: 0.16, slope: 0.4, area: 1, inner: 1, uf: 6.5, at: -1 };
  const marks = Array.from({ length: 6 }, () => ({ id: 0, x: 0, z: 0, rho: 0, sig: 1, dens: 0, heat: 0, hue: 0 }));
  const picks = { kick: [null, null, null, null], snare: [null, null, null], hat: [null, null, null, null], echo: [null, null, null, null] };
  const foot = { ox: 0, oz: 0, fx: 1, fz: 0, rx: 0, rz: 1 };

  function init(c) {
    ctx = c; aspect = c.aspect || 1.6; seed = c.seed || 1;
    fleck = fleckTexture(seed);
    V.tFleck.value = fleck.tex; V.uMean.value.set(fleck.mean[0], fleck.mean[1], fleck.mean[2], fleck.mean[3]);
    try { fleck.tex.anisotropy = Math.min(8, c.renderer.capabilities.getMaxAnisotropy()); } catch (e) {}
    quality(c.tier, null);
    applySignature(c.signature);
  }
  // A change of quality as it stands: the canvas keeps its picture at its
  // new size, and the counts are uniforms, so nothing is compiled.
  function quality(T, canvas) {
    const low = T && T.name === 'LOW', med = T && T.name === 'MED';
    paint.size = low ? [512, 256] : [768, 384];
    V.uFt.value.set(1 / paint.size[0], 1 / paint.size[1]);
    if (canvas) canvas.resize(paint.size[0], paint.size[1]);
    V.uSteps.value = low ? 7 : med ? 10 : 12;
    V.uOct2.value = low ? 0 : 1;
  }
  function applySignature(s) {
    sig = s || { bg: '#030306', primary: '#7b4ce8', accent: '#dde6f0', fog: 0.5, pace: 1, scale: 1, twist: '' };
    tw = sig.twist || '';
    col.bgT.set(sig.bg); col.priT.set(sig.primary); col.accT.set(sig.accent);
    if (sig.mixWith) { col.bgT.lerp(col.tmp.set(sig.mixWith.bg), sig.mix); col.priT.lerp(col.tmp.set(sig.mixWith.primary), sig.mix); col.accT.lerp(col.tmp.set(sig.mixWith.accent), sig.mix); }
    if (first) { col.bg.copy(col.bgT); col.pri.copy(col.priT); col.acc.copy(col.accT); first = false; }
  }
  function resize(w, h) { aspect = w / h; }
  function lost() { reseed = true; }

  // The arrangement, dealt once a track from its seed and changed at a
  // phrase's start over four bars: which corner the fold fills, where the
  // eye stands, where the hole sits, how much of the tide is occupied.
  const hh = (n, k) => { const x = Math.sin((seed % 9973) * 0.731 + n * 127.1 + k * 311.7) * 43758.5453; return x - Math.floor(x); };
  const dealt = (n, k) => {
    n = Math.max(0, n);
    switch (k) {
      case 0: return hh(n, 0) < 0.5 ? -1 : 1;                    // the near corner
      case 1: { let a = hh(0, 1) * TAU; for (let i = 1; i <= n; i++) a += (hh(i, 1) - 0.5) * 1.8; return a; }   // where the eye stands, on a path
      case 2: return 1.55 + 0.5 * hh(n, 2);                        // how high
      case 3: return 0.1 + 0.12 * hh(n, 3);                       // the hole, off centre
      case 4: return 0.13 + 0.07 * hh(n, 4);
      case 5: return 0.28 + 0.3 * hh(n, 5);                       // the fold's slant
      case 6: return 0.85 + 0.35 * hh(n, 6);                      // how much is occupied
      case 7: return hh(n, 7) < 0.25 ? 0.3 : 1;                   // the inner stream, or nearly none
      default: return 3.9 + 0.8 * hh(n, 8);                         // how near the fold
    }
  };
  function compose(barF, pin) {
    if (pin && comp.at >= 0) return;
    const ph = ctx.reduced ? 0 : Math.floor(Math.max(0, barF) / 16), t = ctx.reduced ? 1 : smooth((Math.max(0, barF) - ph * 16) / 4);
    const m = k => { const a = dealt(ph - 1, k), b = dealt(ph, k); return a + (b - a) * t; };
    comp.sd = m(0); comp.az = m(1); comp.hc = m(2); comp.cx = m(3); comp.cy = m(4); comp.slope = m(5); comp.area = m(6); comp.inner = m(7); comp.uf = m(8); comp.at = barF;
  }
  const crestU = w => V.uFold.value.x + V.uFold.value.y * (w - V.uFold2.value.x) + 0.35 * Math.sin(w * 0.55 + V.uT.value * 0.13);
  const wx = (uu, ww) => foot.ox + uu * foot.fx + ww * foot.rx, wz = (uu, ww) => foot.oz + uu * foot.fz + ww * foot.rz;

  // The newest few attacks of a voice, newest first.
  function pick(fs, voice, out, maxAge) {
    for (let i = 0; i < out.length; i++) out[i] = null;
    const E = fs.events;
    for (let i = 0; i < E.length; i++) {
      const e = E[i];
      if (!e.live || e.voice !== voice || e.v < 0.02 || e.age > maxAge || e.age < 0) continue;
      for (let j = 0; j < out.length; j++) if (!out[j] || e.age < out[j].age) { for (let k = out.length - 1; k > j; k--) out[k] = out[k - 1]; out[j] = e; break; }
    }
  }
  // A mark for the canvas, kept until its next step takes it.
  function mark(id, x, z, rho, sg, dens, heat, hue) {
    let m = null;
    for (let i = 0; i < marks.length; i++) if (marks[i].id === id && (marks[i].dens || marks[i].heat)) { m = marks[i]; break; }
    if (!m) for (let i = 0; i < marks.length; i++) if (!marks[i].dens && !marks[i].heat) { m = marks[i]; break; }
    if (!m) return;
    m.id = id; m.x = x; m.z = z; m.rho = rho; m.sig = sg; m.dens += dens; m.heat += heat; m.hue = hue;
  }

  function update(fs, dt, knobs, real) {
    const F = fs.future, X = fs.fx, N = fs.notes, Vs = F.visitors, D = fs.dna, red = ctx.reduced;
    const K = knobs || { motion: 1, detail: 1, soft: 0.5, pin: false };
    if (real === undefined) real = dt;
    const motion = red ? 0.25 : K.motion, live = 1 - fs.standby;
    const k = 1 - Math.exp(-dt / 0.9);
    col.bg.lerp(col.bgT, k); col.pri.lerp(col.priT, k); col.acc.lerp(col.accT, k);
    const hue = (F.harmonicHue + (F.chordIndex % 3 - 1) * 4) / 360;
    V.uBg.value.copy(col.bg);
    shared.uPrimary.value.copy(col.pri).offsetHSL(hue, 0, 0.03 * F.major);
    shared.uAccent.value.copy(col.acc).offsetHSL(hue * 0.6, 0, 0);
    shared.uTint2.value.copy(shared.uPrimary.value).offsetHSL(0.14 * Math.sin(fs.t * 0.09) + 0.05 * Math.sin(fs.t * 0.23 + 1.3), 0.05, 0.02);
    V.uPale.value.copy(shared.uAccent.value).lerp(col.tmp.set(0xffffff), 0.55);

    const sparse = tw === 'sparse', split = tw === 'split', wobbly = tw === 'wobble', arcy = tw === 'arcs';
    const space = (sig.scale || 1) > 1.2, pace = sig.pace || 1;
    const ten = smooth(F.buildTension), breath = F.preDropBreath, washed = Math.max(0, (F.washDissolve - 0.4) / 0.6);
    const ds = F.dropSecs, dw = ds < 60 ? F.dropW : 0;
    if (fs.jump) { reseed = true; for (let i = 0; i < marks.length; i++) { marks[i].dens = 0; marks[i].heat = 0; } }

    // ---- the flow: its own time, by the time that passed ----
    const rate = 0.34 * pace * motion * fs.speed * (1 + 0.5 * ten + 0.3 * F.peak) * (1 - 0.6 * washed);
    const inRate = 0.25 * motion * fs.speed * (1 + 2.5 * ten);
    flowT += real * fs.speed * motion;
    V.uT.value = flowT;
    // The bass: its note is a place for the fold, and a slide is a current.
    const want = (N.bassPitch - 0.5) * 2.6 + 0.6 * N.bassSlideLean;
    shiftWas = shift;
    shift += (want - shift) * (1 - Math.exp(-real / 0.09));
    const bassOm = real > 0 ? Math.max(-0.5, Math.min(0.5, 0.11 * (shift - shiftWas) / real)) * motion : 0;
    taut += (N.bassHold * live - taut) * (1 - Math.exp(-real / (N.bassHold * live > taut ? 0.04 : 0.55)));
    A.uOmega.value = rate; A.uIn.value = inRate; A.uBassOm.value = bassOm;
    // The two readings of the flecks, each begun afresh in its turn.
    wp += real * (0.2 + 0.8 * Math.min(1, fs.speed)) / 4.5;
    let norm = 0;
    for (let i = 0; i < 2; i++) {
      const w = win[i], at = wp + i * 0.5, ix = Math.floor(at), f = at - ix;
      if (ix !== w.ix) { w.ix = ix; w.phi = 0; w.psi = 0; w.phb = 0; V.uWoff.value[i].set(hh(ix, 20 + i), hh(ix, 30 + i), hh(ix, 40 + i), hh(ix, 50 + i)); }
      w.phi += rate * real; w.psi += inRate * real; w.phb += bassOm * real;
      const wt = 1 - Math.abs(2 * f - 1);
      V.uWin.value[i].set(w.phi, w.psi, w.phb, wt); norm += wt * wt;
    }
    V.uWnorm.value = Math.sqrt(norm);

    // ---- where the eye stands ----
    compose(fs.barF, K.pin);
    const portrait = aspect < 1, sd = comp.sd;
    const hc = (space ? 0.72 : sparse ? 1.15 : 1) * comp.hc, dc = sparse ? 16 : 14, yh = 1.3;
    const az = comp.az + (red ? 0 : 0.012 * flowT);
    const ox = dc * Math.cos(az), oz = dc * Math.sin(az);
    V.uO.value.set(ox, hc, oz); V.uYh.value = yh;
    const fl = Math.hypot(dc, yh - hc), fx = -ox / fl, fy = (yh - hc) / fl, fz = -oz / fl;
    V.uFwd.value.set(fx, fy, fz);
    // right = forward x up (of the world), up = right x forward
    const rl = Math.hypot(fz, fx), rx = -fz / rl, rz = fx / rl;
    V.uRight.value.set(rx, 0, rz);
    V.uUp.value.set(-rz * fy, rz * fx - rx * fz, rx * fy);
    const gl = Math.hypot(fx, fz);
    V.uF2.value.set(fx / gl, fz / gl); V.uR2.value.set(rx, rz);
    foot.ox = ox; foot.oz = oz; foot.fx = fx / gl; foot.fz = fz / gl; foot.rx = rx; foot.rz = rz;
    V.uCentre.value.set(-sd * comp.cx * (portrait ? 0.5 : 1) + 0.012 * Math.sin(flowT * 0.09), (portrait ? 0.42 : comp.cy) + 0.01 * Math.cos(flowT * 0.07));
    V.uFov.value = 0.93;
    V.uLens.value = 1 + 0.4 * ten;

    // ---- the fold ----
    const soft = K.soft, uf = (space ? 0.74 : 1) * comp.uf;
    // How high a fold at that distance must be to reach the hole's lower
    // edge, and its middle.
    const edge = hc + (yh - 1 - hc) * (uf / dc), mid = hc + (yh - hc) * (uf / dc);
    const rest = (sparse ? 0.4 : 0.55) * (1 + 0.22 * taut) * (1 - 0.35 * washed);
    // It rises with the build to just under the hole, and a little over its
    // edge at the top; the return lets it down at once.
    let amp = rest + (edge + 0.55 * (mid - edge) - rest) * ten;
    if (!red) amp += dw * (edge - rest) * Math.exp(-ds / 0.09) - 0.3 * rest * dw * Math.exp(-ds / 1.8) * (1 - Math.exp(-ds / 0.1));
    const width = (0.75 + 1.1 * soft) * (sparse ? 1.5 : 1) * (1 - 0.18 * taut);
    V.uFold.value.set(uf, -sd * comp.slope, Math.max(0.05, amp) * (1 - 0.9 * F.airlockVoid), width);
    // The fake: one slit, in line with the hole, open for a third of a second.
    const fsec = F.fakeSecs, slit = fsec < 4 ? (1 - Math.exp(-fsec / 0.04)) * Math.exp(-fsec / 0.3) : 0;
    const wob = (wobbly ? 0.32 : 0.18 * D.reese) * (0.4 + 0.6 * taut);
    V.uFold2.value.set(shift, red ? 0 : 0.8 * slit, 0, red ? 0 : wob);
    V.uWobPh.value = fs.stepF * Math.PI / 2;
    V.uSlit.value = slit;
    V.uBasin.value.set((0.25 + 0.5 * (1 - N.bassPitch) * taut) * (red ? 0.5 : 1), 3.2, comp.area * (sparse ? 1.35 : 1), 0);
    // The streams: the inner one, the outer (the fold's), and the second
    // current, which the return shows and the peak keeps (grime hook has
    // it always: two currents that answer each other).
    const feed = (0.55 + 0.6 * fs.dyn) * (1 - 0.4 * F.inBreakdown * (1 - ten)) * (1 - 0.45 * F.hollow) * (0.3 + 0.7 * live) * (1 - 0.5 * X.spaceChop);
    const second = Math.max(split ? 0.8 : 0, smooth(F.peak * 1.5));
    V.uStream.value.set(sparse ? 0 : 0.9 * feed * comp.inner, (sparse ? 1.5 : 1.05) * feed, 1.1 * second * feed, 1);
    // Where each thing is, out from the hole: the fold's stream under the
    // fold, the second current between it and the eye, the lane halfway
    // to the inner stream.
    const lrB = Math.log(dc - uf - 0.2), lrC = Math.log(dc - 0.62 * uf);
    shared.uLay.value.set(1.1, lrB, lrC, 0.5 * (1.1 + lrB) + 0.02);
    const kw = 0.5 * sd, ku = crestU(kw);

    // ---- the attacks, each by its age ----
    pick(fs, KICK, picks.kick, 2.6); pick(fs, SNARE, picks.snare, 2.8); pick(fs, HAT, picks.hat, 0.5); pick(fs, ECHO, picks.echo, 2.8);
    const half = 1 - 0.35 * F.half;
    for (let i = 0; i < 4; i++) {
      const e = picks.kick[i];
      if (e) {
        V.uKick.value[i].set(ku, kw, e.age, e.v * live * half * (0.35 + 0.65 * motion));
        // What its ridge leaves on the flecks it passes, for the canvas.
        if (e.age > e.a0) mark(e.id, wx(ku, kw), wz(ku, kw), 3.2 * e.age, 0.35 + 0.22 * e.age, 0, 0.9 * e.v * live * tail(1, 0.45, e.a0, e.age), 0);
      } else V.uKick.value[i].set(0, 0, 0, 0);
    }
    V.uKickAt.value.set(ku, kw); V.uAntic.value = red ? 0 : N.kickAnticipate * live * motion;
    for (let i = 0; i < 3; i++) {
      const e = picks.snare[i];
      // Alternate sides of the kick's place, by which backbeat it is.
      if (e) { const side = Math.floor(e.step / 8) % 2 ? 1 : -1; V.uSnare.value[i].set(kw + side * 2.1 - 0.6 * sd, side * 0.6, e.age, e.v * live * (arcy ? 1.3 : 1)); }
      else V.uSnare.value[i].set(0, 0, 0, 0);
    }
    for (let i = 0; i < 4; i++) {
      const e = picks.hat[i];
      if (e) { const x = Math.sin(e.step * 12.9898) * 43758.5453; V.uHat.value[i].set((x - Math.floor(x)) * 7 - 3.5 + kw, 0, e.age, e.v * live); }
      else V.uHat.value[i].set(0, 0, 0, 0);
    }
    const stepOut = space ? 1.9 : 1.15;
    for (let i = 0; i < 4; i++) {
      const e = picks.echo[i];
      if (e && e.n > 0) {
        // From the place of the hit it repeats, further across the lane each time.
        const side = Math.floor(e.src / 8) % 2 ? 1 : -1, w0 = kw + side * 2.1 - 0.6 * sd, eu = crestU(w0) + 0.6 + stepOut * e.n, ew = w0 + side * 0.35 * e.n + 0.8 * e.pan;
        // (strength and age share a number: the hundreds and the fraction)
        V.uEcho.value[i].set(eu, ew, e.n, Math.floor(100 * Math.min(2, e.v * live * 1.6)) + Math.min(0.999, e.age / 4));
        if (e.age > e.a0) mark(e.id, wx(eu, ew), wz(eu, ew), 0, 0.5 * Math.pow(0.9, e.n), 0, 2 * e.v * live * tail(1, 0.35, e.a0, e.age), 0);
      } else V.uEcho.value[i].set(0, 0, 0, 0);
    }
    // The chord turns the light, and for a moment shows the far side.
    let chord = 0;
    for (let i = 0; i < fs.events.length; i++) { const e = fs.events[i]; if (e.live && e.voice === CHORD && e.age < 2) chord += e.v * Math.exp(-e.age / 0.4); }
    V.uChord.value = Math.min(1.2, 0.5 * chord * live + 0.4 * X.ghostThrow);
    lightAz = az + 2.2 * sd + 1.9 * F.chordIndex - 1.3 * Math.pow(F.chordTurn, 3) + 0.03 * flowT;
    V.uLightAz.value = lightAz;

    // ---- the return's wave, from the fold toward the hole and on ----
    const waveR = ds < 12 ? 9 * ds : 99;
    V.uWave.value.set(ku, kw, waveR, red ? 0 : 0.5 * dw * Math.exp(-ds / 1.5) * (1 - Math.exp(-ds / 0.05)) * (0.4 + 0.6 * motion));
    if (ds < 4 && ds > dropWas && ds - dropWas < 0.3 && !fs.jump) mark(-7, wx(ku, kw), wz(ku, kw), 9 * ds, 0.7 + 0.08 * waveR, 0, 1.5 * dw * tail(1, 1.2, dropWas, ds), 0);
    dropWas = ds;

    // ---- the rest of the light ----
    V.uRing.value = (0.32 + 0.6 * ten + 0.5 * breath + 0.5 * dw * Math.exp(-ds / 1.2)) * (1 - 0.5 * washed);
    V.uGain.value = (1 - 0.5 * F.arrive * F.arrive) * (1 - 0.25 * breath);
    V.uVoid.value = F.airlockVoid;
    V.uFrost.value = X.cloudFreeze; V.uWash.value = Math.max(washed, 0.6 * X.smear);
    V.uBgAmt.value = (0.5 + 0.8 * F.inBreakdown + 0.6 * washed) * (0.5 + (sig.fog === undefined ? 0.5 : sig.fog));
    V.uSoft.value = soft; V.uDetail.value = Math.min(1.4, K.detail);
    V.uFlat.value = red ? 1 : 0;
    // What the canvas keeps of a second: warmth cools quickly, colour stays.
    A.uKeepD.value = Math.exp(-0.22 * fs.speed / paint.rate); A.uKeepH.value = Math.exp(-(0.75 + 0.5 * (1 - fs.speed)) / paint.rate * (0.3 + 0.7 * fs.speed));
    vis.a = Math.min(1.5, Vs.melodica + Vs.voice + 0.7 * Vs.sigh + X.micPresence + 0.8 * X.newsPresence) * live;
    vis.b = Math.min(1.5, Vs.horn + Vs.perc * (0.4 + 0.6 * N.hatShimmer) + Vs.siren) * live;
    vis.c = (Vs.drone + X.swell + X.runaway) * live;
    vis.az = az;
  }
  const vis = { a: 0, b: 0, c: 0, az: 0 };

  // Before a step of the canvas: the marks that waited go into the first
  // step after them, and a visitor's colour into every one (it is let in
  // at a rate, so much a step, from its own side of the hole).
  function beforeStep(i, h) {
    const SA = A.uSA.value, SB = A.uSB.value;
    for (let j = 0; j < marks.length; j++) {
      const m = marks[j];
      if (i === 0 && (m.dens || m.heat)) { SA[j].set(m.x, m.z, m.rho, m.sig); SB[j].set(m.dens, m.heat, m.hue, 0); m.dens = 0; m.heat = 0; }
      else SB[j].set(0, 0, 0, 0);
    }
    // One visitor from the far left, one from the far right; a drone close in.
    const a1 = vis.az + Math.PI - 1.15, a2 = vis.az + Math.PI + 1.15, big = Math.max(vis.a, vis.b) > vis.c;
    SA[6].set(3.1 * Math.cos(a1), 3.1 * Math.sin(a1), 0, 0.55); SB[6].set(1.4 * vis.a * h, 0.25 * vis.a * h, 1, 0);
    if (big) { SA[7].set(3.4 * Math.cos(a2), 3.4 * Math.sin(a2), 0, 0.55); SB[7].set(1.4 * vis.b * h, 0.25 * vis.b * h, 0.6, 0); }
    else { SA[7].set(0, 0, 2.0, 0.35); SB[7].set(0.5 * vis.c * h, 0.1 * vis.c * h, 0.3, 0); }
    A.uSeed.value = reseed ? 1 : 0; reseed = false;
  }
  function afterSteps(n, frac) { V.uResid.value = frac / paint.rate; }

  return { paint, init, applySignature, update, resize, quality, lost, beforeStep, afterSteps, dispose() { if (fleck) fleck.tex.dispose(); } };
}

// direct: drawn once, at the pixels it is shown at, its softness its own.
// steady: the glass does not pump for it. looks: plain until one is chosen.
export default { id: 'gravity_tide', name: 'Gravity Well (tide)', genre: 'Dubstep and grime', painted: true, direct: true, steady: true, looks: 'clear', create };
