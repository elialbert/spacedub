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
//                 canvas as it is after the step
//   spec.view     { fragment, uniforms }: reads tCanvas, writes the picture
//                 (uAspect is the picture's width over its height)
//   c.step(dt)    one step of the canvas
//   c.view(target, aspect)
export function createCanvas(THREE, renderer, spec) {
  const gl = renderer.getContext();
  const half = !!(renderer.capabilities.isWebGL2 && gl.getExtension('EXT_color_buffer_float') || gl.getExtension('EXT_color_buffer_half_float'));
  const [w, h] = spec.size;
  const rt = () => {
    const t = new THREE.WebGLRenderTarget(w, h, { type: half ? THREE.HalfFloatType : THREE.UnsignedByteType, format: THREE.RGBAFormat, depthBuffer: false, stencilBuffer: false, minFilter: THREE.LinearFilter, magFilter: THREE.LinearFilter, generateMipmaps: false });
    if (spec.wrapX) t.texture.wrapS = THREE.RepeatWrapping;
    return t;
  };
  const buf = [rt(), rt()];
  let flip = 0;
  const VERT = 'varying vec2 vUv; void main(){ vUv = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }';
  const tri = new THREE.BufferGeometry();
  tri.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), 3));
  tri.setAttribute('uv', new THREE.BufferAttribute(new Float32Array([0, 0, 2, 0, 0, 2]), 2));
  const mat = (frag, uniforms) => new THREE.ShaderMaterial({ vertexShader: VERT, fragmentShader: frag, uniforms, depthTest: false, depthWrite: false });
  const A = Object.assign(spec.advect.uniforms, { tPrev: { value: null }, uTexel: { value: new THREE.Vector2(1 / w, 1 / h) }, uDt: { value: 0 }, uFloor: { value: half ? 0 : 0.6 / 255 } });
  const V = Object.assign(spec.view.uniforms, { tCanvas: { value: null }, uAspect: { value: 1 } });
  const mAdv = mat(spec.advect.fragment, A), mView = mat(spec.view.fragment, V);
  const quad = new THREE.Mesh(tri, mAdv);
  quad.frustumCulled = false;
  const qs = new THREE.Scene(); qs.add(quad);
  const cam = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
  function clear() {
    for (const b of buf) { renderer.setRenderTarget(b); renderer.clear(); }
  }
  clear();
  return {
    halfFloat: half, width: w, height: h,
    step(dt) {
      A.tPrev.value = buf[flip].texture; A.uDt.value = dt;
      quad.material = mAdv;
      renderer.setRenderTarget(buf[1 - flip]);
      renderer.render(qs, cam);
      flip = 1 - flip;
    },
    view(target, aspect) {
      V.tCanvas.value = buf[flip].texture; V.uAspect.value = aspect;
      quad.material = mView;
      renderer.setRenderTarget(target);
      renderer.render(qs, cam);
    },
    clear,
    dispose() { buf.forEach(b => b.dispose()); tri.dispose(); mAdv.dispose(); mView.dispose(); },
  };
}
