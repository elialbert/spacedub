// The optics: the scene into a half-float target, a dual-filter bloom
// down and back up, and one composite that tone-maps and converts to the
// display once. Everything before the composite is linear light.
//
// No example passes from Three.js: a triangle, four small shaders.
import * as THREE from './three.js';

const VERT = `varying vec2 vUv; void main(){ vUv = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }`;

// The first step down also keeps only what is bright enough to glow.
const DOWN = `precision highp float; varying vec2 vUv; uniform sampler2D tSrc; uniform vec2 uTexel; uniform float uKnee;
void main(){
  vec2 h = uTexel * 0.5;
  vec3 c = texture2D(tSrc, vUv).rgb * 4.0;
  c += texture2D(tSrc, vUv - h).rgb + texture2D(tSrc, vUv + h).rgb;
  c += texture2D(tSrc, vUv + vec2(h.x, -h.y)).rgb + texture2D(tSrc, vUv + vec2(-h.x, h.y)).rgb;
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
const OUT = `precision highp float; varying vec2 vUv;
uniform sampler2D tScene, tBloom; uniform vec2 uRes;
uniform float uBloom, uExposure, uCA, uSag, uVignette, uGrain, uTime, uWarm, uSlice, uDrift, uFlow;
uniform vec3 uTintA, uTintB;
vec3 aces(vec3 x){ return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0); }
float hash(vec2 p){ p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
void main(){
  vec2 uv = vUv, c = uv - 0.5;
  // The tape brake: the picture sags, more toward the sides.
  uv.y += uSag * (0.035 * c.x * c.x * 4.0 - 0.012) ;
  // A catch: a few rows held a little to one side.
  if (uSlice > 0.0) { float row = floor(uv.y * 14.0); uv.x += (hash(vec2(row, floor(uTime * 9.0))) - 0.5) * 0.05 * uSlice * step(0.6, hash(vec2(row * 3.1, floor(uTime * 5.0)))); }
  float r2 = dot(c, c);
  vec2 d = c * r2 * uCA * 6.0;
  vec3 col;
  if (uCA > 0.0001) {
    col = vec3(texture2D(tScene, uv + d).r, texture2D(tScene, uv).g, texture2D(tScene, uv - d).b);
  } else col = texture2D(tScene, uv).rgb;
  // The glow is where the colour moves: a slow field between the
  // preset's two colours drifts through it, and leaves a veil in the air.
  vec2 fp = c * vec2(uRes.x / uRes.y, 1.0);
  float f1 = sin(fp.x * 1.9 + uFlow * 0.13 + sin(fp.y * 1.3 - uFlow * 0.09) * 1.4);
  float f2 = sin(fp.y * 2.3 - uFlow * 0.11 + sin(fp.x * 1.1 + uFlow * 0.07) * 1.7);
  float fld = 0.5 + 0.5 * f1 * f2;
  vec3 tint = mix(uTintA, uTintB, smoothstep(0.25, 0.75, fld));
  tint /= max(0.001, max(tint.r, max(tint.g, tint.b)));
  vec3 glow = texture2D(tBloom, uv).rgb;
  float gl = max(glow.r, max(glow.g, glow.b));
  col += mix(glow, tint * gl * 1.25, uDrift * 0.55) * uBloom;
  col += tint * uDrift * (0.006 + 0.03 * gl) * (0.4 + 0.6 * fld);
  col *= uExposure;
  float vig = 1.0 - uVignette * smoothstep(0.12, 0.85, r2 * 1.9);
  col *= vig;
  col = mix(col, col * vec3(1.08, 0.98, 0.86), uWarm);
  col = aces(col);
  col = pow(col, vec3(1.0 / 2.2));
  // Grain after the curve: it is there to break the bands of a dark
  // gradient on an 8-bit screen, and a little for the tape.
  float g = hash(gl_FragCoord.xy + fract(uTime) * 91.7) - 0.5;
  col += g * (1.5 / 255.0 + uGrain * 0.03);
  gl_FragColor = vec4(col, 1.0);
}`;

export function createPost(renderer, samples) {
  const gl = renderer.getContext();
  const half = !!(renderer.capabilities.isWebGL2 && gl.getExtension('EXT_color_buffer_float') || gl.getExtension('EXT_color_buffer_half_float'));
  const type = half ? THREE.HalfFloatType : THREE.UnsignedByteType;
  const opt = depth => ({ type, format: THREE.RGBAFormat, depthBuffer: depth, stencilBuffer: false, minFilter: THREE.LinearFilter, magFilter: THREE.LinearFilter, generateMipmaps: false });
  // The scene's own target is multisampled: the edges of things are the
  // first place a picture looks cheap.
  const scene = new THREE.WebGLRenderTarget(4, 4, Object.assign(opt(true), { samples: samples === undefined ? 4 : samples }));
  const chain = [0, 1, 2, 3].map(() => new THREE.WebGLRenderTarget(2, 2, opt(false)));
  const ups = [0, 1, 2].map(() => new THREE.WebGLRenderTarget(2, 2, opt(false)));
  const cam = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
  const tri = new THREE.BufferGeometry();
  tri.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), 3));
  tri.setAttribute('uv', new THREE.BufferAttribute(new Float32Array([0, 0, 2, 0, 0, 2]), 2));
  const mat = (frag, uniforms) => new THREE.ShaderMaterial({ vertexShader: VERT, fragmentShader: frag, uniforms, depthTest: false, depthWrite: false });
  const mDown = mat(DOWN, { tSrc: { value: null }, uTexel: { value: new THREE.Vector2() }, uKnee: { value: 0 } });
  const mUp = mat(UP, { tSrc: { value: null }, tAdd: { value: null }, uTexel: { value: new THREE.Vector2() }, uMix: { value: 0.6 } });
  const U = {
    tScene: { value: scene.texture }, tBloom: { value: null }, uRes: { value: new THREE.Vector2() },
    uBloom: { value: 0.9 }, uExposure: { value: 1 }, uCA: { value: 0 }, uSag: { value: 0 }, uVignette: { value: 0.35 },
    uGrain: { value: 0.3 }, uTime: { value: 0 }, uWarm: { value: 0 }, uSlice: { value: 0 },
    uDrift: { value: 0.7 }, uFlow: { value: 0 }, uTintA: { value: new THREE.Color(1, 1, 1) }, uTintB: { value: new THREE.Color(1, 1, 1) },
  };
  const mOut = mat(OUT, U);
  const quad = new THREE.Mesh(tri, mDown);
  quad.frustumCulled = false;
  const qs = new THREE.Scene(); qs.add(quad);
  let levels = 3, W = 4, H = 4;

  function pass(material, src, dst) {
    quad.material = material;
    if (material.uniforms.tSrc) {
      material.uniforms.tSrc.value = src.texture;
      material.uniforms.uTexel.value.set(1 / src.width, 1 / src.height);
    }
    renderer.setRenderTarget(dst);
    renderer.render(qs, cam);
  }

  return {
    uniforms: U, halfFloat: half,
    // w, h: the drawing buffer's pixels. bloomLevels: 1 to 4.
    resize(w, h, bloomLevels) {
      W = Math.max(2, w | 0); H = Math.max(2, h | 0); levels = Math.max(1, Math.min(4, bloomLevels | 0));
      scene.setSize(W, H);
      for (let i = 0; i < 4; i++) chain[i].setSize(Math.max(2, W >> (i + 1)), Math.max(2, H >> (i + 1)));
      for (let i = 0; i < 3; i++) ups[i].setSize(Math.max(2, W >> (i + 1)), Math.max(2, H >> (i + 1)));
      U.uRes.value.set(W, H);
    },
    render(world, camera, time) {
      renderer.setRenderTarget(scene);
      renderer.clear();
      renderer.render(world, camera);
      mDown.uniforms.uKnee.value = 0.2;
      pass(mDown, scene, chain[0]);
      mDown.uniforms.uKnee.value = 0;
      for (let i = 1; i < levels; i++) pass(mDown, chain[i - 1], chain[i]);
      let src = chain[levels - 1];
      for (let i = levels - 2; i >= 0; i--) { mUp.uniforms.tAdd.value = chain[i].texture; pass(mUp, src, ups[i]); src = ups[i]; }
      U.tBloom.value = src.texture; U.uTime.value = time;
      pass(mOut, scene, null);
    },
    dispose() {
      scene.dispose(); chain.forEach(t => t.dispose()); ups.forEach(t => t.dispose());
      tri.dispose(); mDown.dispose(); mUp.dispose(); mOut.dispose();
    },
  };
}
