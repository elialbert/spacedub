// World 08, painted: the Gravity Well as light on a canvas (canvas.js),
// beside the Well of solid things (08_gravity_well.js) for Eli to compare.
//
// The canvas is the plane of the disc, laid out by angle and by the log of
// the radius, so most of it is near the hole. What is on it goes round
// (faster further in), falls inward, and fades; the painter below adds
// light where the music says. Nothing is an object: a kick is light laid
// on the inner band, a visitor is a stream let in at one place that the
// turning draws into an arm.
//
// The score drives the flow as well as the light: a build draws
// everything inward and tilts the disc toward its edge, the breath stops
// it (the director's own time does that), and the return throws it
// outward on a front.
//
// The one piece of 3D is the hole, and it is in the `view`: each pixel's
// ray goes straight to the disc's plane in front of the hole, and behind
// it goes on bent toward the hole once. That is what lifts the far side
// of the disc over the top and shows it again underneath. Two lookups of
// the canvas a pixel, no steps.
//
// Nothing is allocated in update().
import * as THREE from '../three.js';

const RMAX = 24;                       // the canvas's outer edge, in radii of the hole's shadow
const GLSL = `
#define TAU 6.2831853
#define LSPAN ${Math.log(RMAX).toFixed(4)}
uniform vec3 uPrimary, uAccent, uTint2;
float hash(vec2 p){ p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float vnoise(vec2 p){ vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y); }
float fbm(vec2 p){ return 0.5 * vnoise(p) + 0.3 * vnoise(p * 2.03 + 11.7) + 0.2 * vnoise(p * 4.1 + 3.1); }
// The colour drifts: the primary, its neighbour in hue, and the accent.
vec3 drift(float f){ f = clamp(f, 0.0, 1.0); return f < 0.5 ? mix(uPrimary, uTint2, f * 2.0) : mix(uTint2, mix(uTint2, uAccent, 0.6), f * 2.0 - 1.0); }`;

// One step of the canvas. vUv.x is the angle, vUv.y the log of the radius.
const ADVECT = `precision highp float; varying vec2 vUv;
uniform sampler2D tPrev; uniform vec2 uTexel; uniform float uDt, uFloor;
uniform float uT, uDecay, uOmega, uIn, uBurst, uBurstR, uSpring, uTurb, uDiffuse;
uniform float uArms, uFeed, uFeedR, uKick, uSnare, uSnareA, uHat, uHatA, uBass, uBassR, uWob, uChord, uChordA;
uniform float uEcho, uEchoA, uEchoR, uSiren, uSirenA, uDrone, uPlumeA, uPlumeB, uFlash;
${GLSL}
// 1 at the angle a = 0, about w radians wide, and it goes round.
float lobe(float a, float w){ return pow(0.5 + 0.5 * cos(a), 2.8 / (w * w)); }
float band(float x, float at, float w){ float d = (x - at) / w; return exp(-d * d); }
void main(){
  float th = vUv.x * TAU, lr = vUv.y * LSPAN, r = exp(lr), k = exp(-1.5 * lr);
  // A place on the plane that noise can be read at without a seam.
  vec2 P = (lr + 0.6) * vec2(cos(th), sin(th));
  // The flow: round (Kepler's), inward, outward on the return's front,
  // a ripple for the spring, and a slow wander.
  float om = uOmega * k;
  float vl = -uIn * (0.035 + 0.55 * k);
  float g = (r - uBurstR) / (1.2 + 0.22 * uBurstR);
  vl += uBurst * exp(-g * g) / r;
  vl += uSpring * 0.5 * sin(lr * 10.0 - uT * 5.0);
  vec2 n = vec2(vnoise(P * 2.1 + vec2(uT * 0.11, uT * 0.07)), vnoise(P * 2.1 + vec2(5.2 - uT * 0.09, 1.3 + uT * 0.05))) - 0.5;
  vec2 back = vUv - (vec2(om / TAU, vl / LSPAN) + n * uTurb) * uDt;
  vec3 c = texture2D(tPrev, back).rgb;
  vec2 d = uTexel * 1.6;
  c = mix(c, 0.25 * (texture2D(tPrev, back + vec2(d.x, 0.0)).rgb + texture2D(tPrev, back - vec2(d.x, 0.0)).rgb
                   + texture2D(tPrev, back + vec2(0.0, d.y)).rgb + texture2D(tPrev, back - vec2(0.0, d.y)).rgb), uDiffuse);
  c = max(c * exp(-uDecay * uDt) - uFloor * min(1.0, uDt * 20.0), 0.0);
  c *= step(0.0, back.y) * step(back.y, 1.0);

  // The painter.
  vec3 e = vec3(0.0);
  // The feed: light let in at a few places that come and go, never all
  // the way round, so the turning has something to draw out.
  float cl = smoothstep(0.55, 0.85, vnoise(P * 1.3 + vec2(uT * 0.19, -uT * 0.13)));
  float cf = 0.5 + 0.5 * sin(th * uArms + lr * 2.2 - uT * 0.21 + 1.8 * sin(uT * 0.07 + lr * 1.3));
  float fr = uFeedR + 0.45 * (vnoise(P * 0.9 + vec2(-uT * 0.05, uT * 0.08)) - 0.5);
  // (And strands in it: the canvas is small, and they come out soft.)
  float strand = 0.45 + 1.1 * vnoise(P * 7.0 + vec2(uT * 0.3, 0.0));
  e += drift(cf) * band(lr, fr, 0.3) * cl * strand * uFeed;
  // The bass: a band whose radius is its note (low notes orbit wide).
  float br = uBassR + uWob * 0.16 * sin(3.0 * th + uT * 2.3);
  e += mix(uPrimary, uTint2, 0.35) * band(lr, br, 0.2) * pow(0.5 + 0.5 * cos(2.0 * th - uT * 0.4), 3.0) * uBass;
  e += mix(uPrimary, uAccent, 0.25) * band(lr, 0.66, 0.22) * (0.35 + 0.65 * pow(0.5 + 0.5 * cos(2.0 * th + uT * 0.6), 2.0)) * uKick;
  e += uAccent * lobe(th - uSnareA, 0.32) * band(lr, 1.45, 0.3) * uSnare;
  e += uTint2 * lobe(3.0 * (th - uHatA), 0.9) * band(lr, 2.25, 0.2) * uHat;
  e += uAccent * pow(0.5 + 0.5 * cos(th - uChordA), 3.0) * band(lr, 1.9, 0.55) * uChord;
  // A throw: each repeat laid at the same place, a little further out;
  // the turning strings them round the orbit.
  e += uAccent * lobe(th - uEchoA, 0.22) * band(lr, uEchoR, 0.16) * uEcho;
  e += uAccent * lobe(th - uSirenA, 0.16) * smoothstep(0.3, 1.0, lr) * (1.0 - smoothstep(2.0, 3.0, lr)) * uSiren;
  e += uPrimary * band(lr, 0.42, 0.2) * uDrone;
  // Visitors: a stream let in at one place, drawn into an arm.
  e += vec3(1.0, 0.78, 0.5) * lobe(th - 1.1, 0.2) * band(lr, 2.5, 0.22) * uPlumeA;
  e += mix(uPrimary, vec3(1.0), 0.3) * lobe(th - 4.0, 0.2) * band(lr, 2.3, 0.22) * uPlumeB;
  e += mix(uPrimary, uAccent, 0.35) * band(lr, 0.62, 0.28) * (0.6 + 0.4 * cos(3.0 * th + uT)) * uFlash;
  // Light is laid on more thinly where there is light already: a busy
  // track fills the disc with colour and not with white.
  c += 0.5 * e * uDt / (1.0 + 1.6 * max(c.r, max(c.g, c.b)));
  // What reaches either edge of the canvas is gone.
  c *= smoothstep(0.0, 0.02, vUv.y) * (1.0 - smoothstep(0.98, 1.0, vUv.y));
  gl_FragColor = vec4(min(c, vec3(12.0)), 1.0);
}`;

const VIEW = `precision highp float; varying vec2 vUv;
uniform sampler2D tCanvas; uniform float uAspect, uS, uSinE, uCosE, uLens, uGain, uRing, uVoid, uT, uBgAmt, uRoll, uDop, uFrost;
uniform vec2 uCentre; uniform vec3 uBg;
${GLSL}
// The disc's light where a ray meets its plane.
vec3 disc(vec3 H){
  float r = length(H.xz) / uS, v = log(max(r, 1e-3)) / LSPAN, th = atan(H.z, H.x);
  vec3 c = texture2D(tCanvas, vec2(th / TAU, clamp(v, 0.0, 1.0))).rgb;
  c *= smoothstep(1.0, 1.55, r) * (1.0 - smoothstep(0.82, 1.0, v));
  c /= 1.0 + 0.45 * max(c.r, max(c.g, c.b));
  // The side that turns toward the eye is the brighter.
  return c * (1.0 - uDop * cos(th));
}
void main(){
  vec2 p = (vUv - 0.5) * vec2(uAspect, 1.0) - uCentre;
  float cr = cos(uRoll), sr = sin(uRoll);
  p = vec2(cr * p.x - sr * p.y, sr * p.x + cr * p.y);
  float rho = length(p);
  // The eye looks down on the disc at the angle E. C is where this
  // pixel's ray passes nearest the hole, D the way it is going.
  vec3 C = vec3(p.x, p.y * uCosE, p.y * uSinE), D = vec3(0.0, -uSinE, uCosE);
  float bend = uLens * uS / max(rho, 0.6 * uS);
  vec3 D2 = D - bend * C / max(rho, 1e-4);
  float clear = smoothstep(0.95 * uS, 1.3 * uS, rho);
  vec3 col = vec3(0.0);
  // Behind the hole, along the bent ray.
  // (A ray that runs along the plane never meets it: no division by nothing.)
  float t2 = abs(D2.y) > 1e-4 ? -C.y / D2.y : -1.0;
  // (Underneath, the whole far side is pressed into a rim: let it fade
  // toward that rim, which would be a line.)
  float under = p.y < 0.0 ? 0.45 * smoothstep(0.08, 0.6, D2.y) : 1.0;
  if (t2 > 0.0) col += disc(C + D2 * t2) * clear * under;
  // In front of it, along the straight one.
  if (p.y < 0.0) col += disc(C + D * (C.y / max(uSinE, 0.02)));
  // The light that goes round the hole before it leaves: a soft band at
  // the shadow's edge, in the colours of the disc's inner part.
  float an = atan(p.y, p.x) / TAU;
  vec3 inner = texture2D(tCanvas, vec2(an + uT * 0.01, 0.16)).rgb + texture2D(tCanvas, vec2(an + 0.5, 0.3)).rgb;
  float rg = (rho - 1.13 * uS) / (0.17 * uS);
  col += (inner * 0.5 + 0.05 * uTint2) * uRing * exp(-rg * rg);
  // The room, bent round the hole.
  vec2 pb = p * (1.0 - uLens * 1.4 * uS * uS / max(rho * rho, 0.5 * uS * uS));
  float f1 = fbm(pb * 1.7 + vec2(uT * 0.03, -uT * 0.02)), f2 = fbm(pb * 2.9 - vec2(uT * 0.025, 0.0) + 7.1);
  col += (uBg + drift(f2) * 0.05 * uBgAmt * smoothstep(0.35, 0.8, f1)) * clear;
  col *= uGain * (1.0 - 0.97 * uVoid);
  col = mix(col, vec3(dot(col, vec3(0.333))) * vec3(0.85, 0.95, 1.1), 0.4 * uFrost);
  gl_FragColor = vec4(col, 1.0);
}`;

const c01 = x => x < 0 ? 0 : x > 1 ? 1 : x;
const smooth = x => { x = c01(x); return x * x * (3 - 2 * x); };
const TAU = Math.PI * 2;

function create() {
  const u = v => ({ value: v });
  const shared = { uPrimary: u(new THREE.Color()), uAccent: u(new THREE.Color()), uTint2: u(new THREE.Color()) };
  const A = Object.assign({
    uT: u(0), uDecay: u(0.33), uOmega: u(7), uIn: u(1), uBurst: u(0), uBurstR: u(1), uSpring: u(0), uTurb: u(0.012), uDiffuse: u(0.05),
    uArms: u(1), uFeed: u(0), uFeedR: u(1.75), uKick: u(0), uSnare: u(0), uSnareA: u(0), uHat: u(0), uHatA: u(0), uBass: u(0), uBassR: u(1.8), uWob: u(0),
    uChord: u(0), uChordA: u(0), uEcho: u(0), uEchoA: u(0), uEchoR: u(1.5), uSiren: u(0), uSirenA: u(0), uDrone: u(0), uPlumeA: u(0), uPlumeB: u(0), uFlash: u(0),
  }, shared);
  const V = Object.assign({
    uS: u(0.09), uSinE: u(0.26), uCosE: u(0.97), uLens: u(1), uGain: u(1), uRing: u(0.3), uVoid: u(0), uT: u(0), uBgAmt: u(0.5), uRoll: u(0), uDop: u(0.45), uFrost: u(0),
    uCentre: u(new THREE.Vector2()), uBg: u(new THREE.Color()),
  }, shared);
  const paint = { size: [1024, 512], wrapX: true, advect: { fragment: ADVECT, uniforms: A }, view: { fragment: VIEW, uniforms: V } };
  const col = { bg: new THREE.Color(), pri: new THREE.Color(), acc: new THREE.Color(), bgT: new THREE.Color(), priT: new THREE.Color(), accT: new THREE.Color(), tmp: new THREE.Color() };
  let ctx = null, sig = null, tw = '', first = true, portrait = false, dropW = 0, elev = 0.27;

  function init(c) {
    ctx = c;
    if (c.tier && c.tier.name === 'LOW') paint.size = [768, 384];
    portrait = c.aspect < 1;
    applySignature(c.signature);
  }
  function applySignature(s) {
    sig = s || { bg: '#030306', primary: '#7b4ce8', accent: '#dde6f0', fog: 0.5, pace: 1, scale: 1, twist: '' };
    tw = sig.twist || '';
    col.bgT.set(sig.bg); col.priT.set(sig.primary); col.accT.set(sig.accent);
    if (sig.mixWith) { col.bgT.lerp(col.tmp.set(sig.mixWith.bg), sig.mix); col.priT.lerp(col.tmp.set(sig.mixWith.primary), sig.mix); col.accT.lerp(col.tmp.set(sig.mixWith.accent), sig.mix); }
    if (first) { col.bg.copy(col.bgT); col.pri.copy(col.priT); col.acc.copy(col.accT); first = false; }
  }
  function resize(w, h) { portrait = w / h < 1; }
  // A change of quality as it stands: the canvas at its new size, its picture kept.
  function quality(T, canvas) { paint.size = T && T.name === 'LOW' ? [768, 384] : [1024, 512]; if (canvas) canvas.resize(paint.size[0], paint.size[1]); }

  function update(fs, dt) {
    const F = fs.future, X = fs.fx, N = fs.notes, Vs = F.visitors, D = fs.dna, red = ctx.reduced;
    const k = 1 - Math.exp(-dt / 0.9);
    col.bg.lerp(col.bgT, k); col.pri.lerp(col.priT, k); col.acc.lerp(col.accT, k);
    const hue = (F.harmonicHue + (F.chordIndex % 3 - 1) * 4) / 360;
    V.uBg.value.copy(col.bg);
    shared.uPrimary.value.copy(col.pri).offsetHSL(hue, 0, 0.03 * F.major);
    shared.uAccent.value.copy(col.acc).offsetHSL(hue * 0.6, 0, 0);
    // The neighbour in hue swings slowly from one side of the primary to the other.
    shared.uTint2.value.copy(shared.uPrimary.value).offsetHSL(0.14 * Math.sin(fs.t * 0.09) + 0.05 * Math.sin(fs.t * 0.23 + 1.3), 0.05, 0.02);

    const sparse = tw === 'sparse', arcy = tw === 'arcs', wobbly = tw === 'wobble';
    const scale = sig.scale || 1, pace = sig.pace || 1;
    const live = 1 - fs.standby, quiet = F.airlockVoid, sps = fs.stepSec, t = fs.t;
    const ten = smooth(F.buildTension), breath = F.preDropBreath, fake = F.fakeHold;
    const inb = F.inBreakdown * (1 - ten), third = Math.min(fs.thirdF, 2);
    const washed = Math.max(0, (F.washDissolve - 0.4) / 0.6);
    // The return: how big it was, and how long ago in seconds.
    // (From the score's own position: the same joined late, and across a
    // change of tempo.)
    const since = F.dropSecs, hit = since < 30 ? F.dropW : 0;

    // ---- the flow ----
    A.uT.value = t; V.uT.value = t;
    A.uOmega.value = 7 * pace * (1 + 0.7 * ten + 0.35 * F.peak - 0.4 * inb + 0.5 * X.sweep) * (1 - 0.6 * washed);
    A.uIn.value = (1 + 3.6 * ten + 0.8 * F.breakdownApproach) * (1 - 0.8 * Math.exp(-since * 0.8) * hit);
    // What a second of the music keeps: more in a build, nearly all of it
    // while an echo runs away.
    const keep = Math.min(0.97, 0.6 + 0.2 * ten + 0.22 * X.runaway + 0.1 * washed + 0.06 * inb);
    A.uDecay.value = -Math.log(keep);
    A.uBurstR.value = 1.4 + 11 * since;
    A.uBurst.value = red ? 0 : 11 * hit * Math.exp(-since * 0.7);
    A.uSpring.value = red ? 0 : X.springRing;
    A.uTurb.value = 0.012 + 0.03 * washed + 0.02 * X.smear + 0.012 * D.drift;
    A.uDiffuse.value = 1 - Math.pow(1 - Math.min(0.6, 0.008 + 0.45 * washed + 0.3 * X.smear + 0.2 * X.recede), dt * 60);

    // ---- the light ----
    A.uFeed.value = 1.1 * ((0.55 + 0.6 * fs.dyn) * (1 - 0.55 * inb) * (1 - 0.5 * F.hollow) * (sparse ? 0.6 : 1) * (0.25 + 0.75 * live) + 0.5 * F.peak + X.swell)
      * (1 - quiet) * (1 - 0.7 * breath) * (1 - 0.6 * X.spaceChop);
    A.uArms.value = tw === 'split' ? 2 : 1;
    A.uFeedR.value = 1.4 - 0.45 * ten + 0.25 * inb + (scale > 1.2 ? 0.25 : 0);
    A.uKick.value = 2.2 * N.kickImpact * N.kickImpact * live * (1 - 0.4 * F.half);
    A.uSnare.value = 3 * N.snareCrack * N.snareCrack * live * (arcy ? 1.5 : 1);
    A.uSnareA.value = (2.4 * Math.floor((fs.stepF - 4) / 8)) % TAU;
    A.uHat.value = 0.8 * N.hatShimmer * live;
    A.uHatA.value = (1.7 * Math.floor(fs.stepF / 2)) % TAU;
    A.uBass.value = 1.3 * N.bassHold * live;
    A.uBassR.value = 1.95 - 0.95 * N.bassPitch + 0.12 * N.bassSlideLean;
    A.uWob.value = wobbly ? 1 : 0.6 * D.reese;
    A.uChord.value = 0.8 * N.chordBloom * live + 0.5 * X.ghostThrow;
    A.uChordA.value = F.chordIndex * 2.1 + 0.6 + t * 0.05;
    // A throw's repeats, a dotted eighth apart, each smaller.
    let echo = 0, rep = 0;
    if (X.echoThrow > 0.02 && X.echoAge < 1e8) {
      rep = Math.floor(X.echoAge / 3);
      echo = 6 * X.echoThrow * Math.pow(0.72, rep) * Math.exp(-(X.echoAge - rep * 3) * 1.6);
      A.uEchoA.value = ((fs.stepF - X.echoAge) * 0.37 + 0.6 * X.echoPan) % TAU;
    }
    A.uEcho.value = echo + 2 * X.runaway * (0.6 + 0.4 * Math.cos(fs.stepF * 2.094));
    A.uEchoR.value = 1.5 + 0.12 * Math.min(rep, 6);
    A.uSiren.value = 1.5 * Vs.siren * live; A.uSirenA.value = (t * 1.1) % TAU;
    A.uDrone.value = Vs.drone;
    A.uPlumeA.value = 2.2 * Math.min(1.5, Vs.melodica + Vs.voice + 0.7 * Vs.sigh + X.micPresence + 0.8 * X.newsPresence);
    A.uPlumeB.value = 2.2 * Math.min(1.5, Vs.horn + Vs.perc * (0.4 + 0.6 * N.hatShimmer));
    A.uFlash.value = 9 * hit * Math.exp(-since * 6) + 8 * fake * F.dropImpact;

    // ---- the eye ----
    // It looks down on the disc at an angle: nearer the edge through a
    // build, thrown open by the return, open and calm in a breakdown,
    // and face on as the track washes out.
    let e = 0.27 + 0.08 * Math.sin(t * 0.05) + 0.07 * third + (portrait ? 0.14 : 0);
    e += (0.44 - e) * 0.7 * inb;
    e += (0.11 - e) * ten;
    e += 0.38 * hit * Math.exp(-since * 0.5);
    e += (0.9 - e) * washed;
    elev += (Math.min(1.2, e) - elev) * (red ? 1 - Math.exp(-dt / 2) : 1 - Math.exp(-dt / 0.25));
    V.uSinE.value = Math.sin(elev); V.uCosE.value = Math.cos(elev);
    const zoom = (1 + 0.3 * ten) * (1 - 0.18 * hit * Math.exp(-since * 1.2)) * (1 - 0.2 * X.recede) * (1 + 0.03 * Math.sin(t * 0.13)) * (1 + 0.012 * N.kickImpact * live);
    V.uS.value = 0.105 * (portrait ? 0.62 : 1) / Math.sqrt(scale) * (red ? 1 : zoom);
    V.uRoll.value = red ? 0 : 0.12 * Math.sin(t * 0.07) + 0.03 * N.bassSlideLean;
    V.uCentre.value.set(0.02 * Math.sin(t * 0.09), 0.03 + 0.02 * Math.cos(t * 0.06));
    V.uLens.value = 1 + 0.5 * ten;
    V.uGain.value = (1.0 + 0.3 * F.peak + 0.6 * hit * Math.exp(-since * 1.5)) * (1 - 0.55 * breath) * (1 - 0.3 * fake);
    // The breath owns the ring: everything else has stopped.
    V.uRing.value = 0.3 + 0.9 * ten + 0.8 * breath + 0.5 * hit * Math.exp(-since * 2);
    V.uVoid.value = quiet;
    V.uBgAmt.value = (0.5 + 0.8 * inb + 0.6 * washed) * (0.5 + (sig.fog === undefined ? 0.5 : sig.fog));
    V.uFrost.value = X.cloudFreeze;
  }

  return { paint, init, applySignature, update, resize, quality, dispose() {} };
}

export default { id: 'gravity_light', name: 'Gravity Well (painted)', genre: 'Dubstep and grime', painted: true, create };
