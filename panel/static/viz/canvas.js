// The canvas: light that stays. One small picture kept from frame to
// frame; each frame what is on it is carried along a field of flow, fades
// a little, and a world's painter adds light to it. Then the painter's
// `view` turns the canvas into the picture for the optics (post.js).
//
// This is the other way to make a world (Eli, 2027-01-01: the worlds of
// solid things "burn too much" and every edge had to be patched). Nothing
// here has an edge to begin with: a painter can only add light and move
// it, and two passes over a small picture are the whole cost.
//
//   const c = createCanvas(THREE, renderer, spec)
//   spec.size     [w, h] of the canvas, whatever the screen
//   spec.wrapX    the canvas goes round in x (an angle)
//   spec.advect   { fragment, uniforms }: reads tPrev at vUv (uTexel is a
//                 texel, uDt the music's seconds this step), writes the
//                 canvas as it is after the step. A world that keeps
//                 nothing leaves it out, and is only its view.
//   spec.view     { fragment, uniforms }: reads tCanvas, writes the picture
//                 (uAspect is the picture's width over its height).
//                 Or { fragments: [..], first, uniforms }: several views
//                 over the same uniforms, one shown at a time (Flow's
//                 scenes). `first` is compiled now; another is compiled
//                 when prepare(i) asks, off the frame where the browser
//                 can, and use(i) shows it once it is ready (and says
//                 whether it did), so no shader is built on a drawn frame
//   c.step(dt)    one step of the canvas
//   c.view(target, aspect, w, h)   into the target's lower left w by h
//                 pixels (all of it, when they are not given): the
//                 engine draws fewer pixels when frames are late, into
//                 the same buffer, so nothing is made or thrown away
//   c.resize(w, h) another size, what is on it carried over in one pass
//                 (a change of quality keeps the picture)
//   c.clear()
export function createCanvas(THREE, renderer, spec) {
  const gl = renderer.getContext();
  const half = !!(renderer.capabilities.isWebGL2 && gl.getExtension('EXT_color_buffer_float') || gl.getExtension('EXT_color_buffer_half_float'));
  let [w, h] = spec.size;
  const rt = () => {
    const t = new THREE.WebGLRenderTarget(w, h, { type: half ? THREE.HalfFloatType : THREE.UnsignedByteType, format: THREE.RGBAFormat, depthBuffer: false, stencilBuffer: false, minFilter: THREE.LinearFilter, magFilter: THREE.LinearFilter, generateMipmaps: false });
    if (spec.wrapX) t.texture.wrapS = THREE.RepeatWrapping;
    return t;
  };
  let buf = [rt(), rt()];
  let flip = 0;
  const VERT = 'varying vec2 vUv; void main(){ vUv = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }';
  const tri = new THREE.BufferGeometry();
  tri.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), 3));
  tri.setAttribute('uv', new THREE.BufferAttribute(new Float32Array([0, 0, 2, 0, 0, 2]), 2));
  const mat = (frag, uniforms) => new THREE.ShaderMaterial({ vertexShader: VERT, fragmentShader: frag, uniforms, depthTest: false, depthWrite: false });
  const A = Object.assign(spec.advect ? spec.advect.uniforms : {}, { tPrev: { value: null }, uTexel: { value: new THREE.Vector2(1 / w, 1 / h) }, uDt: { value: 0 }, uFloor: { value: half ? 0 : 0.6 / 255 } });
  const V = Object.assign(spec.view.uniforms, { tCanvas: { value: null }, uAspect: { value: 1 } });
  const frags = spec.view.fragments || [spec.view.fragment], first = spec.view.first || 0;
  const views = frags.map(() => null), ready = frags.map(() => false);
  views[first] = mat(frags[first], V); ready[first] = true;
  let mView = views[first], shown = first;
  const mAdv = spec.advect ? mat(spec.advect.fragment, A) : null;
  const mCopy = mat('precision highp float; varying vec2 vUv; uniform sampler2D tSrc; void main(){ gl_FragColor = texture2D(tSrc, vUv); }', { tSrc: { value: null } });
  const quad = new THREE.Mesh(tri, mView);
  quad.frustumCulled = false;
  const qs = new THREE.Scene(); qs.add(quad);
  const cam = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
  function clear() {
    const a = renderer.getClearAlpha();
    renderer.setClearAlpha(0);
    for (const b of buf) { renderer.setRenderTarget(b); renderer.clear(); }
    renderer.setClearAlpha(a);
  }
  // The copy is drawn once now (nothing, onto nothing), so that a change
  // of size later compiles no shader in the middle of the music.
  mCopy.uniforms.tSrc.value = buf[1].texture; quad.material = mCopy;
  renderer.setRenderTarget(buf[0]); renderer.render(qs, cam);
  clear();
  return {
    halfFloat: half, get width() { return w; }, get height() { return h; },
    resize(nw, nh) {
      if (nw === w && nh === h) return;
      const old = buf, src = old[flip];
      w = nw; h = nh;
      buf = [rt(), rt()];
      A.uTexel.value.set(1 / w, 1 / h);
      mCopy.uniforms.tSrc.value = src.texture; quad.material = mCopy;
      renderer.setRenderTarget(buf[0]); renderer.render(qs, cam);
      flip = 0;
      old.forEach(b => b.dispose());
    },
    step(dt) {
      if (!mAdv) return;
      A.tPrev.value = buf[flip].texture; A.uDt.value = dt;
      quad.material = mAdv;
      renderer.setRenderTarget(buf[1 - flip]);
      renderer.render(qs, cam);
      flip = 1 - flip;
    },
    view(target, aspect, vw, vh) {
      V.tCanvas.value = buf[flip].texture; V.uAspect.value = aspect;
      quad.material = mView;
      if (target) {
        const w2 = vw || target.width, h2 = vh || target.height;
        target.viewport.set(0, 0, w2, h2); target.scissor.set(0, 0, w2, h2); target.scissorTest = true;
      }
      renderer.setRenderTarget(target);
      renderer.render(qs, cam);
    },
    clear,
    get shown() { return shown; },
    prepare(i) {
      if (views[i]) return;
      const m = views[i] = mat(frags[i], V);
      // (A scene of its own, so nothing else is looked at while it compiles.)
      const q2 = new THREE.Mesh(tri, m), s2 = new THREE.Scene();
      q2.frustumCulled = false; s2.add(q2);
      const done = () => { ready[i] = true; };
      try { if (renderer.compileAsync) renderer.compileAsync(s2, cam).then(done, done); else { renderer.compile(s2, cam); done(); } } catch (e) { done(); }
    },
    use(i) {
      if (i === shown) return true;
      if (!views[i]) this.prepare(i);
      if (!ready[i]) return false;
      mView = views[i]; shown = i;
      return true;
    },
    dispose() { buf.forEach(b => b.dispose()); tri.dispose(); if (mAdv) mAdv.dispose(); views.forEach(m => m && m.dispose()); mCopy.dispose(); },
  };
}
