// The visualizer's engine: one canvas, one loop, one world at a time.
// It is imported only when the visualizer is opened, and dispose() leaves
// nothing behind: no loop, no context, no canvas.
//
//   const e = await createEngine(root, source, opts)
//   source.now()     -> { rel, playing } for what is heard now, or null
//   source.inputs()  -> { desk, cond, meters, strips }
//   e.setScore(score), e.setWorld(id, signature), e.setSignature(sig)
//   e.dispose()
import * as THREE from './three.js';
import { createDirector } from './director.js';
import { createPost, LOOKS } from './post.js';
import { worldById } from './presets.js';
import { createCanvas } from './canvas.js';

// The quality tiers: the cap on the device's pixel ratio and on the
// pixels of the last pass (the look, the grain), the pixels a WORLD is
// drawn at, the bloom's steps, and the share of a world's instances.
//   A world is drawn small, whatever the screen: the picture wanted is
// soft (Eli, 2027-01-01: no thin lines, more wash), a soft picture has
// nothing in it that a million pixels cannot hold, and a laptop's seven
// million, drawn sharp and then blurred, were two costs for one fault.
const TIERS = [
  { name: 'LOW', dpr: 2, pixels: 2.2e6, scene: 0.40e6, bloom: 3, budget: 0.35, steps: 24 },
  { name: 'MED', dpr: 2, pixels: 3.0e6, scene: 0.70e6, bloom: 3, budget: 0.7, steps: 36 },
  { name: 'HIGH', dpr: 2, pixels: 4.2e6, scene: 1.05e6, bloom: 3, budget: 1, steps: 56 },
];
// A painted world (canvas.js) is light with no edge in it, and the last
// pass has nothing to show that two million pixels cannot hold: half the
// pixels there, whatever the tier.
const PAINTED_OUT = 0.5;
// What a painted world is given of its past when it first shows: the
// canvas holds the last seconds' light, so a still, or a layer opened in
// the middle of a track, starts from the picture and not from black.
const ROLL = 4, ROLL_STEP = 1 / 30;

export async function createEngine(root, source, opts) {
  opts = opts || {};
  const director = createDirector();
  const reduced = !!(opts.reducedMotion || (window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches));
  const mobile = /Mobi|Android|iPhone|iPad/i.test(navigator.userAgent) || (navigator.maxTouchPoints > 1 && innerWidth < 1024);
  let tier = opts.tier !== undefined ? opts.tier : mobile || innerWidth < 1024 ? 1 : 2;
  let canvas = document.createElement('canvas');
  canvas.style.cssText = 'position:absolute;inset:0;width:100%;height:100%;display:block';
  root.appendChild(canvas);

  let renderer = null, post = null, dead = false, raf = 0;
  try {
    if (opts.forceFallback) throw new Error('fallback asked for');
    renderer = new THREE.WebGLRenderer({ canvas, antialias: false, alpha: false, powerPreference: 'high-performance', stencil: false });
    if (!renderer.capabilities.isWebGL2) throw new Error('no WebGL2');
    renderer.autoClear = false;
    renderer.toneMapping = THREE.NoToneMapping;
    renderer.outputColorSpace = THREE.LinearSRGBColorSpace;   // the composite converts, once
    renderer.setClearColor(0x000000, 1);
    post = createPost(renderer, Math.min(4, renderer.capabilities.maxSamples || 0));
  } catch (e) {
    console.info('spacedub visualizer: no WebGL2 here, drawing the plain one');
    if (renderer) { try { renderer.dispose(); } catch (x) {} renderer = null; }
    // A canvas that was asked for WebGL cannot be asked for 2D: a new one.
    canvas.remove();
    canvas = document.createElement('canvas');
    canvas.style.cssText = 'position:absolute;inset:0;width:100%;height:100%;display:block';
    root.appendChild(canvas);
  }
  const ctx2d = renderer ? null : canvas.getContext('2d');

  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(58, 1, 0.1, 2000);
  let world = null, worldId = '', signature = null, switching = 0, exposure = 0, exposureTo = 1, gen = 0;
  let paint = null, painted = false, toRoll = false, rollWait = 0;
  let W = 0, H = 0, SW = 0, SH = 0;

  function resize() {
    const cw = Math.max(1, root.clientWidth), ch = Math.max(1, root.clientHeight), T = TIERS[tier];
    let dpr = Math.min(window.devicePixelRatio || 1, T.dpr);
    const cap = T.pixels * (painted ? PAINTED_OUT : 1);
    if (cw * ch * dpr * dpr > cap) dpr = Math.sqrt(cap / (cw * ch));
    const w = Math.max(2, Math.round(cw * dpr)), h = Math.max(2, Math.round(ch * dpr));
    if (w === W && h === H) return;
    W = w; H = h;
    if (renderer) {
      renderer.setPixelRatio(1);
      renderer.setSize(w, h, false);
      const k = Math.min(1, Math.sqrt(T.scene / (w * h)));
      SW = Math.max(2, Math.round(w * k)); SH = Math.max(2, Math.round(h * k));
      post.resize(SW, SH, T.bloom, w, h);
      camera.aspect = w / h; camera.updateProjectionMatrix();
      if (world && world.resize) world.resize(SW, SH);
    } else { canvas.width = w; canvas.height = h; }
  }
  const ro = window.ResizeObserver ? new ResizeObserver(resize) : null;
  if (ro) ro.observe(root); else addEventListener('resize', resize);
  resize();

  // ---- the world in view, and the eclipse between two ----
  async function load(id, sig, mine) {
    // A world that is not built yet: its stand-in draws it.
    let mod = null, w0 = worldById(id);
    try { mod = (await w0.load()).default; } catch (e) { mod = (await worldById(w0.as || 'zion_orbital').load()).default; }
    if (dead || mine !== gen) return;
    if (world) { if (world.group) scene.remove(world.group); world.dispose(); world = null; }
    if (paint) { paint.dispose(); paint = null; }
    camera.position.set(0, 0, 0); camera.rotation.set(0, 0, 0); camera.fov = 58; camera.near = 0.1; camera.far = 2000;
    const w = mod.create();
    w.init({ THREE, scene, camera, renderer, tier: TIERS[tier], seed: director.fs.seed, signature: sig, reduced, aspect: W / H });
    if (!!mod.painted !== painted) { painted = !!mod.painted; post.setPainted(painted); W = 0; resize(); }
    if (painted) { paint = createCanvas(THREE, renderer, w.paint); toRoll = true; rollWait = 0; }
    else {
      scene.add(w.group);
      // Every program compiled now, on the black frame, and not at the
      // first moment each thing is seen.
      try { renderer.compile(scene, camera); } catch (e) {}
    }
    world = w; worldId = id;
    exposureTo = 1;
  }
  function tints(sig) { if (post && sig) { post.uniforms.uTintA.value.set(sig.primary); post.uniforms.uTintB.value.set(sig.accent); } }
  function setWorld(id, sig) {
    signature = sig; tints(sig);
    if (!renderer) { worldId = id; return; }
    if (id === worldId && world) { world.applySignature(sig); return; }
    if (switching && id === switching) return;
    switching = id;
    const mine = ++gen;
    exposureTo = 0;
    const go = () => load(id, sig, mine).catch(e => console.error('visualizer world', e)).then(() => { if (mine === gen) switching = 0; });
    // Down to black first, where there is a picture to take down.
    if (world) setTimeout(go, 460); else go();
  }

  // ---- the governor ----
  // By missed frames against the display's own cadence, so a healthy
  // 60 Hz screen is never held to a 120 Hz budget.
  let cadence = 16.7, cadN = 0, slowFor = 0, fastFor = 0, probeAfter = 10, lastT = 0, fpsEma = 16.7;
  function govern(ms) {
    if (ms > 250) { slowFor = 0; fastFor = 0; return; }           // hidden, or a stall that is not the picture's
    fpsEma += (ms - fpsEma) * 0.05;
    if (cadN < 40) { cadN++; cadence = Math.min(cadence, Math.max(6.9, ms)); if (cadN === 1) cadence = Math.max(6.9, ms); return; }
    const target = cadence < 9 ? 8.33 : cadence < 14 ? 11.1 : 16.7;
    if (fpsEma > target * 1.55) { slowFor += ms; fastFor = 0; } else if (fpsEma < target * 1.15) { fastFor += ms; slowFor = Math.max(0, slowFor - ms); } else { fastFor = 0; }
    if (slowFor > 3000 && tier > 0) { tier--; slowFor = 0; fastFor = 0; probeAfter = Math.min(120, probeAfter * 2); W = 0; resize(); }
    else if (fastFor > probeAfter * 1000 && tier < (opts.maxTier !== undefined ? opts.maxTier : mobile ? 1 : 2)) { tier++; slowFor = 0; fastFor = 0; W = 0; resize(); }
  }

  // ---- the loop ----
  const clockT = () => opts.time ? opts.time() : performance.now();
  let decor = 0;
  // The look over the picture: one chosen by hand, or (-1) each in its
  // turn, sixteen bars apiece in an order the riddim's seed deals, faded
  // from one to the next over a few seconds.
  let lookWant = opts.look === undefined ? -1 : opts.look, lookA = lookWant < 0 ? 0 : lookWant, lookB = lookA, lookMix = 0;
  function looks(fs, dt) {
    let want = lookWant;
    if (want < 0) {
      if (!fs.valid || fs.standby > 0.5) want = lookB;
      else { const turn = Math.floor(Math.max(0, fs.barF) / 16), n = LOOKS.length; want = (turn * 5 + (fs.seed % n) + (turn % 2 ? 0 : 0)) % n; }
    }
    if (want !== lookB && lookMix <= 0) { lookB = want; lookMix = 0.0001; }
    if (lookMix > 0) { lookMix += dt / 3.5; if (lookMix >= 1) { lookA = lookB; lookMix = 0; } }
    const U = post.uniforms;
    U.uLookA.value = lookA; U.uLookB.value = lookB; U.uLookMix.value = lookMix <= 0 ? 0 : lookMix * lookMix * (3 - 2 * lookMix);
  }
  function frame() {
    raf = requestAnimationFrame(frame);
    const now = clockT(), ms = lastT ? now - lastT : 16.7;
    lastT = now;
    if (!opts.time) govern(ms);
    const dt = Math.min(0.05, Math.max(0, ms / 1000));
    const c = source.now();
    if (toRoll && world && paint) {
      // (A moment for the track's clock to be known, where there is one.)
      rollWait += dt;
      if (c || rollWait > 0.4) {
        toRoll = false;
        const secs = opts.roll !== undefined ? opts.roll : ROLL, n = Math.round(secs / ROLL_STEP), inp = source.inputs();
        for (let i = n; i > 0; i--) {
          const f = director.frame(c ? c.rel - (c.playing ? i * ROLL_STEP : 0) : null, !!(c && c.playing), ROLL_STEP, inp);
          world.update(f, ROLL_STEP);
          paint.step(f.dt * f.speed);
        }
      }
    }
    const fs = director.frame(c ? c.rel : null, !!(c && c.playing), dt, source.inputs());
    decor += dt;
    if (!renderer) return plain(fs, decor);
    exposure += (exposureTo - exposure) * (1 - Math.exp(-dt / (exposureTo > exposure ? 0.32 : 0.14)));
    const U = post.uniforms, F = fs.future, X = fs.fx;
    if (world) {
      world.update(fs, dt);
      const sig = signature || {};
      // One owner for each thing on the glass, and a ceiling on the sum.
      U.uCA.value = reduced ? 0 : Math.min(0.0045, 0.004 * F.dropImpact + 0.0025 * Math.abs(X.springRing));
      U.uSag.value = reduced ? 0 : X.tapeBrake - 0.6 * X.brakeSnap * Math.sin(X.brakeSnap * 9);
      U.uVignette.value = Math.min(0.85, 0.34 + 0.3 * fs.live.limiterGr + 0.3 * F.preDropBreath + 0.25 * F.airlockVoid);
      U.uGrain.value = (sig.grain === undefined ? 0.3 : sig.grain) * (0.6 + 0.8 * fs.dna.crunch);
      U.uWarm.value = 0.5 * X.tapeBrake;
      U.uSlice.value = reduced ? 0 : X.glitchCatch;
      U.uBloom.value = (sig.bloom === undefined ? 1 : sig.bloom) * (1.15 + 0.6 * F.dropImpact + 0.4 * X.runaway + 0.3 * F.washDissolve) * (1 - 0.5 * F.preDropBreath);
      U.uFlow.value = fs.t; U.uDrift.value = 0.75 * (1 - 0.6 * F.airlockVoid);
    }
    U.uExposure.value = exposure * (1 - 0.1 * F.preDropBreath);
    looks(fs, dt);
    if (paint && world) {
      paint.step(fs.dt * fs.speed);
      paint.view(post.flat, SW / SH);
      post.finish(post.flat, decor, dt, fs.t);
    } else post.render(scene, camera, decor, dt, fs.t);
  }
  // Without WebGL: the room's colour, and a slow light that breathes with
  // the bar. Enough to say the page is alive.
  function plain(fs, t) {
    const g = ctx2d, w = canvas.width, h = canvas.height, sig = signature || {};
    g.fillStyle = sig.bg || '#030505'; g.fillRect(0, 0, w, h);
    const beat = fs.valid && fs.playing ? 0.5 + 0.5 * Math.cos(fs.barPhase * 2 * Math.PI) : 0.5 + 0.5 * Math.sin(t * 0.5);
    const r = Math.min(w, h) * (0.18 + 0.05 * beat + 0.1 * fs.future.dropImpact);
    const grad = g.createRadialGradient(w / 2, h / 2, 0, w / 2, h / 2, r * 2.4);
    grad.addColorStop(0, sig.primary || '#34b878'); grad.addColorStop(1, 'rgba(0,0,0,0)');
    g.globalAlpha = 0.16 + 0.12 * beat; g.fillStyle = grad; g.fillRect(0, 0, w, h); g.globalAlpha = 1;
  }

  const onVis = () => { if (document.hidden) { cancelAnimationFrame(raf); raf = 0; } else if (!raf && !dead) { lastT = 0; cadN = 0; raf = requestAnimationFrame(frame); } };
  document.addEventListener('visibilitychange', onVis);
  const onLost = e => { e.preventDefault(); cancelAnimationFrame(raf); raf = 0; };
  const onBack = () => { if (!dead && !raf) { lastT = 0; raf = requestAnimationFrame(frame); } };
  canvas.addEventListener('webglcontextlost', onLost);
  canvas.addEventListener('webglcontextrestored', onBack);
  if (!document.hidden) raf = requestAnimationFrame(frame);

  return {
    fs: director.fs, director, webgl: !!renderer, get post() { return post; },
    get world() { return worldId; }, get tier() { return TIERS[tier].name; }, get frameMs() { return fpsEma; }, get painted() { return painted; },
    get ready() { return !renderer || (!!world && !switching); },
    info() { return renderer ? { programs: renderer.info.programs ? renderer.info.programs.length : 0, geometries: renderer.info.memory.geometries, textures: renderer.info.memory.textures, calls: renderer.info.render.calls, w: W, h: H, sw: SW, sh: SH } : null; },
    setScore(s) { director.setScore(s); },
    looks: LOOKS, get look() { return lookMix > 0 ? lookB : lookA; },
    setLook(k) { lookWant = k; },
    // How hard the rule against steepness is kept: 0 not at all, 1 wholly.
    setSoft(v) { if (post) post.uniforms.uSoft.value = Math.max(0, Math.min(1, v)); },
    setWorld, setSignature(sig) { signature = sig; tints(sig); if (world) world.applySignature(sig); },
    dispose() {
      dead = true; gen++;
      cancelAnimationFrame(raf); raf = 0;
      document.removeEventListener('visibilitychange', onVis);
      canvas.removeEventListener('webglcontextlost', onLost);
      canvas.removeEventListener('webglcontextrestored', onBack);
      if (ro) ro.disconnect(); else removeEventListener('resize', resize);
      if (world) { if (world.group) scene.remove(world.group); world.dispose(); world = null; }
      if (paint) { paint.dispose(); paint = null; }
      if (post) post.dispose();
      if (renderer) {
        renderer.dispose();
        const lose = renderer.getContext().getExtension('WEBGL_lose_context');
        if (lose) lose.loseContext();
      }
      canvas.remove();
    },
  };
}
