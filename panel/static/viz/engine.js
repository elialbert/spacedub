// The visualizer's engine: one canvas, one loop, and the one world (the
// Optical Desk: a picture painted on a canvas that is kept from frame to
// frame, viz/canvas.js, and shown through the optics, viz/post.js).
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

// The quality tiers: the pixels the world is drawn at (it is drawn once,
// at the pixels it is shown at, with its softness in its own shapes), and
// the glow's steps. The world reads the tier's name for its own sizes.
const TIERS = [
  { name: 'LOW', direct: 1.1e6, bloom: 2 },
  { name: 'MED', direct: 1.8e6, bloom: 3 },
  { name: 'HIGH', direct: 2.8e6, bloom: 3 },
];
// The frame rate comes first (Eli, 2027-01-01: "we absolutely can't
// sacrifice 60fps"). The world is drawn into a PART of its buffer,
// and how large a part is changed from frame to frame with nothing made,
// thrown away or compiled: down at once when frames come late or the GPU
// says a frame is using most of its time, up again slowly. This far down
// (a quarter of the pixels) before a tier is given up.
const SCALE_MIN = 0.5;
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
    post = createPost(renderer);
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

  let world = null, worldId = '', signature = null, switching = 0, exposure = 0, exposureTo = 1, gen = 0;
  let paint = null, acc = 0, steps = 0, plateTex = null;
  let W = 0, H = 0, SW = 0, SH = 0, sizedTier = -1, entryAt = 0, entryMs = 0;
  // The part of its buffer the world is drawn into (a share of each
  // side), and that part in pixels.
  let rs = opts.scale || 1, VW = 0, VH = 0;
  function applyScale() {
    const k = rs, part = n => k >= 0.995 ? n : Math.min(n, Math.max(8, Math.round(n * k / 8) * 8));
    VW = part(SW); VH = part(SH);
    if (post) post.setPart(VW, VH);
  }

  function resize() {
    const cw = Math.max(1, root.clientWidth), ch = Math.max(1, root.clientHeight), T = TIERS[tier];
    // (Held back by its pixels alone: a phone's own resolution, where the
    // tier's count allows it.)
    let dpr = Math.min(window.devicePixelRatio || 1, 3);
    const cap = T.direct;
    if (cw * ch * dpr * dpr > cap) dpr = Math.sqrt(cap / (cw * ch));
    const w = Math.max(2, Math.round(cw * dpr)), h = Math.max(2, Math.round(ch * dpr));
    if (w === W && h === H && tier === sizedTier) return;
    W = w; H = h; sizedTier = tier;
    if (renderer) {
      renderer.setPixelRatio(1);
      renderer.setSize(w, h, false);
      SW = w; SH = h;
      post.resize(SW, SH, T.bloom, w, h);
      if (world && world.resize) world.resize(SW, SH);
      applyScale();
    } else { canvas.width = w; canvas.height = h; }
  }
  const ro = window.ResizeObserver ? new ResizeObserver(resize) : null;
  if (ro) ro.observe(root); else addEventListener('resize', resize);
  resize();

  // ---- the world in view, and the eclipse between two ----
  async function load(id, sig, mine) {
    const mod = (await worldById(id).load()).default;
    if (dead || mine !== gen) return;
    if (world) { world.dispose(); world = null; }
    if (paint) { paint.dispose(); paint = null; }
    const w = mod.create();
    w.init({ THREE, renderer, tier: TIERS[tier], seed: director.fs.seed, signature: sig, reduced, aspect: W / H, knobs, getScore: () => director.score() });
    grace = 45; missHeat = 0; applyScale();
    paint = createCanvas(THREE, renderer, w.paint); if (w.attach) w.attach(paint); acc = 0;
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
  let ringN = 0, ringI = 0, cadence = 16.7, sinceCad = 0, winMs = 0, winN = 0, winMiss = 0, bad = 0, goodFor = 0, probeAfter = 20, lastT = -1, fpsEma = 16.7;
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
    // (Pixels are given up first, and a tier only at the end of those.)
    if (bad >= 2 && tier > 0 && !(rs > SCALE_MIN + 0.05)) { wantTier = tier - 1; bad = 0; probeAfter = Math.min(320, probeAfter * 2); }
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
    if (opts.lock || opts.scale || ms > 250) return;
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
  // The look over the picture: none (Clear) until one is chosen by hand,
  // and a change of look is faded over a few seconds.
  let lookWant = opts.look === undefined ? -1 : opts.look, lookA = lookWant < 0 ? 0 : lookWant, lookB = lookA, lookMix = 0;
  function looks(fs, dt) {
    const want = lookWant < 0 ? 0 : lookWant;
    if (want !== lookB && lookMix <= 0) { lookB = want; lookMix = 0.0001; }
    if (lookMix > 0) { lookMix += dt / 3.5; if (lookMix >= 1) { lookA = lookB; lookMix = 0; } }
    const U = post.uniforms;
    U.uLookA.value = lookA; U.uLookB.value = lookB; U.uLookMix.value = lookMix <= 0 ? 0 : lookMix * lookMix * (3 - 2 * lookMix);
  }
  function frame(ts) {
    raf = requestAnimationFrame(frame);
    if (halfRate && (tick++ & 1)) return;
    // (The first frame, and the first after a pause, is given a sixtieth. Said by a mark and not by the
    // clock reading nothing: a clock that stands at nothing while a page gets ready, as the harness's does,
    // gave every frame until then a sixtieth, so the same still had a frame or two more of grain and of
    // the wet in it on one loading than on the next.)
    const now = clockT(), ms = lastT >= 0 ? now - lastT : 16.7, cpu0 = performance.now();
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
      const sig = signature || {};
      // One owner for each thing on the glass. The world shows its own
      // attacks: the glass does not pump for it.
      U.uCA.value = 0;
      U.uSag.value = reduced ? 0 : X.tapeBrake - 0.6 * X.brakeSnap * Math.sin(X.brakeSnap * 9);
      U.uVignette.value = 0.34 + 0.25 * F.airlockVoid;
      U.uGrain.value = (sig.grain === undefined ? 0.3 : sig.grain) * (0.6 + 0.8 * fs.dna.crunch) * 0.5;
      U.uWarm.value = 0.5 * X.tapeBrake;
      U.uSlice.value = reduced || !debug.slice ? 0 : X.glitchCatch;
      U.uBloom.value = (sig.bloom === undefined ? 1 : sig.bloom) * 0.9;
      // (A world with optics of its own says how much glow and from how bright: the Desk's, from its Lab.)
      const op = world.optics ? world.optics() : null;
      if (op) U.uBloom.value = op.bloomAmt;
      post.setBloomKnee(op ? op.bloomKnee : 0.2);
      U.uFlow.value = fs.t; U.uDrift.value = 0.3 * (1 - 0.6 * F.airlockVoid);
    }
    U.uExposure.value = exposure;
    looks(fs, dt);
    if (paint && world) {
      mark('field');
      if (!debug.field || !world.paint.advect) steps = 0;
      else {
        // The canvas has a rate of its own: whole steps of it, as many as
        // the time that passed holds (three at most: further behind than
        // that it lets go), and the part of a step left over is told to
        // the world, whose view carries the picture forward by it.
        const h = 1 / world.paint.rate;
        acc += real; steps = 0;
        while (acc >= h && steps < 3) { world.beforeStep(steps, h); paint.step(h); acc -= h; steps++; }
        if (acc > h) acc = acc % h;
        world.afterSteps(steps, acc / h);
      }
      mark('view'); markFrame();
      paint.view(post.flat, SW / SH, VW, VH);
      // What a world floats over its own picture (the Desk's sparkles): one
      // draw into the same pixels, before the optics.
      if (world.overlay) world.overlay(post.flat, SW / SH, VW, VH);
      if (!statsOn) endMark();
      post.finish(post.flat, decor, dt, fs.t);
    } else { renderer.setRenderTarget(null); renderer.clear(); }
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

  const onVis = () => { if (document.hidden) { cancelAnimationFrame(raf); raf = 0; } else if (!raf && !dead) { lastT = -1; wallT = 0; raf = requestAnimationFrame(frame); } };
  document.addEventListener('visibilitychange', onVis);
  const onLost = e => { e.preventDefault(); cancelAnimationFrame(raf); raf = 0; };
  // A context that came back has nothing in its buffers: the canvas is
  // cleared and the world told, so it begins again from a picture and
  // not from whatever the memory held.
  const onBack = () => {
    if (dead) return;
    if (paint) { paint.clear(); acc = 0; if (world && world.lost) world.lost(); }
    if (!raf) { lastT = -1; raf = requestAnimationFrame(frame); }
  };
  canvas.addEventListener('webglcontextlost', onLost);
  canvas.addEventListener('webglcontextrestored', onBack);
  if (!document.hidden) raf = requestAnimationFrame(frame);

  return {
    fs: director.fs, director, webgl: !!renderer, get post() { return post; },
    get world() { return worldId; }, get tier() { return TIERS[tier].name; }, get frameMs() { return fpsEma; },
    get ready() { return !renderer || (!!world && !switching); },
    // Everything a report of a run wants, in one object.
    stats() {
      sortRing();
      const T = TIERS[tier];
      return {
        tier: T.name, world: worldId, plate: world && world.sceneId || '', plateBakes: world && world.bakes || 0, mood: world && world.moodName || '', out: [W, H], drawn_at: [VW, VH], scale: rs, scaleLow: rsLow, halfRate, gpuFrame: gpuN ? gpuFrame : null, field: paint ? [paint.width, paint.height] : null, fieldSteps: steps,
        bloomLevels: T.bloom,
        looks: [LOOKS[lookA], LOOKS[lookB]], lookMix: lookMix, calls: renderer ? renderer.info.render.calls : 0,
        drawn, cadence, p50: pct(0.5), p95: pct(0.95), p99: pct(0.99), frames, missed, missedShare: frames ? missed / frames : 0, worstStreak, stalls,
        cpuMs: cpuEma, entryMs, gpuMs: tq ? Object.assign({}, gpu) : null, timer: !!tq,
      };
    },
    // The same, in a few lines for reading out.
    statsText() {
      const s = this.stats(), g = s.gpuMs, f1 = x => x.toFixed(1);
      return `${s.world}  ${s.tier}  out ${s.out.join('x')}  world ${s.drawn_at.join('x')} (${Math.round(100 * s.scale)}% a side, lowest ${Math.round(100 * s.scaleLow)}%${s.halfRate ? ', every second frame' : ''})` + (s.field ? `  canvas ${s.field.join('x')} (${s.fieldSteps} steps)` : '')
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
    // A finger drawn across the picture (x, y: -0.5..0.5 of the frame, up positive; dx, dy: how far it just moved).
    stir(x, y, dx, dy) { if (world && world.stir) world.stir(x, y, dx, dy); },
    // A picture from a file as the plate of a world that has one (an image, a canvas; null: the track's own again).
    setPlateImage(img) {
      if (!world || !world.setPlateTexture) return false;
      if (plateTex) { plateTex.dispose(); plateTex = null; }
      if (!img) { world.setPlateTexture(null); return true; }
      plateTex = new THREE.Texture(img); plateTex.wrapS = plateTex.wrapT = THREE.MirroredRepeatWrapping; plateTex.minFilter = THREE.LinearFilter; plateTex.generateMipmaps = false; plateTex.needsUpdate = true;
      world.setPlateTexture(plateTex);
      return true;
    },
    sparks() { return world && world.sparks || 0; },
    worldState() { return world && world.state || null; },
    // Another mood and another scene, now (a world that reads it glides there).
    shift() { knobs.shift = (knobs.shift || 0) + 1; },
    // Any picture as the plate of a world that has one (the Optical Desk).
    setPlate(tex) { if (world && world.setPlateTexture) world.setPlateTexture(tex); },
    get scene() { return world && world.sceneName ? world.sceneName : ''; }, get mood() { return world && world.moodName ? world.moodName : ''; },
    info() { return renderer ? { programs: renderer.info.programs ? renderer.info.programs.length : 0, geometries: renderer.info.memory.geometries, textures: renderer.info.memory.textures, calls: renderer.info.render.calls, w: W, h: H } : null; },
    setScore(s) { director.setScore(s); },
    looks: LOOKS, get look() { return lookMix > 0 ? lookB : lookA; },
    setLook(k) { lookWant = k; },
    // How soft the world's own forms are: how wide a fold, how far its glow goes.
    setSoft(v) { knobs.soft = Math.max(0, Math.min(1, v)); },
    setWorld, setSignature(sig) { signature = sig; tints(sig); if (world) world.applySignature(sig); },
    dispose() {
      dead = true; gen++;
      cancelAnimationFrame(raf); raf = 0;
      document.removeEventListener('visibilitychange', onVis);
      canvas.removeEventListener('webglcontextlost', onLost);
      canvas.removeEventListener('webglcontextrestored', onBack);
      if (ro) ro.disconnect(); else removeEventListener('resize', resize);
      if (world) { world.dispose(); world = null; }
      if (paint) { paint.dispose(); paint = null; }
      if (plateTex) { plateTex.dispose(); plateTex = null; }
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
