// The optics: every world is drawn into a half-float target, and the
// picture the eye gets is made from that and from softer copies of it.
// Everything before the last pass is linear light.
//
//   scene (multisampled)
//     -> soft1 (half size), soft2 (quarter), soft3 (eighth), soft4 (sixteenth): the picture,
//        out of focus by degrees
//     -> bloom: what is bright in soft2, down and back up
//     -> trail (half size, kept from frame to frame): light that lingers
//     -> out: the look, tone-mapped and converted for the display, once
//
// Two things in the last pass are for Eli's eye (2027-01-01: "still
// seeing hard lines here and there; they really don't work well", and
// "overlay effects on top ... like a watercolor filter"):
//   - nothing on the glass changes steeply (`base`, below): a hard edge
//     or a line cannot reach the screen, whatever a world draws;
//   - LOOKS, drawn over any world and faded from one to the next.
//
// A world that keeps its own softness and its own memory says `direct`
// (engine.js): its picture goes to the last pass as it was drawn, at the
// pixels it was drawn at, with the rule against steepness left off, and
// only the passes the look in use reads are run (the glow's, and a
// trail for the looks that show one).
//
// No example passes from Three.js: a triangle and five small shaders.
import * as THREE from './three.js';

export const LOOKS = ['Clear', 'Watercolour', 'Oil', 'Dream', 'Liquid glass', 'Ink trails'];

const VERT = `varying vec2 vUv; void main(){ vUv = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }`;

// (uPart: the share of the source that holds the picture, when the world
// was drawn into a part of its buffer; 1 otherwise.)
const DOWN = `precision highp float; varying vec2 vUv; uniform sampler2D tSrc; uniform vec2 uTexel, uPart; uniform float uKnee;
void main(){
  vec2 h = uTexel * 0.5, u = vUv * uPart, m = uPart - uTexel * 0.5;
  vec3 c = texture2D(tSrc, min(u, m)).rgb * 4.0;
  c += texture2D(tSrc, min(u - h, m)).rgb + texture2D(tSrc, min(u + h, m)).rgb;
  c += texture2D(tSrc, min(u + vec2(h.x, -h.y), m)).rgb + texture2D(tSrc, min(u + vec2(-h.x, h.y), m)).rgb;
  c *= 0.125;
  if (uKnee > 0.0) { float l = max(c.r, max(c.g, c.b)); c *= smoothstep(uKnee * 0.5, uKnee * 1.6, l); }
  gl_FragColor = vec4(min(c, vec3(24.0)), 1.0);
}`;
const UP = `precision highp float; varying vec2 vUv; uniform sampler2D tSrc, tAdd; uniform vec2 uTexel; uniform float uMix;
void main(){
  vec2 h = uTexel * 0.5;
  vec3 c = texture2D(tSrc, vUv + vec2(-h.x * 2.0, 0.0)).rgb + texture2D(tSrc, vUv + vec2(h.x * 2.0, 0.0)).rgb;
  c += texture2D(tSrc, vUv + vec2(0.0, h.y * 2.0)).rgb + texture2D(tSrc, vUv + vec2(0.0, -h.y * 2.0)).rgb;
  c += (texture2D(tSrc, vUv + vec2(-h.x, h.y)).rgb + texture2D(tSrc, vUv + vec2(h.x, h.y)).rgb
      + texture2D(tSrc, vUv + vec2(-h.x, -h.y)).rgb + texture2D(tSrc, vUv + vec2(h.x, -h.y)).rgb) * 2.0;
  gl_FragColor = vec4(mix(texture2D(tAdd, vUv).rgb, c / 12.0, uMix), 1.0);
}`;

const NOISE = `
float hash(vec2 p){ p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float vnoise(vec2 p){ vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y); }
float fbm(vec2 p){ return 0.5 * vnoise(p) + 0.3 * vnoise(p * 2.03 + 11.7) + 0.2 * vnoise(p * 4.1 + 3.1); }`;

// Light that lingers: what was there last frame, drifting outward and a
// little round, under what is there now.
const TRAIL = `precision highp float; varying vec2 vUv; uniform sampler2D tNow, tPrev; uniform float uKeep, uFlow, uAspect, uStep, uTintK; uniform vec3 uTint;
${NOISE}
void main(){
  vec2 c = vUv - 0.5, p = vec2(c.x * uAspect, c.y);
  vec2 curl = vec2(vnoise(p * 2.3 + uFlow * 0.07), vnoise(p * 2.3 + 5.2 - uFlow * 0.06)) - 0.5;
  // (How far it moves and how far it takes the tint are by the time that
  // passed, like what it keeps: the same trail at any rate of frames.)
  vec3 prev = texture2D(tPrev, vUv - (c * 0.006 - curl * 0.004) * uStep).rgb;
  float l = max(prev.r, max(prev.g, prev.b));
  prev = mix(prev, uTint * l, uTintK) * uKeep;
  gl_FragColor = vec4(max(texture2D(tNow, vUv).rgb, prev), 1.0);
}`;

const OUT = `precision highp float; varying vec2 vUv;
uniform sampler2D tScene, tSoft1, tSoft2, tSoft3, tSoft4, tBloom, tTrail; uniform vec2 uRes, uPart, uPartMax;
uniform float uBloom, uExposure, uCA, uSag, uVignette, uGrain, uTime, uWarm, uSlice, uDrift, uFlow, uSoft, uLookMix, uDirect, uGray, uRaw;
uniform int uLookA, uLookB;
uniform vec3 uTintA, uTintB;
${NOISE}
vec3 aces(vec3 x){ return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0); }
float peak(vec3 c){ return max(c.r, max(c.g, c.b)); }
// The rule no world can break: nothing on the glass changes steeply.
// How steep the picture is round a place is read off its out-of-focus
// copies (the scene against the quarter, the half against the eighth,
// the quarter against the sixteenth), which see an edge from well to
// either side of it; and there the place is given the coarse copies. So
// a hard edge, or a line, comes out as a gradient a fiftieth of the
// picture wide, whatever drew it; and
// where nothing is steep (grain, a soft shading) the scene is untouched,
// so the picture is not simply out of focus.
vec3 base(vec2 uv){
  vec3 s = texture2D(tScene, min(uv * uPart, uPartMax)).rgb;
  if (uDirect > 0.5) return s;
  vec3 b1 = texture2D(tSoft1, uv).rgb, b2 = texture2D(tSoft2, uv).rgb, b3 = texture2D(tSoft3, uv).rgb, b4 = texture2D(tSoft4, uv).rgb;
  float n = 0.08 + peak(b4) * 0.55;
  float steep = max(max(peak(abs(s - b2)), peak(abs(b1 - b3)) * 1.3), peak(abs(b2 - b4)) * 1.5) / n;
  // The softness dial moves the bar, not only the amount: at its top a
  // faint edge is an edge too.
  float k = smoothstep(mix(0.30, 0.012, uSoft), mix(1.0, 0.10, uSoft), steep) * smoothstep(0.0, 0.08, uSoft);
  return mix(s, mix(b3, b4, 0.5), k);
}
vec3 look(int k, vec2 uv, vec2 p){
  if (k == 1) {
    // Watercolour: edges that wander, washes in steps, pigment pooled
    // where a wash stops, and the paper's grain.
    vec2 w = vec2(fbm(p * 3.0 + uFlow * 0.05), fbm(p * 3.0 + 7.3 - uFlow * 0.04)) - 0.5;
    vec2 u = uv + w * 0.022;
    vec3 a = texture2D(tSoft1, u).rgb, b = texture2D(tSoft2, u + w * 0.012).rgb;
    vec3 c = mix(a, b, 0.6);
    float l = peak(c) + 1e-4, q = l * 4.0;
    float wash = (floor(q) + smoothstep(0.25, 0.75, fract(q))) / 4.0;
    c *= mix(1.0, wash / l, 0.7);
    c *= 1.0 + 2.2 * peak(abs(a - b));
    c *= 0.78 + 0.44 * fbm(p * 38.0);
    return c + texture2D(tTrail, u).rgb * 0.15;
  }
  if (k == 2) {
    // Oil: of four patches round each place, the calmest one is the
    // paint; and the brush leaves its stroke.
    vec2 r = vec2(9.0) / uRes;
    vec3 best = vec3(0.0); float wsum = 0.0;
    for (int i = 0; i < 4; i++) {
      vec2 o = vec2(i < 2 ? -1.0 : 1.0, mod(float(i), 2.0) < 0.5 ? -1.0 : 1.0) * r;
      vec3 m = texture2D(tSoft1, uv + o).rgb, m2 = texture2D(tSoft2, uv + o * 2.0).rgb;
      // (By weight and not by choice: a choice leaves a hard seam.)
      float w = 1.0 / (0.002 + dot(m - m2, m - m2) * 40.0);
      best += m * w; wsum += w;
    }
    best = mix(best / wsum, texture2D(tSoft2, uv).rgb, 0.25);
    float ang = fbm(p * 2.0 + uFlow * 0.03) * 6.283;
    float stroke = vnoise(vec2(dot(p, vec2(cos(ang), sin(ang))) * 9.0, dot(p, vec2(-sin(ang), cos(ang))) * 90.0));
    return best * (0.82 + 0.36 * stroke) * 1.1;
  }
  if (k == 3) {
    // Dream: out of focus, and the light hangs in the air behind itself.
    return base(uv) * 0.45 + texture2D(tSoft2, uv).rgb * 0.75 + texture2D(tTrail, uv).rgb * 0.7;
  }
  if (k == 4) {
    // Liquid glass: the picture through slow water.
    float e = 0.02;
    vec2 q = p * 2.6 + vec2(uFlow * 0.06, -uFlow * 0.05);
    float n0 = fbm(q);
    vec2 g = vec2(fbm(q + vec2(e, 0.0)) - n0, fbm(q + vec2(0.0, e)) - n0) / e;
    vec2 u = uv + g * 0.02;
    vec3 c = mix(base(u), texture2D(tSoft1, u).rgb, 0.5);
    return c * (1.0 + 0.5 * smoothstep(0.5, 1.4, length(g))) + texture2D(tSoft2, u).rgb * 0.25;
  }
  if (k == 5) {
    // Ink trails: mostly the light that lingers.
    return base(uv) * 0.5 + texture2D(tTrail, uv).rgb * 1.15;
  }
  if (uDirect > 0.5) return base(uv);
  return base(uv) + texture2D(tTrail, uv).rgb * 0.12;
}
void main(){
  vec2 uv = vUv, c = uv - 0.5;
  // The tape brake: the picture sags, more toward the sides.
  uv.y += uSag * (0.035 * c.x * c.x * 4.0 - 0.012);
  // A catch: a few rows held a little to one side.
  if (uSlice > 0.0) { float row = floor(uv.y * 14.0); uv.x += (hash(vec2(row, floor(uTime * 9.0))) - 0.5) * 0.05 * uSlice * step(0.6, hash(vec2(row * 3.1, floor(uTime * 5.0)))); }
  vec2 p = c * vec2(uRes.x / uRes.y, 1.0);
  float r2 = dot(c, c);
  vec2 d = c * r2 * uCA * 6.0;
  // (The harness's plain picture: the world, exposed and converted, and
  // nothing of the optics.)
  if (uRaw > 0.5) { gl_FragColor = vec4(pow(aces(texture2D(tScene, min(uv * uPart, uPartMax)).rgb * uExposure), vec3(1.0 / 2.2)), 1.0); return; }
  vec3 col = look(uLookA, uv, p);
  if (uLookMix > 0.001) col = mix(col, look(uLookB, uv, p), uLookMix);
  if (uCA > 0.0001) col = vec3(mix(col.r, texture2D(tSoft1, uv + d).r, 0.7), col.g, mix(col.b, texture2D(tSoft1, uv - d).b, 0.7));
  // The glow is where the colour moves: a slow field between the
  // preset's two colours drifts through it, and leaves a veil in the air.
  float f1 = sin(p.x * 1.9 + uFlow * 0.13 + sin(p.y * 1.3 - uFlow * 0.09) * 1.4);
  float f2 = sin(p.y * 2.3 - uFlow * 0.11 + sin(p.x * 1.1 + uFlow * 0.07) * 1.7);
  float fld = 0.5 + 0.5 * f1 * f2;
  vec3 tint = mix(uTintA, uTintB, smoothstep(0.25, 0.75, fld));
  tint /= max(0.001, peak(tint));
  vec3 glow = texture2D(tBloom, uv).rgb;
  float gl = peak(glow);
  col += mix(glow, tint * gl * 1.25, uDrift * 0.55) * uBloom;
  col += tint * uDrift * (0.006 + 0.03 * gl) * (0.4 + 0.6 * fld);
  col *= uExposure;
  col *= 1.0 - uVignette * smoothstep(0.12, 0.85, r2 * 1.9);
  col = mix(col, col * vec3(1.08, 0.98, 0.86), uWarm);
  if (uGray > 0.5) col = vec3(dot(col, vec3(0.2126, 0.7152, 0.0722)));
  col = aces(col);
  col = pow(col, vec3(1.0 / 2.2));
  // Grain after the curve: it breaks the bands of a dark gradient on an
  // 8-bit screen, and a little is for the tape.
  float g = hash(gl_FragCoord.xy + fract(uTime) * 91.7) - 0.5;
  col += g * (1.5 / 255.0 + uGrain * 0.03);
  gl_FragColor = vec4(col, 1.0);
}`;

export function createPost(renderer, samples) {
  const gl = renderer.getContext();
  const half = !!(renderer.capabilities.isWebGL2 && gl.getExtension('EXT_color_buffer_float') || gl.getExtension('EXT_color_buffer_half_float'));
  const type = half ? THREE.HalfFloatType : THREE.UnsignedByteType;
  const opt = depth => ({ type, format: THREE.RGBAFormat, depthBuffer: depth, stencilBuffer: false, minFilter: THREE.LinearFilter, magFilter: THREE.LinearFilter, generateMipmaps: false });
  const rt = () => new THREE.WebGLRenderTarget(2, 2, opt(false));
  // The scene's own target is multisampled: the edges of things are the
  // first place a picture looks cheap.
  const scene = new THREE.WebGLRenderTarget(4, 4, Object.assign(opt(true), { samples: samples === undefined ? 4 : samples }));
  const soft1 = rt(), soft2 = rt(), soft3 = rt(), soft4 = rt(), chain = [rt(), rt(), rt()], ups = [rt(), rt()], trail = [rt(), rt()];
  const cam = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
  const tri = new THREE.BufferGeometry();
  tri.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), 3));
  tri.setAttribute('uv', new THREE.BufferAttribute(new Float32Array([0, 0, 2, 0, 0, 2]), 2));
  const mat = (frag, uniforms) => new THREE.ShaderMaterial({ vertexShader: VERT, fragmentShader: frag, uniforms, depthTest: false, depthWrite: false });
  const mDown = mat(DOWN, { tSrc: { value: null }, uTexel: { value: new THREE.Vector2() }, uPart: { value: new THREE.Vector2(1, 1) }, uKnee: { value: 0 } });
  const mUp = mat(UP, { tSrc: { value: null }, tAdd: { value: null }, uTexel: { value: new THREE.Vector2() }, uMix: { value: 0.6 } });
  const mTrail = mat(TRAIL, { tNow: { value: soft1.texture }, tPrev: { value: null }, uKeep: { value: 0.9 }, uStep: { value: 1 }, uTintK: { value: 0.03 }, uFlow: { value: 0 }, uAspect: { value: 1 }, uTint: { value: new THREE.Color(1, 1, 1) } });
  const U = {
    tScene: { value: scene.texture }, tSoft1: { value: soft1.texture }, tSoft2: { value: soft2.texture }, tSoft3: { value: soft3.texture }, tSoft4: { value: soft4.texture }, tBloom: { value: null }, tTrail: { value: null },
    uRes: { value: new THREE.Vector2() }, uPart: { value: new THREE.Vector2(1, 1) }, uPartMax: { value: new THREE.Vector2(1, 1) },
    uBloom: { value: 0.9 }, uExposure: { value: 1 }, uCA: { value: 0 }, uSag: { value: 0 }, uVignette: { value: 0.35 },
    uGrain: { value: 0.3 }, uTime: { value: 0 }, uWarm: { value: 0 }, uSlice: { value: 0 },
    uDrift: { value: 0.7 }, uFlow: { value: 0 }, uTintA: { value: new THREE.Color(1, 1, 1) }, uTintB: { value: new THREE.Color(1, 1, 1) },
    uSoft: { value: 0.5 }, uDirect: { value: 0 }, uGray: { value: 0 }, uRaw: { value: 0 }, uLookA: { value: 0 }, uLookB: { value: 0 }, uLookMix: { value: 0 },
  };
  const mOut = mat(OUT, U);
  const quad = new THREE.Mesh(tri, mDown);
  quad.frustumCulled = false;
  const qs = new THREE.Scene(); qs.add(quad);
  const flat = rt();
  const black = new THREE.DataTexture(new Uint8Array([0, 0, 0, 255]), 1, 1); black.needsUpdate = true;
  let levels = 3, W = 4, H = 4, flip = 0, fresh = true, painted = false;
  // How bright a place must be before the glow takes it (0.2, as every world has had it; the Optical Desk
  // asks for a high one, so that only its hottest crests glow and no veil lies over its middle tones).
  let bloomKnee = 0.2;
  // What the harness may leave out, one at a time, to see what each costs.
  const bypass = { trail: false, bloom: false, raw: false };
  // The engine's stopwatch (engine.js): a name for the passes that follow.
  let mark = null;
  const usesBase = k => k === 0 || k === 3 || k === 4 || k === 5, usesTrail = (k, direct) => k === 1 || k === 3 || k === 5 || (k === 0 && !direct);

  function pass(material, src, dst) {
    quad.material = material;
    if (src && material.uniforms.tSrc) {
      material.uniforms.tSrc.value = src.texture;
      material.uniforms.uTexel.value.set(1 / src.width, 1 / src.height);
    }
    renderer.setRenderTarget(dst);
    renderer.render(qs, cam);
  }

  return {
    uniforms: U, halfFloat: half, bypass, setMark(f) { mark = f; }, get samples() { return scene.samples; },
    // w, h: the pixels a world is drawn at. ow, oh: the screen's.
    resize(w, h, bloomLevels, ow, oh) {
      W = Math.max(2, w | 0); H = Math.max(2, h | 0); levels = Math.max(1, Math.min(3, bloomLevels | 0));
      const sw = n => Math.max(2, W >> n), sh = n => Math.max(2, H >> n);
      if (painted) { scene.setSize(4, 4); flat.setSize(W, H); } else { scene.setSize(W, H); flat.setSize(2, 2); }
      soft1.setSize(sw(1), sh(1)); soft2.setSize(sw(2), sh(2)); soft3.setSize(sw(3), sh(3)); soft4.setSize(sw(4), sh(4));
      trail[0].setSize(sw(1), sh(1)); trail[1].setSize(sw(1), sh(1));
      for (let i = 0; i < 3; i++) chain[i].setSize(sw(i + 3), sh(i + 3));
      for (let i = 0; i < 2; i++) ups[i].setSize(sw(i + 3), sh(i + 3));
      U.uRes.value.set(ow || W, oh || H);
      mTrail.uniforms.uAspect.value = W / H;
      fresh = true; U.uPart.value.set(1, 1); U.uPartMax.value.set(1, 1);
    },
    // time: seconds, for grain. dt: seconds since the last frame. flow:
    // the music's own time (it slows with the tape), for what drifts.
    render(world, camera, time, dt, flow) {
      if (mark) mark('world');
      renderer.setRenderTarget(scene);
      renderer.clear();
      renderer.render(world, camera);
      this.finish(scene, time, dt, flow);
    },
    // A painted world (canvas.js) has no scene of things: it draws its
    // picture into `flat`, which has no depth and one sample, and the
    // scene's own target is put away while it does.
    get flat() { return flat; },
    setPainted(on) { painted = !!on; this.resize(W, H, levels, U.uRes.value.x, U.uRes.value.y); },
    setDirect(on) { U.uDirect.value = on ? 1 : 0; },
    setBloomKnee(v) { bloomKnee = v > 0.01 ? v : 0.01; },
    // The world was drawn into the lower left pw by ph pixels of its
    // buffer (the engine's way of drawing fewer pixels with nothing made
    // or thrown away): the passes that read it read that part.
    setPart(pw, ph) { U.uPart.value.set(pw / W, ph / H); U.uPartMax.value.set((pw - 0.5) / W, (ph - 0.5) / H); },
    // Everything after the picture: `src` is the scene's target or `flat`.
    finish(scene, time, dt, flow) {
      U.tScene.value = scene.texture;
      U.uRaw.value = bypass.raw ? 1 : 0; U.uTime.value = time;
      if (bypass.raw) { if (mark) mark('out'); pass(mOut, null, null); return; }
      // Only what the look in use reads is made.
      const direct = U.uDirect.value > 0.5, a = U.uLookA.value, b = U.uLookB.value, mixing = U.uLookMix.value > 0.001;
      const need4 = !direct && (usesBase(a) || (mixing && usesBase(b)));
      const needTrail = !bypass.trail && (usesTrail(a, direct) || (mixing && usesTrail(b, direct)));
      if (mark) mark('soft');
      mDown.uniforms.uKnee.value = 0;
      mDown.uniforms.uPart.value.copy(U.uPart.value);
      pass(mDown, scene, soft1);
      mDown.uniforms.uPart.value.set(1, 1);
      pass(mDown, soft1, soft2);
      pass(mDown, soft2, soft3);
      if (need4) pass(mDown, soft3, soft4);
      let src = null;
      if (!bypass.bloom) {
        if (mark) mark('bloom');
        mDown.uniforms.uKnee.value = bloomKnee;
        pass(mDown, soft3, chain[0]);
        mDown.uniforms.uKnee.value = 0;
        for (let i = 1; i < levels; i++) pass(mDown, chain[i - 1], chain[i]);
        src = chain[levels - 1];
        for (let i = levels - 2; i >= 0; i--) { mUp.uniforms.tAdd.value = chain[i].texture; pass(mUp, src, ups[i]); src = ups[i]; }
      }
      // The trail: what it keeps, how far it drifts and how far it takes
      // the tint are all by the time that passed; nothing at all on the
      // first frame after a resize, or after a while unused.
      if (needTrail) {
        if (mark) mark('trail');
        const T = mTrail.uniforms, k = Math.min(6, (dt || 0.016) * 60);
        T.tPrev.value = trail[flip].texture;
        T.uKeep.value = fresh ? 0 : Math.pow(0.945, k);
        T.uStep.value = k; T.uTintK.value = 1 - Math.pow(0.97, k);
        T.uFlow.value = flow || 0; T.uTint.value.copy(U.uTintA.value).lerp(U.uTintB.value, 0.5 + 0.5 * Math.sin((flow || 0) * 0.1));
        fresh = false;
        pass(mTrail, null, trail[1 - flip]);
        flip = 1 - flip;
      } else fresh = true;
      U.tTrail.value = needTrail ? trail[flip].texture : black;
      U.tBloom.value = src ? src.texture : black;
      if (mark) mark('out');
      pass(mOut, null, null);
    },
    dispose() {
      [scene, flat, soft1, soft2, soft3, soft4, ...chain, ...ups, ...trail].forEach(t => t.dispose());
      black.dispose(); tri.dispose(); mDown.dispose(); mUp.dispose(); mTrail.dispose(); mOut.dispose();
    },
  };
}
