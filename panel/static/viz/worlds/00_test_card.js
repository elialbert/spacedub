// Not a world: the worst a world could draw, for checking the optics'
// rule that nothing on the glass changes steeply (post.js, `base`).
// Hard-edged boxes, hairlines and a checkerboard, bright on black.
// viz/dev.html?world=test_card shows it; no preset chooses it.
import * as THREE from '../three.js';
function create() {
  const group = new THREE.Group(), owned = [];
  const keep = x => { owned.push(x); return x; };
  let cam = null;
  function init(c) {
    cam = c.camera;
    const m = col => keep(new THREE.MeshBasicMaterial({ color: col }));
    const box = keep(new THREE.BoxGeometry(1, 1, 1));
    const add = (x, y, w, h, col) => { const b = new THREE.Mesh(box, m(col)); b.position.set(x, y, -20); b.scale.set(w, h, 1); group.add(b); };
    add(-9, 3, 6, 6, 0xffffff); add(-9, -5, 6, 6, 0xff7a20); add(0, 4, 8, 0.05, 0x40ffa0); add(0, 2, 8, 0.15, 0x40ffa0); add(0, 0, 0.06, 6, 0xffffff);
    for (let i = 0; i < 8; i++) for (let j = 0; j < 4; j++) if ((i + j) & 1) add(5 + i * 0.9, -6 + j * 0.9, 0.9, 0.9, 0x6aa8ff);
    for (let i = 0; i < 12; i++) add(5 + i * 0.45, 4, 0.12, 4, 0xffffff);
    const soft = new THREE.Mesh(keep(new THREE.PlaneGeometry(10, 5)), keep(new THREE.ShaderMaterial({ vertexShader: 'varying vec2 v; void main(){ v = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }', fragmentShader: 'varying vec2 v; void main(){ float g = 0.5 + 0.5 * sin(v.x * 40.0) * sin(v.y * 30.0); gl_FragColor = vec4(vec3(0.10, 0.12, 0.16) * (0.8 + 0.4 * g), 1.0); }' })));
    soft.position.set(-1, -5, -20); group.add(soft);
  }
  return { group, init, applySignature() {}, update() { cam.position.set(0, 0, 0); cam.lookAt(0, 0, -20); }, resize() {}, dispose() { owned.forEach(x => x.dispose()); } };
}
export default { id: 'test_card', name: 'Test card', genre: '', create };
