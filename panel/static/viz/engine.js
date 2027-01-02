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
import { LAB, labDefaults, labClean } from './lab.js';

// The quality tiers: the cap on the device's pixel ratio and on the
// pixels of the last pass (the look, the grain), the pixels a WORLD of
// solid things is drawn at, the bloom's steps, the share of a world's
// instances, and (`direct`) the pixels of a world that draws its own
// detail.
//   How hard an edge is, how much detail there is, and how sharp it stays
// as it moves are three decisions (CRITIQUE.md). The worlds of solid
// things are drawn small and softened after, which ties them together; a
// `direct` world is drawn once at the pixels it is shown at, with its
// softness in its own shapes, so a soft form can have fine things in it.
const TIERS = [
  { name: 'LOW', dpr: 2, pixels: 2.2e6, scene: 0.40e6, direct: 1.1e6, bloom: 2, budget: 0.35, steps: 24 },
  { name: 'MED', dpr: 2, pixels: 3.0e6, scene: 0.70e6, direct: 1.8e6, bloom: 3, budget: 0.7, steps: 36 },
  { name: 'HIGH', dpr: 2, pixels: 4.2e6, scene: 1.05e6, direct: 2.8e6, bloom: 3, budget: 1, steps: 56 },
];
// The first painted world (08b) has no edge in it, and the last pass has
// nothing to show that two million pixels cannot hold: half the pixels
// there, whatever the tier.
const PAINTED_OUT = 0.5;
// The frame rate comes first (Eli, 2027-01-01: "we absolutely can't
// sacrifice 60fps"). A `direct` world is drawn into a PART of its buffer,
// and how large a part is changed from frame to frame with nothing made,
// thrown away or compiled: down at once when frames come late or the GPU
// says a frame is using most of its time, up again slowly. This far down
// (a quarter of the pixels) before a tier is given up.
const SCALE_MIN = 0.5;
// What that world is given of its past when it first shows, a step or
// two a frame over its first second, from the music as it is now: never
// one burst of four seconds' steps inside the first frame, and never
// today's meters played through a past that did not happen.
const ROLL = 4, ROLL_STEP = 1 / 30;

export async function createEngine(root, source, opts) {
  opts = opts || {};
  const director = createDirector();
  const reduced = !!(opts.reducedMotion || (window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches));
  const mobile = /Mobi|Android|iPhone|iPad/i.test(navigator.userAgent) || (navigator.maxTouchPoints > 1 && innerWidth < 1024);
  let tier = opts.tier !== undefined ? opts.tier : mobile || innerWidth < 1024 ? 1 : 2;
  const maxTier = opts.maxTier !== undefined ? opts.maxTier : opts.lock ? tier : mobile ? 1 : 2;
  // What Eli's hand sets, for a world that reads them: how much moves,
  // how much fine detail, how soft the forms, and whether the composition
  // is held where it is.
  // (spark: what the Optical Desk floats over itself: mix, motes, bokeh, petals, off.)
  // (lab: the Optical Desk's tuning drawer, viz/lab.js: one flat object, kept for the engine's whole life,
  // so a dial moved is read on the next frame with nothing made.)
  const knobs = { motion: 1, detail: 1, soft: 0.5, pin: false, spark: 'off', lab: labDefaults() };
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
    renderer.info.autoReset = false;          // counted once a frame, over every pass
    post = createPost(renderer, Math.min(opts.samples === undefined ? 4 : opts.samples, renderer.capabilities.maxSamples || 0));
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
  let paint = null, painted = false, direct = false, mod0 = null, warm = 0, acc = 0, steps = 0;
  let W = 0, H = 0, SW = 0, SH = 0, sizedTier = -1, entryAt = 0, entryMs = 0;
  // The part of its buffer a direct world is drawn into (a share of each
  // side), and that part in pixels.
  let rs = opts.scale || 1, VW = 0, VH = 0;
  function applyScale() {
    const k = direct ? rs : 1, part = n => k >= 0.995 ? n : Math.min(n, Math.max(8, Math.round(n * k / 8) * 8));
    VW = part(SW); VH = part(SH);
    if (post) post.setPart(VW, VH);
  }

  function resize() {
    const cw = Math.max(1, root.clientWidth), ch = Math.max(1, root.clientHeight), T = TIERS[tier];
    // (A world that draws its own detail is held back by its pixels alone:
    // a phone's own resolution, where the tier's count allows it.)
    let dpr = Math.min(window.devicePixelRatio || 1, direct ? 3 : T.dpr);
    const cap = direct ? T.direct : T.pixels * (painted ? PAINTED_OUT : 1);
    if (cw * ch * dpr * dpr > cap) dpr = Math.sqrt(cap / (cw * ch));
    const w = Math.max(2, Math.round(cw * dpr)), h = Math.max(2, Math.round(ch * dpr));
    if (w === W && h === H && tier === sizedTier) return;
    W = w; H = h; sizedTier = tier;
    if (renderer) {
      renderer.setPixelRatio(1);
      renderer.setSize(w, h, false);
      const k = direct ? 1 : Math.min(1, Math.sqrt(T.scene / (w * h)));
      SW = Math.max(2, Math.round(w * k)); SH = Math.max(2, Math.round(h * k));
      post.resize(SW, SH, T.bloom, w, h);
      camera.aspect = w / h; camera.updateProjectionMatrix();
      if (world && world.resize) world.resize(SW, SH);
      applyScale();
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
    w.init({ THREE, scene, camera, renderer, tier: TIERS[tier], seed: director.fs.seed, signature: sig, reduced, aspect: W / H, knobs, getScore: () => director.score() });
    mod0 = mod;
    if (!!mod.painted !== painted || !!mod.direct !== direct) {
      painted = !!mod.painted; direct = !!mod.direct;
      post.setDirect(direct); post.setPainted(painted); W = 0; resize();
    }
    grace = 45; missHeat = 0; applyScale();
    if (painted) { paint = createCanvas(THREE, renderer, w.paint); if (w.attach) w.attach(paint); acc = 0; warm = w.paint.rate ? 0 : Math.round((opts.roll !== undefined ? opts.roll : ROLL) / ROLL_STEP); }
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
    switching = id; entryAt = performance.now();
    const mine = ++gen;
    exposureTo = 0;
    const go = () => load(id, sig, mine).catch(e => console.error('visualizer world', e)).then(() => { if (mine === gen) switching = 0; });
    // Down to black first, where there is a picture to take down.
    if (world) setTimeout(go, 460); else go();
  }

  // ---- a change of quality, live ----
  // A world that can change as it stands does (`quality`: its own buffers
  // and counts, what is on its canvas kept); one that was built for its
  // tier is built again, in place. Never on a return: a change waits for
  // a quiet moment (`want`, below).
  function setTier(n) {
    n = Math.max(0, Math.min(TIERS.length - 1, n | 0));
    if (n === tier) return;
    tier = n; resize();
    if (!world || !renderer) return;
    if (world.quality) world.quality(TIERS[tier], paint);
    else { const mine = ++gen; load(worldId, signature, mine).catch(e => console.error('visualizer world', e)); }
  }

  // ---- the governor ----
  // By the share of frames that miss the display's own cadence. The
  // cadence is the interval the quickest tenth of recent frames keep, on
  // the display's grid (a 60 Hz screen is never held to a 120 Hz budget,
  // and a screen that can do 120 but keeps a steady 60 is at 60). A miss
  // is a frame half as long again. Down after four seconds with a tenth
  // of frames missed; up only after a long clean spell, twice as long
  // after each step down.
  //   (Eli's Mac, 2027-01-01: screens at 60, the world's pass 1.2 ms, and
  // "20% late", "north of 50%" on a busy preset. Two things were wrong
  // with the count and neither with the picture. A frame's time was read
  // when its callback began, so a busy page made a long frame and then a
  // short one with nothing late on the glass: it is the browser's own
  // time for the frame now, which is the screen's. And the cadence was
  // the quickest tenth of frames, so those short ones made a 60 Hz screen
  // a 90 Hz one and every second true frame a miss: it is the quickest
  // RUN of frames now, which no screen can give faster than it turns.)
  const RING = 240, RUN = 8, ring = new Float32Array(RING), sorted = new Float32Array(RING);
  let ringN = 0, ringI = 0, cadence = 16.7, sinceCad = 0, winMs = 0, winN = 0, winMiss = 0, bad = 0, goodFor = 0, probeAfter = 20, lastT = 0, fpsEma = 16.7;
  let wallT = 0, drawn = 0, streak = 0, worstStreak = 0, missed = 0, frames = 0, stalls = 0, wantTier = -1, cpuEma = 0;
  function pct(q) { return ringN ? sorted[Math.min(ringN - 1, Math.floor(q * ringN))] : 0; }
  function sortRing() { for (let i = 0; i < ringN; i++) sorted[i] = ring[i]; sorted.subarray(0, ringN).sort(); }
  function govern(ms) {
    if (ms > 250) { stalls++; streak = 0; winMs = 0; winN = 0; winMiss = 0; return; }   // hidden, or a stall that is not the picture's
    fpsEma += (ms - fpsEma) * 0.05;
    ring[ringI] = ms; ringI = (ringI + 1) % RING; if (ringN < RING) ringN++;
    if (++sinceCad >= 30 && ringN >= 30) {
      sinceCad = 0;
      let q = 1e9, sum = 0;
      for (let i = 0; i < ringN; i++) {
        sum += ring[(ringI - ringN + i + RING) % RING];
        if (i >= RUN) sum -= ring[(ringI - ringN + i - RUN + RING) % RING];
        if (i >= RUN - 1 && sum < q) q = sum;
      }
      q /= RUN;
      cadence = q < 7.6 ? 6.94 : q < 9.7 ? 8.33 : q < 13 ? 11.1 : 16.7;
    }
    frames++;
    const miss = ms > cadence * 1.5;
    if (miss) { missed++; streak++; if (streak > worstStreak) worstStreak = streak; } else streak = 0;
    if (opts.lock || ringN < 30) return;
    winMs += ms; winN++; if (miss) winMiss++;
    if (winMs < 2000) return;
    const ratio = winMiss / winN;
    winMs = 0; winN = 0; winMiss = 0;
    if (ratio > 0.1) { bad++; goodFor = 0; } else { bad = 0; goodFor = ratio < 0.01 ? goodFor + 2 : 0; }
    // (A direct world gives up pixels first, and a tier only at the end of those.)
    if (bad >= 2 && tier > 0 && !(direct && rs > SCALE_MIN + 0.05)) { wantTier = tier - 1; bad = 0; probeAfter = Math.min(320, probeAfter * 2); }
    else if (goodFor >= probeAfter && tier < maxTier) { wantTier = tier + 1; goodFor = 0; }
  }

  // ---- the part drawn: the quick half of the governor ----
  // Two signs, and the GPU's own clock is the better one, where the
  // browser has it: a frame that used three quarters of its time is
  // answered before one is late. Without it, two late frames close
  // together are answered by drawing fewer pixels at once, and the way
  // back up is a step a second after a clean wait that doubles each time
  // a climb ended in a late frame. A late frame while the GPU says it has
  // time to spare is not the picture's doing, and changes nothing.
  let halfRate = false, tick = 0;
  let grace = 45, missHeat = 0, cleanSecs = 0, probeWait = 3, rsHold = 0, gpuFrame = 0, gpuN = 0, rsLow = 1;
  function governScale(ms, quiet) {
    if (!direct || opts.lock || opts.scale || ms > 250) return;
    if (grace > 0) { grace--; return; }
    const miss = ms > cadence * 1.5, timed = gpuN > 12;
    missHeat = missHeat * 0.96 + (miss ? 1 : 0);
    cleanSecs = miss ? 0 : cleanSecs + ms / 1000;
    if (rsHold > 0) { rsHold--; return; }
    let to = rs;
    // (The world's pass may have half a frame: the rest is the optics', the
    // browser's, and room for a frame that is heavier than the last.)
    const budget = cadence * 0.42;
    if (timed && gpuFrame > cadence * 0.55) to = rs * Math.sqrt(Math.max(0.55, budget / gpuFrame));
    else if (missHeat >= 1.9 && !(timed && gpuFrame < cadence * 0.3)) { to = rs * (streak >= 2 ? 0.8 : 0.88); probeWait = Math.min(60, probeWait * 2); }
    else if (rs < 1 && quiet && cleanSecs > (timed ? 1 : probeWait)) {
      if (timed) { if (gpuFrame < cadence * 0.32) to = rs * Math.min(1.08, Math.sqrt(budget / Math.max(gpuFrame, 0.1))); }
      else { to = rs * 1.04; cleanSecs = probeWait - 1; }
    }
    // A screen that asks for more than sixty a second, and a picture that
    // cannot keep that even at its smallest: every second frame is drawn
    // from here on, which is a steady sixty (or more), and the pixels
    // come back. A steady rate is the thing asked for; half of one that
    // cannot be kept is better than all of it kept badly.
    if (to < SCALE_MIN && cadence < 12 && !halfRate) { halfRate = true; to = Math.min(1, rs * 1.3); grace = 45; ringN = 0; ringI = 0; }
    to = Math.max(SCALE_MIN, Math.min(1, to));
    if (Math.abs(to - rs) < 0.015) return;
    // (What the clock will say of the new size, until it has said it.)
    gpuFrame *= (to * to) / (rs * rs);
    rsHold = to < rs ? 10 : 20; missHeat = 0;
    rs = to; if (rs < rsLow) rsLow = rs;
    if (rs >= 1) probeWait = 3;
    applyScale();
  }

  // ---- the stopwatch ----
  // What each group of passes costs the GPU, where the browser will say
  // (EXT_disjoint_timer_query_webgl2): one group a frame, in turn, its
  // answer read some frames later and thrown away if the GPU says its
  // clock was disturbed. Never a readback, and nothing while nobody asked.
  const gl = renderer ? renderer.getContext() : null;
  const tq = gl && gl.getExtension('EXT_disjoint_timer_query_webgl2');
  const gpu = {}, groups = [], pending = [];
  let statsOn = !!opts.stats, active = null, turn = 0;
  // (While nobody asked for the groups, one query holds the world's own
  // pass, the one whose cost goes by the pixels drawn: that is what the
  // governor steers by. A query round the whole frame was tried and read
  // fifteen milliseconds whatever was drawn: the wait was in it.)
  function endMark() { if (active) { gl.endQuery(tq.TIME_ELAPSED_EXT); pending.push(active); active = null; } }
  function markFrame() {
    if (!tq || statsOn || pending.length > 4) return;
    const q = gl.createQuery();
    gl.beginQuery(tq.TIME_ELAPSED_EXT, q);
    active = { q, name: '_view' };
  }
  function mark(name) {
    if (!tq || !statsOn) return;
    endMark();
    if (!name) return;
    if (groups.indexOf(name) < 0) groups.push(name);
    if (name !== groups[turn % groups.length] || pending.length > 6) return;
    const q = gl.createQuery();
    gl.beginQuery(tq.TIME_ELAPSED_EXT, q);
    active = { q, name };
  }
  function readMarks() {
    if (!tq) return;
    turn++;
    while (pending.length && gl.getQueryParameter(pending[0].q, gl.QUERY_RESULT_AVAILABLE)) {
      const p = pending.shift();
      if (!gl.getParameter(tq.GPU_DISJOINT_EXT)) {
        const ms = gl.getQueryParameter(p.q, gl.QUERY_RESULT) / 1e6;
        if (p.name === '_view') { if (ms > 0) { gpuFrame = gpuN ? gpuFrame + (ms - gpuFrame) * 0.12 : ms; gpuN++; } }
        else {
          gpu[p.name] = gpu[p.name] === undefined ? ms : gpu[p.name] + (ms - gpu[p.name]) * 0.2;
          if (p.name === 'view' && ms > 0) { gpuFrame = gpu.view; gpuN++; }
        }
      }
      gl.deleteQuery(p.q);
    }
  }
  if (post) post.setMark(mark);
  // What the harness may switch off, one thing at a time.
  const debug = { field: true, slice: true };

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
      // A world that is still being proved is shown plain until a look is
      // chosen by hand.
      if (mod0 && mod0.looks === 'clear') want = 0;
      else if (!mod0 || !fs.valid || fs.standby > 0.5) want = lookB;
      else {
        const turn = Math.floor(Math.max(0, fs.barF) / 16), n = LOOKS.length, F = fs.future;
        want = (turn * 5 + (fs.seed % n)) % n;
        // The look turns over on a quiet phrase, away from a return: two
        // looks are drawn at once while it does, and a return is where
        // the picture can least spare the frames.
        if (want !== lookB && (F.peak > 0.3 || F.buildTension > 0.02 || F.inBreakdown > 0.1 || F.returnIn < 12 || F.dropSecs < 12)) want = lookB;
      }
    }
    if (want !== lookB && lookMix <= 0) { lookB = want; lookMix = 0.0001; }
    if (lookMix > 0) { lookMix += dt / 3.5; if (lookMix >= 1) { lookA = lookB; lookMix = 0; } }
    const U = post.uniforms;
    U.uLookA.value = lookA; U.uLookB.value = lookB; U.uLookMix.value = lookMix <= 0 ? 0 : lookMix * lookMix * (3 - 2 * lookMix);
  }
  function frame(ts) {
    raf = requestAnimationFrame(frame);
    if (halfRate && (tick++ & 1)) return;
    const now = clockT(), ms = lastT ? now - lastT : 16.7, cpu0 = performance.now();
    lastT = now;
    // (The governor goes by the screen's clock, whatever clock the picture
    // is given: the time the browser says this frame is for, and not the
    // moment the page got round to it.)
    const wall = typeof ts === 'number' && ts > 0 ? ts : cpu0, wallWas = wallT || wall - 16.7;
    govern(wallT ? wall - wallT : 16.7); wallT = wall;
    // dt is for decoration and is kept short; `real` is the time that
    // passed, for what must keep up with the clock (a canvas's steps).
    const dt = Math.min(0.05, Math.max(0, ms / 1000)), real = Math.min(0.25, Math.max(0, ms / 1000));
    drawn++;
    const c = source.now();
    const fs = director.frame(c ? c.rel : null, !!(c && c.playing), dt, source.inputs());
    decor += dt;
    if (!renderer) return plain(fs, decor);
    renderer.info.reset();
    governScale(wall - wallWas, !(fs.future.returnIn < 2 || fs.future.dropSecs < 1));
    // A change of quality the governor asked for, at a quiet moment.
    if (wantTier >= 0 && !switching && !(fs.future.returnIn < 4 || fs.future.dropSecs < 2)) { const n = wantTier; wantTier = -1; setTier(n); }
    exposure += (exposureTo - exposure) * (1 - Math.exp(-dt / (exposureTo > exposure ? 0.32 : 0.14)));
    const U = post.uniforms, F = fs.future, X = fs.fx;
    if (world) {
      world.update(fs, dt, knobs, real);
      const sig = signature || {}, steady = !!(mod0 && mod0.steady);
      // One owner for each thing on the glass, and a ceiling on the sum.
      // (A `steady` world shows its own attacks: the glass does not pump
      // for it.)
      U.uCA.value = reduced || steady ? 0 : Math.min(0.0045, 0.004 * F.dropImpact + 0.0025 * Math.abs(X.springRing));
      U.uSag.value = reduced ? 0 : X.tapeBrake - 0.6 * X.brakeSnap * Math.sin(X.brakeSnap * 9);
      U.uVignette.value = steady ? 0.34 + 0.25 * F.airlockVoid : Math.min(0.85, 0.34 + 0.3 * fs.live.limiterGr + 0.3 * F.preDropBreath + 0.25 * F.airlockVoid);
      U.uGrain.value = (sig.grain === undefined ? 0.3 : sig.grain) * (0.6 + 0.8 * fs.dna.crunch) * (steady ? 0.5 : 1);
      U.uWarm.value = 0.5 * X.tapeBrake;
      U.uSlice.value = reduced || !debug.slice ? 0 : X.glitchCatch;
      U.uBloom.value = (sig.bloom === undefined ? 1 : sig.bloom) * (steady ? 0.9 : (1.15 + 0.6 * F.dropImpact + 0.4 * X.runaway + 0.3 * F.washDissolve) * (1 - 0.5 * F.preDropBreath));
      // (A world with optics of its own says how much glow and from how bright: the Desk's, from its Lab.)
      const op = world.optics ? world.optics() : null;
      if (op) U.uBloom.value = op.bloomAmt;
      post.setBloomKnee(op ? op.bloomKnee : 0.2);
      U.uFlow.value = fs.t; U.uDrift.value = (steady ? 0.3 : 0.75) * (1 - 0.6 * F.airlockVoid);
    }
    U.uExposure.value = exposure * (mod0 && mod0.steady ? 1 : 1 - 0.1 * F.preDropBreath);
    looks(fs, dt);
    if (paint && world) {
      mark('field');
      if (!debug.field || !world.paint.advect) steps = 0;
      else if (world.paint.rate) {
        // A canvas with a rate of its own: whole steps of it, as many as
        // the time that passed holds (three at most: further behind than
        // that it lets go), and the part of a step left over is told to
        // the world, whose view carries the picture forward by it.
        const h = 1 / world.paint.rate;
        acc += real; steps = 0;
        while (acc >= h && steps < 3) { world.beforeStep(steps, h); paint.step(h); acc -= h; steps++; }
        if (acc > h) acc = acc % h;
        world.afterSteps(steps, acc / h);
      } else {
        steps = 1;
        if (fs.jump && !warm) warm = Math.round((opts.roll !== undefined ? opts.roll : ROLL) / ROLL_STEP / 2);
        for (let i = Math.min(2, warm); i > 0; i--) { paint.step(ROLL_STEP * Math.max(0.15, fs.speed)); warm--; steps++; }
        paint.step(fs.dt * fs.speed);
      }
      mark('view'); markFrame();
      paint.view(post.flat, SW / SH, VW, VH);
      // What a world floats over its own picture (the Desk's sparkles): one
      // draw into the same pixels, before the optics.
      if (world.overlay) world.overlay(post.flat, SW / SH, VW, VH);
      if (!statsOn) endMark();
      post.finish(post.flat, decor, dt, fs.t);
    } else post.render(scene, camera, decor, dt, fs.t);
    if (tq) { endMark(); readMarks(); }
    if (entryAt && world && !switching) { entryMs = performance.now() - entryAt; entryAt = 0; }
    cpuEma += (performance.now() - cpu0 - cpuEma) * 0.05;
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

  const onVis = () => { if (document.hidden) { cancelAnimationFrame(raf); raf = 0; } else if (!raf && !dead) { lastT = 0; wallT = 0; raf = requestAnimationFrame(frame); } };
  document.addEventListener('visibilitychange', onVis);
  const onLost = e => { e.preventDefault(); cancelAnimationFrame(raf); raf = 0; };
  // A context that came back has nothing in its buffers: the canvas is
  // cleared and the world told, so it begins again from a picture and
  // not from whatever the memory held.
  const onBack = () => {
    if (dead) return;
    if (paint) { paint.clear(); acc = 0; if (world && world.lost) world.lost(); else warm = Math.round(ROLL / ROLL_STEP); }
    if (!raf) { lastT = 0; raf = requestAnimationFrame(frame); }
  };
  canvas.addEventListener('webglcontextlost', onLost);
  canvas.addEventListener('webglcontextrestored', onBack);
  if (!document.hidden) raf = requestAnimationFrame(frame);

  return {
    fs: director.fs, director, webgl: !!renderer, get post() { return post; },
    get world() { return worldId; }, get tier() { return TIERS[tier].name; }, get frameMs() { return fpsEma; }, get painted() { return painted; },
    get ready() { return !renderer || (!!world && !switching); },
    // Everything a report of a run wants, in one object.
    stats() {
      sortRing();
      const T = TIERS[tier];
      return {
        tier: T.name, world: worldId, flowScene: world && world.sceneId || '', plateBakes: world && world.bakes || 0, mood: world && world.moodName || '', form: world && world.paint ? world.paint.view.uniforms.uForm && world.paint.view.uniforms.uForm.value : null, painted, direct, out: [W, H], scene: [SW, SH], drawn_at: [VW, VH], scale: direct ? rs : 1, scaleLow: rsLow, halfRate, gpuFrame: gpuN ? gpuFrame : null, field: paint ? [paint.width, paint.height] : null, fieldSteps: steps,
        samples: painted ? 0 : post ? post.samples : 0, holeSteps: painted ? 0 : T.steps, budget: T.budget, bloomLevels: T.bloom,
        looks: [LOOKS[lookA], LOOKS[lookB]], lookMix: lookMix, calls: renderer ? renderer.info.render.calls : 0,
        drawn, cadence, p50: pct(0.5), p95: pct(0.95), p99: pct(0.99), frames, missed, missedShare: frames ? missed / frames : 0, worstStreak, stalls,
        cpuMs: cpuEma, entryMs, gpuMs: tq ? Object.assign({}, gpu) : null, timer: !!tq,
      };
    },
    // The same, in a few lines for reading out.
    statsText() {
      const s = this.stats(), g = s.gpuMs, f1 = x => x.toFixed(1);
      return `${s.world}  ${s.tier}  out ${s.out.join('x')}  world ${s.direct ? s.drawn_at.join('x') + ' (' + Math.round(100 * s.scale) + '% a side, lowest ' + Math.round(100 * s.scaleLow) + '%' + (s.halfRate ? ', every second frame' : '') + ')' : s.scene.join('x')}` + (s.field ? `  canvas ${s.field.join('x')} (${s.fieldSteps} steps)` : `  msaa ${s.samples}  hole steps ${s.holeSteps}  share ${s.budget}`)
        + `\nlook ${s.looks[0]}${s.lookMix > 0 ? ' > ' + s.looks[1] : ''}  ${s.calls} draws  bloom ${s.bloomLevels}`
        + `\nframe p50 ${f1(s.p50)}  p95 ${f1(s.p95)}  p99 ${f1(s.p99)} ms  against ${f1(s.cadence)}`
        + `\nlate ${(100 * s.missedShare).toFixed(1)}% of ${s.frames}  worst run ${s.worstStreak}  stalls ${s.stalls}`
        + `\ncpu ${s.cpuMs.toFixed(2)} ms  entry ${Math.round(s.entryMs)} ms`
        + '\ngpu ' + (g ? Object.keys(g).map(k => k + ' ' + g[k].toFixed(2)).join('  ') || '(waiting)' : 'no timer in this browser');
    },
    resetStats() { rsLow = rs; ringN = 0; ringI = 0; frames = 0; missed = 0; streak = 0; worstStreak = 0; stalls = 0; for (const k in gpu) delete gpu[k]; },
    setStats(on) { statsOn = !!on; },
    setTier, get tierIndex() { return tier; }, debug, bypass: post ? post.bypass : {},
    setGray(on) { if (post) post.uniforms.uGray.value = on ? 1 : 0; },
    knobs,
    setMotion(v) { knobs.motion = Math.max(0, Math.min(1.5, v)); },
    setDetail(v) { knobs.detail = Math.max(0, Math.min(1.5, v)); },
    setPin(on) { knobs.pin = !!on; },
    setSpark(v) { knobs.spark = String(v || 'off'); },
    // The Lab (viz/lab.js): one dial, all of them from an object, all back to rest; and what they are.
    labDefs: LAB,
    setLab(k, v) { const c = labClean(k, v); if (c === undefined) return false; knobs.lab[k] = c; return true; },
    setLabAll(o) { labDefaults(knobs.lab); if (o) for (const k in o) this.setLab(k, o[k]); },
    resetLab() { labDefaults(knobs.lab); },
    getLab() { return knobs.lab; },
    // What a world says of itself for the Lab's readout (one object of its own, filled in place), or null.
    telemetry() { return world && world.telemetry ? world.telemetry() : null; },
    // Another plate for the same track, now.
    rebake() { if (world && world.rebake) world.rebake(); },
    sparks() { return world && world.sparks || 0; },
    worldState() { return world && world.state || null; },
    // Another mood and another scene, now (a world that reads it glides there).
    shift() { knobs.shift = (knobs.shift || 0) + 1; },
    // Any picture as the plate of a world that has one (the Optical Desk).
    setPlate(tex) { if (world && world.setPlateTexture) world.setPlateTexture(tex); },
    get scene() { return world && world.sceneName ? world.sceneName : ''; }, get mood() { return world && world.moodName ? world.moodName : ''; },
    info() { return renderer ? { programs: renderer.info.programs ? renderer.info.programs.length : 0, geometries: renderer.info.memory.geometries, textures: renderer.info.memory.textures, calls: renderer.info.render.calls, w: W, h: H, sw: SW, sh: SH } : null; },
    setScore(s) { director.setScore(s); },
    looks: LOOKS, get look() { return lookMix > 0 ? lookB : lookA; },
    setLook(k) { lookWant = k; },
    // How hard the rule against steepness is kept: 0 not at all, 1 wholly.
    // (A `direct` world has the dial for its own forms: how wide a fold,
    // how far its glow goes.)
    setSoft(v) { knobs.soft = Math.max(0, Math.min(1, v)); if (post) post.uniforms.uSoft.value = knobs.soft; },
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
