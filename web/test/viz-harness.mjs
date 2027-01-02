// The visualizer's worlds in a real browser, on the harness
// (panel/static/viz/dev.html: the fixture score, no engine, no sound, so
// no build is needed first).
//
//   node web/test/viz-harness.mjs
//   SHOTS=folder   keeps pictures of what it saw
//   ONLY=desk      the Optical Desk's section alone
//
// Headless Chrome with its sound switched off and WebGL drawn in software,
// through the DevTools protocol. It looks at what cannot be seen from
// Node: that every shader of the Wells compiles, what is drawn at what
// size, a change of quality made live (down and back up, the picture
// kept), a lost context coming back, reduced motion, a phone held
// upright, and that dispose leaves nothing.
//
// Software WebGL says whether a thing is right and nothing about how fast
// it is: no time is judged here.
import http from 'node:http';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.join(here, '../../panel/static');
const shots = process.env.SHOTS || '';
if (shots) fs.mkdirSync(shots, { recursive: true });
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.json': 'application/json' };
const server = http.createServer((req, res) => {
  const f = path.join(root, path.normalize(decodeURIComponent(new URL(req.url, 'http://x').pathname)));
  if (!f.startsWith(root) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { res.writeHead(404); return res.end(); }
  res.writeHead(200, { 'Content-Type': TYPES[path.extname(f)] || 'application/octet-stream', 'Cache-Control': 'no-store' });
  fs.createReadStream(f).pipe(res);
});
await new Promise(ok => server.listen(0, '127.0.0.1', ok));
const base = `http://127.0.0.1:${server.address().port}/viz/dev.html`;
const chromeBin = process.env.CHROME || ['google-chrome', 'chromium', 'chromium-browser'].find(b => (process.env.PATH || '').split(':').some(d => fs.existsSync(path.join(d, b))));
if (!chromeBin) { console.error('no Chrome found: set CHROME'); process.exit(2); }
const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'spacedub-vizh-'));
const chrome = spawn(chromeBin, [
  '--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`,
  '--disable-audio-output', '--mute-audio',
  // (GPU=1: this machine's own GPU, for PERF below. Nothing else is judged on it.)
  ...(process.env.GPU ? ['--use-angle=' + (process.env.GPU === '1' ? 'gl' : process.env.GPU), '--enable-gpu', '--ignore-gpu-blocklist'] : ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist']),
  '--no-first-run', '--no-default-browser-check', 'about:blank',
], { stdio: ['ignore', 'ignore', 'pipe'] });
// (Stopped from outside, a run used to leave its browser behind.)
for (const sig of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.on(sig, () => { try { chrome.kill(); } catch (e) {} try { fs.rmSync(profile, { recursive: true, force: true }); } catch (e) {} process.exit(130); });
let wsUrl = '';
await new Promise((ok, no) => {
  const t = setTimeout(() => no(new Error('Chrome did not start')), 20000);
  chrome.stderr.on('data', d => { const m = String(d).match(/DevTools listening on (ws:\/\/\S+)/); if (m) { wsUrl = m[1]; clearTimeout(t); ok(); } });
});
const targets = await (await fetch(`http://127.0.0.1:${new URL(wsUrl).port}/json`)).json();
const ws = new WebSocket(targets.find(t => t.type === 'page').webSocketDebuggerUrl);
await new Promise(ok => ws.addEventListener('open', ok));
let seq = 0;
const waiting = new Map(), errors = [];
ws.addEventListener('message', e => {
  const m = JSON.parse(e.data);
  if (m.id && waiting.has(m.id)) { waiting.get(m.id)(m); waiting.delete(m.id); }
  else if (m.method === 'Runtime.exceptionThrown') errors.push('exception: ' + (m.params.exceptionDetails.exception?.description || m.params.exceptionDetails.text));
  else if (m.method === 'Runtime.consoleAPICalled' && (m.params.type === 'error' || m.params.type === 'warning')) errors.push('console: ' + m.params.args.map(a => a.value ?? a.description).join(' ').slice(0, 600));
});
const cdp = (method, params = {}) => new Promise(ok => { const id = ++seq; waiting.set(id, ok); ws.send(JSON.stringify({ id, method, params })); });
async function js(expr) {
  const r = await cdp('Runtime.evaluate', { expression: `(async () => { ${expr} })()`, awaitPromise: true, returnByValue: true });
  if (r.result.exceptionDetails) throw new Error('in the page: ' + (r.result.exceptionDetails.exception?.description || r.result.exceptionDetails.text));
  return r.result.result.value;
}
const sleep = ms => new Promise(ok => setTimeout(ok, ms));
async function until(expr, ms = 30000, what = expr) {
  const t0 = Date.now();
  for (;;) {
    const v = await js(`return (${expr});`);
    if (v) return v;
    if (Date.now() - t0 > ms) throw new Error('timed out waiting for: ' + what);
    await sleep(150);
  }
}
async function shot(name) {
  if (!shots) return;
  const r = await cdp('Page.captureScreenshot', { format: 'png' });
  fs.writeFileSync(path.join(shots, name + '.png'), Buffer.from(r.result.data, 'base64'));
}
let failed = 0;
const check = (ok, what, detail = '') => { console.log((ok ? 'ok    ' : 'FAIL  ') + what + (detail ? ': ' + detail : '')); if (!ok) failed++; };
await cdp('Runtime.enable'); await cdp('Page.enable');
const size = (w, h, dpr = 1, mobile = false) => cdp('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: dpr, mobile });
// The harness at a moment, its frames played and the picture held.
const open = async query => {
  errors.length = 0;
  await cdp('Page.navigate', { url: base + '?ui=0&' + query });
  await until(`window.viz && window.viz.ready`, 40000, 'the harness: ' + query);
};
const frames = n => until(`window.viz.stats().drawn >= ${n}`, 240000, n + ' frames');
const stats = () => js(`return window.viz.stats();`);
// How much of the picture is lit, and whether it is all one value: read
// from a screenshot's bytes would need a decoder, so the page reads its
// own canvas, once, here and never in a loop that is timed.
const lit = () => js(`const c = document.querySelector('canvas'), t = document.createElement('canvas'); t.width = 64; t.height = 36;
  await new Promise(r => requestAnimationFrame(r));
  const g = t.getContext('2d'); g.drawImage(c, 0, 0, 64, 36); const d = g.getImageData(0, 0, 64, 36).data;
  let sum = 0, max = 0; for (let i = 0; i < d.length; i += 4) { const v = d[i] + d[i + 1] + d[i + 2]; sum += v; if (v > max) max = v; }
  return { mean: sum / (64 * 36 * 3), max: max / 3 };`);

// The picture as 64 by 36 colours (for telling two pictures apart), and how much of it is pale: a place
// that is bright in all three of its colours at once (a white veil is that, and a jewel's colour is not).
const grab = () => js(`const c = document.querySelector('canvas'), t = document.createElement('canvas'); t.width = 64; t.height = 36;
  await new Promise(r => requestAnimationFrame(r));
  const g = t.getContext('2d'); g.drawImage(c, 0, 0, 64, 36); return Array.from(g.getImageData(0, 0, 64, 36).data);`);
const pale = d => { let n = 0; for (let i = 0; i < d.length; i += 4) if (Math.min(d[i], d[i + 1], d[i + 2]) > 150) n++; return n / (d.length / 4); };
const rich = d => { let s = 0; for (let i = 0; i < d.length; i += 4) { const mx = Math.max(d[i], d[i + 1], d[i + 2]), mn = Math.min(d[i], d[i + 1], d[i + 2]); s += mx ? (mx - mn) / mx : 0; } return s / (d.length / 4); };
const differ = (a, b) => { let s = 0; for (let i = 0; i < a.length; i += 4) s += Math.abs(a[i] - b[i]) + Math.abs(a[i + 1] - b[i + 1]) + Math.abs(a[i + 2] - b[i + 2]); return s / (a.length / 4) / 3; };

// STILLS="name|query;name|query" SHOTS=folder [SIZE=1280x720]: only
// pictures, each played into its bar and held (scripts/viz-shot.sh).
if (process.env.STILLS) {
  const [w, h] = (process.env.SIZE || '1280x720').split('x').map(Number);
  await size(w, h);
  for (const one of process.env.STILLS.split(';')) {
    const [name, query] = one.split('|');
    await open(query);
    await frames(+(process.env.FRAMES || 95));
    await js(`await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))); return true;`);
    await shot(name);
    if (process.env.SAY) { const s = await stats(); console.log(`${name}: ${s.world} ${s.flowScene} form ${s.form == null ? '-' : s.form.toFixed(2)} "${s.mood}" bar ${(await js('return window.viz.fs.barF;')).toFixed(1)}`); }
    if (errors.length) console.log(name + ': ' + errors.slice(0, 3).join(' | '));
  }
  ws.close(); chrome.kill(); server.close();
  try { fs.rmSync(profile, { recursive: true, force: true }); } catch (e) {}
  process.exit(0);
}
// PERF="name|query;..." GPU=1 [SIZE=2560x1440] [SECS=6] [SKIP=1]: each run live for
// some seconds, and what the engine's own stopwatch says of it. The
// numbers are this machine's GPU's and nobody else's: they say which of
// two things costs more, and whether the governor holds.
if (process.env.PERF) {
  const [w, h] = (process.env.SIZE || '2560x1440').split('x').map(Number);
  await size(w, h);
  console.log(await js(`const c = document.createElement('canvas').getContext('webgl2'); const e = c && c.getExtension('WEBGL_debug_renderer_info'); return e ? c.getParameter(e.UNMASKED_RENDERER_WEBGL) : 'no renderer';`));
  for (const one of process.env.PERF.split(';')) {
    const [name, query] = one.split('|');
    await open(query);
    await sleep(1500);
    await js(`window.viz.resetStats(); return true;`);
    // SKIP=1: another track every second and a half (the Desk paints a plate for each).
    if (process.env.SKIP) for (let t = 0; t < +(process.env.SECS || 6); t += 1.5) { await sleep(1500); await js(`const sc = window.viz.director.score(); window.viz.setScore(Object.assign({}, sc, { seed: sc.seed + 7919, root: sc.root + 1 })); return true;`); }
    else await sleep(1000 * +(process.env.SECS || 6));
    const s = await stats();
    console.log(`${name}: gpu ${s.gpuFrame === null ? 'no timer' : s.gpuFrame.toFixed(2) + ' ms'}  drawn ${s.drawn_at.join('x')} (${Math.round(100 * s.scale)}% a side, lowest ${Math.round(100 * s.scaleLow)}%)  p50 ${s.p50.toFixed(1)} p95 ${s.p95.toFixed(1)} p99 ${s.p99.toFixed(1)} against ${s.cadence.toFixed(1)}  late ${(100 * s.missedShare).toFixed(1)}% of ${s.frames}  worst run ${s.worstStreak}  cpu ${s.cpuMs.toFixed(2)}  groups ${JSON.stringify(s.gpuMs, (k, v) => typeof v === 'number' ? +v.toFixed(2) : v)}` + (errors.length ? '  | ' + errors[0] : ''));
  }
  ws.close(); chrome.kill(); server.close();
  try { fs.rmSync(profile, { recursive: true, force: true }); } catch (e) {}
  process.exit(0);
}
// ONLY=desk: the Optical Desk's section and nothing else (a few minutes, not twenty).
const only = process.env.ONLY || '';
try {
  await size(960, 540);
  let s, l;
  if (!only) {

  // ---- the tide: it compiles, and is drawn once at the screen's pixels ----
  await open('world=gravity_tide&preset=dubstep&bar=18.55&tier=2&stats=1');
  await frames(100);
  let s = await stats();
  console.log(`      (software: a frame here is about ${s.p50.toFixed(0)} ms, ${s.stalls} over a quarter second)`);
  check(errors.length === 0, 'the tide loads and every shader compiles', errors.slice(0, 2).join(' | '));
  check(s.world === 'gravity_tide' && s.direct && s.scene[0] === s.out[0] && s.scene[1] === s.out[1], 'it is drawn at the pixels it is shown at', `${s.scene.join('x')} for ${s.out.join('x')}`);
  check(s.field && s.field[0] === 768 && s.field[1] === 384, 'its canvas is 768 by 384 at the top tier', s.field && s.field.join('x'));
  check(s.looks[0] === 'Clear' && s.lookMix === 0, 'no look is laid on it until one is chosen');
  check(s.calls > 0 && s.calls <= 11, 'a frame of it is at most eleven draws (the old painted one was thirteen)', `${s.calls}`);
  let l = await lit();
  check(l.max > 60 && l.mean > 2 && l.mean < 90, 'there is a picture, and most of it is dark', `mean ${l.mean.toFixed(1)}, brightest ${l.max.toFixed(0)} of 255`);
  await shot('tide');

  // ---- quality, live: down, and back up, the same world throughout ----
  const before = await js(`window.__w = window.viz.world; window.__p = window.viz.info().programs; return window.viz.info().programs;`);
  await js(`window.viz.setTier(0); return true;`);
  await sleep(600);
  s = await stats();
  check(s.tier === 'LOW' && s.field[0] === 512 && s.field[1] === 256, 'LOW: the canvas is smaller, at once', `${s.field.join('x')}, out ${s.out.join('x')}`);
  l = await lit();
  check(l.max > 60, 'and its picture was kept', `brightest ${l.max.toFixed(0)}`);
  await js(`window.viz.setTier(2); return true;`);
  await sleep(600);
  s = await stats();
  const after = await js(`return window.viz.info().programs;`);
  check(s.tier === 'HIGH' && s.field[0] === 768 && after === before && await js(`return window.viz.ready;`), 'HIGH again, with no shader compiled and no reload', `${after} programs before and after, ${s.tier}, ${s.field.join('x')}`);
  check(errors.length === 0, 'and no error on the way', errors.slice(0, 2).join(' | '));

  // ---- a lost context comes back ----
  await js(`const gl = document.querySelector('canvas').getContext('webgl2'); window.__lose = gl.getExtension('WEBGL_lose_context'); window.__lose.loseContext(); return true;`);
  await sleep(500);
  errors.length = 0;
  await js(`window.__lose.restoreContext(); return true;`);
  await sleep(2500);
  l = await lit();
  check(l.max > 60, 'after a lost context the picture is back', `brightest ${l.max.toFixed(0)}` + (errors.length ? ' | ' + errors[0] : ''));

  // ---- the moments the score is about, each a picture and no error ----
  for (const [name, q] of [['kick', 'bar=17.03'], ['build', 'bar=31.9'], ['return', 'bar=32.15'], ['fake', 'bar=44.08'], ['real', 'bar=44.58'], ['throw', 'bar=10.6'], ['wash', 'bar=66'], ['grey', 'bar=33&gray=1']]) {
    await open(`world=gravity_tide&preset=dubstep&tier=1&${q}`);
    await frames(95);
    l = await lit();
    check(errors.length === 0 && l.max > 25, `the tide at the ${name}`, `mean ${l.mean.toFixed(1)}, brightest ${l.max.toFixed(0)}` + (errors.length ? ' | ' + errors[0] : ''));
    await shot('tide-' + name);
  }
  // Three presets, in grey: not the same picture.
  const greys = [];
  for (const p of ['deep+140', 'grime+hook', 'dubstep+wobble']) {
    await open(`world=gravity_tide&preset=${p}&tier=1&bar=20&gray=1`);
    await frames(95);
    greys.push((await lit()).mean);
    await shot('tide-grey-' + p.replace('+', '-'));
  }
  check(errors.length === 0 && new Set(greys.map(g => g.toFixed(1))).size === 3, 'three presets of the family are three pictures, without colour', greys.map(g => g.toFixed(1)).join(', '));

  // ---- a look chosen by hand is still laid on it ----
  await open('world=gravity_tide&preset=dubstep&bar=18.55&tier=1&look=2');
  await frames(95);
  s = await stats();
  check(s.looks[0] === 'Oil' && errors.length === 0, 'a look chosen by hand is laid on it', s.looks[0] + ', ' + s.calls + ' draws');
  await shot('tide-oil');

  // ---- reduced motion, a phone upright, and the knobs ----
  await open('world=gravity_tide&preset=dubstep&bar=17.03&tier=1&reduced=1');
  await frames(95);
  l = await lit();
  check(errors.length === 0 && l.max > 40, 'with reduced motion it draws', `brightest ${l.max.toFixed(0)}`);
  await size(390, 844, 2, true);
  await open('world=gravity_tide&preset=dubstep&bar=18.55&tier=1&soft=0.9&motion=0.4&detail=1.4&pin=1');
  await frames(95);
  s = await stats(); l = await lit();
  check(errors.length === 0 && l.max > 40 && s.out[1] > s.out[0], 'a phone held upright, with the three dials moved and the composition pinned', `${s.out.join('x')}, brightest ${l.max.toFixed(0)}`);
  await shot('tide-phone');
  await size(960, 540);

  // ---- Flow: a field of colour, a lens, and fewer pixels with nothing rebuilt ----
  await open('world=flow&preset=dubstep&bar=6&tier=2&form=0');
  await frames(95);
  s = await stats(); l = await lit();
  check(errors.length === 0 && s.world === 'flow' && s.direct, 'Flow loads and its shader compiles', errors.slice(0, 2).join(' | '));
  check(s.calls > 0 && s.calls <= 10 && s.fieldSteps === 0, 'it keeps no canvas: no step of one, and a frame is at most ten draws', `${s.calls} draws, ${s.fieldSteps} steps`);
  check(l.mean > 35 && l.mean < 140 && l.max < 250, 'as a field the whole frame is colour, and nothing glares', `mean ${l.mean.toFixed(1)}, brightest ${l.max.toFixed(0)} of 255`);
  await shot('flow-field');
  const progs = await js(`return window.viz.info().programs;`);
  await open('world=flow&preset=dubstep&bar=36.3&tier=2&form=1&scale=0.6');
  await frames(95);
  s = await stats(); l = await lit();
  check(errors.length === 0 && s.drawn_at[0] < s.scene[0] * 0.65 && s.scene[0] === s.out[0], 'drawn into a part of its buffer, the buffer as it was', `${s.drawn_at.join('x')} of ${s.scene.join('x')}`);
  check(l.mean > 25 && l.max > 120 && await js(`return window.viz.info().programs;`) === progs, 'and the lens is a picture, with the same shaders', `mean ${l.mean.toFixed(1)}, brightest ${l.max.toFixed(0)}`);
  await shot('flow-lens');
  for (const [name, q] of [['kick', 'bar=17.03'], ['return', 'bar=32.1'], ['fake', 'bar=44.08'], ['wash', 'bar=66'], ['reduced', 'bar=17.03&reduced=1']]) {
    await open(`world=flow&preset=dubstep&tier=1&${q}`);
    await frames(95);
    l = await lit();
    check(errors.length === 0 && l.mean > 20, `Flow at the ${name}`, `mean ${l.mean.toFixed(1)}, brightest ${l.max.toFixed(0)}` + (errors.length ? ' | ' + errors[0] : ''));
    await shot('flow-' + name);
  }
  // ---- Flow's scenes: each compiles and is a picture, and at form 0 they are all the field ----
  const fields = [];
  for (const id of ['lens', 'mirage', 'canopy', 'bloom', 'veils', 'glass', 'nave', 'zion', 'ferro']) {
    await open(`world=flow_${id}&preset=dubstep&bar=36.3&tier=1&form=1`);
    await frames(95);
    s = await stats(); l = await lit();
    check(errors.length === 0 && s.flowScene === id && l.mean > 20 && l.max < 252, `the scene "${id}" compiles and is a picture`, `mean ${l.mean.toFixed(1)}, brightest ${l.max.toFixed(0)}` + (errors.length ? ' | ' + errors[0] : ''));
    await shot('flow-' + id);
    await open(`world=flow_${id}&preset=dubstep&bar=20&tier=1&form=0`);
    await frames(95);
    fields.push((await lit()).mean);
  }
  check(Math.max(...fields) - Math.min(...fields) < 0.5, 'with no form every scene is the same field (so one is changed for another there, unseen)', fields.map(x => x.toFixed(1)).join(' '));
  // The journey: played through the breakdown, another scene is in view
  // after it, with no error and no world loaded.
  await open('world=flow&preset=dubstep&bar=22&tier=1&play=1&hz=60');
  await frames(30);
  const sc0 = (await stats()).flowScene;
  await frames(1300);
  s = await stats(); l = await lit();
  check(errors.length === 0 && s.world === 'flow' && s.flowScene !== sc0 && l.mean > 15, 'the journey changes its scene at the breakdown, in the same world', `${sc0} then ${s.flowScene}` + (errors.length ? ' | ' + errors[0] : ''));
  await open('world=flow&preset=dubstep&bar=36.3&tier=1&form=1&move=veils');
  await frames(95);
  check((await stats()).flowScene === 'veils', 'and the harness can hold it on one scene (?move=)');
  await size(390, 844, 2, true);
  await open('world=flow&preset=dubstep&bar=36.3&tier=1&form=1');
  await frames(95);
  s = await stats(); l = await lit();
  check(errors.length === 0 && l.mean > 20 && s.out[1] > s.out[0], 'Flow on a phone held upright', `${s.out.join('x')}, mean ${l.mean.toFixed(1)}`);
  await shot('flow-phone');
  await size(960, 540);

  }
  // ---- the Optical Desk: a plate painted from the track, a wet return, one transformation a channel ----
  if (!only || only === 'desk') {
  // (The hats as they stood when these were written: combo, and the third pass's sizes. What the Lab rests at is Eli's to move.)
  const DESK = 'world=optical_desk&preset=dubstep&hatMode=combo&hatGain=1.25&hatWarp=1.2&hatChroma=1.3&hatSpread=1&hatShiver=0.75&hatOpen=1.5';
  await open(DESK + '&bar=18.55&tier=2&stats=1');
  await frames(100);
  s = await stats(); l = await lit();
  check(errors.length === 0 && s.world === 'optical_desk' && s.direct, 'the Optical Desk loads and every shader compiles', errors.slice(0, 2).join(' | '));
  check(s.field && s.field[0] === 640 && s.field[1] === 360, 'its wet return is 640 by 360', s.field && s.field.join('x'));
  check(s.calls > 0 && s.calls <= 13 && s.looks[0] === 'Clear', 'a frame of it is at most thirteen draws (the sparks and shards are one), and no look is laid on it until one is chosen', `${s.calls} draws`);
  check(l.mean > 30 && l.mean < 150 && l.max < 252, 'the whole frame is colour, never black and nothing glaring', `mean ${l.mean.toFixed(1)}, brightest ${l.max.toFixed(0)} of 255`);
  check(s.plateBakes === 1, 'the plate was painted once, before the first frame', `${s.plateBakes}`);
  await shot('desk');
  // The painting is the track's: Build Now (a new revision) leaves it, another track paints another.
  const progs2 = await js(`return window.viz.info().programs;`);
  await js(`const sc = window.viz.director.score(); window.viz.setScore(Object.assign({}, sc, { rev: sc.rev + 1, bpm: sc.bpm })); return true;`);
  await frames((await stats()).drawn + 6);
  check((await stats()).plateBakes === 1, 'a new revision of the same track does not repaint the plate');
  await js(`const sc = window.viz.director.score(); window.viz.setScore(Object.assign({}, sc, { seed: 424242, root: 45, mode: 'dorian', skeleton: 'onedrop' })); return true;`);
  await frames((await stats()).drawn + 6);
  s = await stats();
  check(s.plateBakes === 2 && errors.length === 0 && await js(`return window.viz.info().programs;`) === progs2, 'another track paints another plate, with no shader compiled', `${s.plateBakes} painted, ${s.flowScene}`);
  // Quality, live: the plates repainted at their size, the wet kept.
  await js(`window.viz.setTier(0); return true;`);
  await sleep(600);
  s = await stats(); l = await lit();
  check(s.tier === 'LOW' && s.field[0] === 448 && s.field[1] === 252 && l.mean > 30, 'LOW: smaller plates and a smaller wet return, at once, and a picture', `${s.field.join('x')}, mean ${l.mean.toFixed(1)}`);
  await js(`window.viz.setTier(2); return true;`);
  await sleep(600);
  s = await stats();
  check(s.tier === 'HIGH' && s.field[0] === 640 && await js(`return window.viz.info().programs;`) === progs2 && errors.length === 0, 'HIGH again, with no shader compiled and no error', errors.slice(0, 2).join(' | '));
  await js(`const gl = document.querySelector('canvas').getContext('webgl2'); window.__lose = gl.getExtension('WEBGL_lose_context'); window.__lose.loseContext(); return true;`);
  await sleep(500);
  errors.length = 0;
  await js(`window.__lose.restoreContext(); return true;`);
  await sleep(2500);
  l = await lit();
  check(l.mean > 30, 'after a lost context the plate is painted again', `mean ${l.mean.toFixed(1)}` + (errors.length ? ' | ' + errors[0] : ''));
  // Any picture as the plate (the way in for a painting from outside).
  errors.length = 0;
  await js(`const T = await import('./three.js'); const d = new Uint8Array(64 * 64 * 4); for (let i = 0; i < 64 * 64; i++) { const x = i % 64, y = i >> 6; d[i * 4] = 128 + 100 * Math.sin(x / 7); d[i * 4 + 1] = 128 + 100 * Math.sin(y / 9); d[i * 4 + 2] = 90; d[i * 4 + 3] = 255; }
    const t = new T.DataTexture(d, 64, 64); t.magFilter = T.LinearFilter; t.minFilter = T.LinearFilter; t.needsUpdate = true; window.viz.setPlate(t); return true;`);
  await sleep(2500);
  s = await stats(); l = await lit();
  check(errors.length === 0 && s.flowScene === 'external' && l.mean > 20, 'a picture from outside can be its plate', `mean ${l.mean.toFixed(1)}` + (errors.length ? ' | ' + errors[0] : ''));
  for (const [name, q] of [['kick', 'bar=17.03'], ['throw', 'bar=10.6'], ['breath', 'bar=31.9'], ['return', 'bar=32.12'], ['fake', 'bar=44.05'], ['real', 'bar=44.58'], ['wash', 'bar=66'], ['reduced', 'bar=17.03&reduced=1']]) {
    await open(`${DESK}&tier=1&${q}`);
    await frames(95);
    l = await lit();
    check(errors.length === 0 && l.mean > 18 && l.max < 253, `the Desk at the ${name}`, `mean ${l.mean.toFixed(1)}, brightest ${l.max.toFixed(0)}` + (errors.length ? ' | ' + errors[0] : ''));
    await shot('desk-' + name);
  }
  // The sparks: a struck spring throws some, of whichever kind is chosen, and `off` throws none; all in one draw.
  for (const [kind, want] of [['mix', true], ['bokeh', true], ['petals', true], ['off', false]]) {
    await open(`${DESK}&tier=1&bar=14.06&spark=${kind}&stats=1`);
    await frames(95);
    const n = await js(`return window.viz.sparks();`);
    check(errors.length === 0 && (want ? n > 3 : n === 0), `sparks, ${kind}`, `${n} in the air` + (errors.length ? ' | ' + errors[0] : ''));
    await shot('desk-sparks-' + kind);
  }
  // The hats: one just fallen is a cut in flight, and the one before it is still fading.
  await open(`${DESK}&tier=1&bar=17.17`);
  await frames(95);
  let ws1 = await js(`return window.viz.worldState();`);
  check(errors.length === 0 && ws1.drops >= 2 && ws1.section === 2, 'a hat that has just fallen is a cut across the liquid, and the one before it has not gone', `${ws1.drops} in flight, section ${ws1.section}`);
  // Pitch is a place: the bass's heavy body is somewhere else for another note, and its colour is turned.
  const b0 = async q => (await open(`${DESK}&tier=1&${q}`), await frames(95), (await js(`return window.viz.worldState();`)).bodies[0]);
  const lowNote = await b0('bar=16.2'), highNote = await b0('bar=16.62');
  check(Math.hypot(highNote[0] - lowNote[0], highNote[1] - lowNote[1]) > 0.08 && Math.abs(highNote[2] - lowNote[2]) > 0.05, 'the bass\'s body goes to its note\'s place, and its colour turns with it', `(${lowNote.map(v => v.toFixed(2))}) on the root, (${highNote.map(v => v.toFixed(2))}) a fourth up`);
  // The tune, heard: the lead's body is higher for a higher note.
  const b2 = async q => (await open(`${DESK}&tier=1&tone=1&${q}`), await frames(95), (await js(`return window.viz.worldState();`)).bodies[2]);
  const t1 = await b2('bar=18.05'), t2 = await b2('bar=18.68');
  check(errors.length === 0 && t2[1] - t1[1] > 0.1, 'with a tune to hear, the lead\'s body rises as the tune does', `${t1[1].toFixed(2)} on the low note, ${t2[1].toFixed(2)} an octave up`);
  // The sections: played through three of them, the view has been to three places, and no body has left the frame.
  await size(480, 270);
  await open(`${DESK}&tier=0&bar=14&play=1&hz=15&motion=1.5`);
  const seen = new Set(); let out = 0, worst = 0;
  for (let n = 0; n < 40; n++) {
    await frames((await stats()).drawn + 12);
    const w = await js(`return window.viz.worldState();`);
    seen.add(w.section + ':' + w.pan.map(v => v.toFixed(1)).join(','));
    for (const b of w.bodies) { const over = Math.max(Math.abs(b[0]) - w.half[0], Math.abs(b[1]) - w.half[1]); if (!(over < 0.4)) out++; if (over > worst) worst = over; }
  }
  const secs = new Set([...seen].map(x => x.split(':')[0]));
  check(errors.length === 0 && secs.size >= 3 && out === 0, 'played through three sections of the track with the dial all the way up, every body stays by the frame', `sections ${[...secs].join(', ')}; the furthest out ${worst.toFixed(2)}` + (errors.length ? ' | ' + errors[0] : ''));
  await size(960, 540);
  // Four tracks of one preset: four paintings.
  const plates = [];
  for (const sd of [11, 2222, 333333, 44444444]) {
    await open(`${DESK}&tier=1&bar=20&seed=${sd}&gray=1`);
    await frames(95);
    plates.push((await lit()).mean.toFixed(1) + ' ' + (await stats()).mood);
    await shot('desk-track-' + sd);
  }
  check(errors.length === 0 && new Set(plates).size === 4, 'four tracks of one preset are four paintings', plates.join(', '));
  // ---- the third pass (VISUALIZER_OPTICAL_DESK_V3_SPEC.md) ----
  // No white veil: at a stab, at the return and in the groove, hardly any of the picture is pale, and it is rich.
  for (const [name, q] of [['groove', 'bar=18.55'], ['stab', 'bar=16.06'], ['return', 'bar=32.3'], ['peak', 'bar=36.4']]) {
    await open(`${DESK}&tier=1&${q}`);
    await frames(95);
    const d = await grab(), sst = await stats();
    check(errors.length === 0 && pale(d) < 0.04 && rich(d) > 0.45 && sst.looks[0] === 'Clear', `no white veil at the ${name}: the picture is colour`, `${(100 * pale(d)).toFixed(1)}% of it pale, richness ${rich(d).toFixed(2)}` + (errors.length ? ' | ' + errors[0] : ''));
  }
  // The glow is the world's to ask for: a high knee and little of it here, and the old ones as they were elsewhere.
  await open(`${DESK}&tier=1&bar=18.55&bloomAmt=1.2&bloomKnee=0.2`);
  await frames(95);
  const glowy = await lit();
  await open(`${DESK}&tier=1&bar=18.55`);
  await frames(95);
  l = await lit();
  check(glowy.mean > l.mean + 6, 'the Lab\'s bloom dials reach the optics (the old low knee and a lot of it is a lighter picture)', `mean ${l.mean.toFixed(1)} at rest, ${glowy.mean.toFixed(1)} with the old glow`);
  // The hats: every style is a picture, is not the picture without hats, and is the thing it says it is.
  await open(`${DESK}&tier=1&bar=17.17&hatMode=off`);
  await frames(95);
  const noHat = await grab();
  ws1 = await js(`return window.viz.worldState();`);
  check(errors.length === 0 && ws1.drops === 0 && ws1.glass < 0.01 && await js(`return window.viz.sparks();`) === 0, 'hats off: nothing of them in the painting and nothing over it');
  for (const [mode, q, ok, say] of [
    ['prism', 'bar=17.17', w => w.drops >= 1 && w.ripples === 0, w => `${w.drops} cuts`],
    ['mercury', 'bar=17.17', w => w.ripples >= 1 && w.ripples === w.drops, w => `${w.ripples} ripples`],
    ['glass', 'bar=17.17', w => w.glass > 0.1 && w.drops === 0, w => `ribs ${w.glass.toFixed(2)}`],
    ['shards', 'bar=17.17', (w, n) => n >= 3 && w.drops === 0, (w, n) => `${n} shards`],
    ['combo', 'bar=17.17', w => w.drops >= 1 && w.ripples === 0, w => `${w.drops} cuts for closed hats`],
    ['combo', 'bar=17.42&hats=open', w => w.ripples >= 1 && w.drops > w.ripples, w => `${w.ripples} ripple for the open hat, ${w.drops - w.ripples} cuts`],
  ]) {
    await open(`${DESK}&tier=1&${q}&hatMode=${mode}`);
    await frames(95);
    const d = await grab(), w = await js(`return window.viz.worldState();`), n = await js(`return window.viz.sparks();`);
    const far = q === 'bar=17.17' ? differ(d, noHat) : 9;
    check(errors.length === 0 && ok(w, n) && far > 0.8 && pale(d) < 0.05, `hats, ${mode}${q.includes('open') ? ' with open hats' : ''}: seen, and never white`, `${say(w, n)}; ${far === 9 ? '' : 'the picture differs from no hats by ' + far.toFixed(1) + ' of 255; '}${(100 * pale(d)).toFixed(1)}% pale` + (errors.length ? ' | ' + errors[0] : ''));
    await shot('desk-hat-' + mode + (q.includes('open') ? '-open' : ''));
  }
  // The five topologies: each is what the liquid runs as when asked for, and a picture; the fold folds.
  const flows = [];
  for (const t of ['drift', 'vortex', 'radial', 'cross', 'kaleido']) {
    await open(`${DESK}&tier=1&bar=18.55&flowTopo=${t}`);
    await frames(95);
    const w = await js(`return window.viz.worldState();`);
    l = await lit();
    flows.push(w.flow.map(v => v.toFixed(2)).join(','));
    check(errors.length === 0 && w.topo === t && l.mean > 25 && (t === 'kaleido' ? w.kaleido > 0.5 : w.kaleido < 0.01), `flow, ${t}`, `mean ${l.mean.toFixed(1)}` + (t === 'kaleido' ? `, folded ${w.kaleido.toFixed(2)}` : '') + (errors.length ? ' | ' + errors[0] : ''));
    await shot('desk-flow-' + t);
  }
  check(new Set(flows).size === 5, 'the five are five different currents');
  // Auto: played through three sections, the liquid has run more than one way.
  await size(480, 270);
  await open(`${DESK}&tier=0&bar=15&play=1&hz=15`);
  const topos = new Set();
  for (let n = 0; n < 30; n++) { await frames((await stats()).drawn + 12); topos.add((await js(`return window.viz.worldState();`)).topo); }
  check(errors.length === 0 && topos.size >= 2, 'left to itself, the topology changes with the sections', [...topos].join(', '));
  // A main return paints the track's plate over again (a third of a second after it lands), and Re-Bake does when asked.
  await open(`${DESK}&tier=0&bar=31.6&play=1&hz=15`);
  const bakes0 = (await stats()).plateBakes;
  await until(`window.viz.fs.barF > 33.2`, 120000, 'the return to be played through');
  const bakes1 = (await stats()).plateBakes;
  await js(`window.viz.rebake(); return true;`);
  await until(`window.viz.fs.barF > 35.5`, 120000, 'a fade to end');
  const bakes2 = (await stats()).plateBakes;
  check(errors.length === 0 && bakes1 === bakes0 + 1 && bakes2 === bakes1 + 1, 'the return paints the plate over again, and Re-Bake does', `${bakes0}, then ${bakes1}, then ${bakes2}`);
  await size(960, 540);
  // The track's three moods: three of them, and the act follows the plan's chapters.
  await open(`${DESK}&tier=1&bar=20`);
  await frames(95);
  const act0 = await js(`return window.viz.worldState();`), col0 = await grab();
  await open(`${DESK}&tier=1&bar=52`);
  await frames(95);
  const act2 = await js(`return window.viz.worldState();`);
  await open(`${DESK}&tier=1&bar=20&chordColor=0`);
  await frames(95);
  const flatC = await js(`return window.viz.worldState();`);
  check(new Set(act0.acts).size === 3 && act0.act < 0.1 && act2.act > 1.9 && flatC.split === 0, 'a track has three moods, the third chapter is in the third, and the chord-colour dial at nothing turns nothing', `${act0.acts.join(' > ')}; act ${act0.act.toFixed(2)} at bar 20, ${act2.act.toFixed(2)} at bar 52`);
  // The wet: crisp at rest (hardly any spread), and each of the three blends is a picture.
  check(act0.wetDiff < 0.03, 'the wet hardly spreads at rest', `${act0.wetDiff.toFixed(3)} a step`);
  const blends = {};
  for (const bl of ['dye', 'screen', 'add']) {
    await open(`${DESK}&tier=1&bar=19.3&wetBlend=${bl}&wetMix=1.4`);
    await frames(95);
    blends[bl] = (await lit()).mean;
    check(errors.length === 0 && blends[bl] > 25, `the wet laid on as ${bl}`, `mean ${blends[bl].toFixed(1)}` + (errors.length ? ' | ' + errors[0] : ''));
  }
  check(blends.add > blends.dye + 1, 'a dye stains where adding lit: the dyed picture is the darker', `${blends.dye.toFixed(1)} against ${blends.add.toFixed(1)}`);
  // Three sounds, each a thing of its own: the tide of a build, the vocoder's bars, the iris of a recording.
  {
    const at = async q => { await open(`${DESK}&tier=1&${q}`); await frames(95); return { st: await js(`return window.viz.worldState();`), px: await grab() }; };
    const quiet = await at('bar=20.3&m.hat=0.001'), news = await at('bar=20.3&m.news=0.5'), mic = await at('bar=20.3&m.mic=0.5'), cutV = await at('bar=20.3&m.news=0.5&m.mic=0.5&chVis_m=1');
    check(quiet.st.voc < 0.01 && quiet.st.iris[1] < 0.01 && quiet.st.tide[1] < 0.01, 'with no voice and no build there is no bar of glass, no iris and no tide', `${quiet.st.voc.toFixed(2)} ${quiet.st.iris[1].toFixed(2)} ${quiet.st.tide[1].toFixed(2)}`);
    check(news.st.voc > 0.4 && news.st.iris[1] < 0.01 && Math.max(...news.st.bars) > 0.3 && differ(news.px, quiet.px) > 2, 'the vocoder stands its bars of glass up, and opens no iris', `bars ${news.st.voc.toFixed(2)}, the tallest ${Math.max(...news.st.bars).toFixed(2)}, ${differ(news.px, quiet.px).toFixed(1)} of 255 from the picture without`);
    check(mic.st.iris[1] > 0.4 && mic.st.voc < 0.01 && mic.st.iris[0] > 0.07 && differ(mic.px, quiet.px) > 0.6, 'a recording opens the iris, and stands no bar up', `iris ${mic.st.iris[1].toFixed(2)}, ${mic.st.iris[0].toFixed(3)} wide, ${differ(mic.px, quiet.px).toFixed(1)} of 255 from the picture without`);
    check(cutV.st.voc < 0.01 && cutV.st.iris[1] < 0.01, 'and both are the visitors\' channel of the Lab: cut, neither is there');
    const early = await at('bar=29'), late = await at('bar=31.3'), cutF = await at('bar=31.3&chFx_m=1'), after = await at('bar=33.5');
    check(early.st.tide[1] > 0.3 && late.st.tide[1] > 0.3 && late.st.tide[0] > early.st.tide[0] + 0.2 && late.st.tide[2] < early.st.tide[2] - 0.02, 'over a build the tide\'s front climbs the frame and narrows', `at ${early.st.tide[0].toFixed(2)} then ${late.st.tide[0].toFixed(2)}, ${early.st.tide[2].toFixed(3)} wide then ${late.st.tide[2].toFixed(3)}`);
    check(cutF.st.tide[1] < 0.01 && differ(late.px, cutF.px) > 1.5 && after.st.tide[1] < 0.01, 'it is the effects\' channel of the Lab, and after the drop it is gone', `${differ(late.px, cutF.px).toFixed(1)} of 255 from the picture without`);
  }
  // The Lab: a sound cut does nothing, a sound soloed leaves only itself, and the engine keeps and resets the dials.
  await open(`${DESK}&tier=1&bar=17.17&chHat_m=1`);
  await frames(95);
  ws1 = await js(`return window.viz.worldState();`);
  const muted = differ(await grab(), noHat);
  await open(`${DESK}&tier=1&bar=16.06&chHat_s=1`);
  await frames(95);
  const solo = await js(`return window.viz.worldState();`);
  await open(`${DESK}&tier=1&bar=16.06`);
  await frames(95);
  const full = await js(`return window.viz.worldState();`);
  check(ws1.drops === 0 && muted < 0.8 && solo.stab === 0 && full.stab > 0.3, 'a hat cut in the Lab is the picture with no hats, and with the hats soloed a stab does nothing', `cut: ${muted.toFixed(2)} of 255 from no hats; the stab ${full.stab.toFixed(2)}, and ${solo.stab.toFixed(2)} under the solo`);
  const labOk = await js(`const e = window.viz, L = e.getLab(), same = L === e.knobs.lab; const a = e.setLab('bloomAmt', 99), b = e.setLab('hatMode', 'nonsense'), c = e.setLab('nothing', 1);
    const v = L.bloomAmt; e.setLab('chKick_m', 1); e.setLabAll({ hatGain: 2 }); const g = L.hatGain, m = L.chKick_m; e.resetLab();
    return { same, a, b, c, v, g, m, back: L.hatGain === 0.62 && L.bloomAmt === 0.22 && L.hatMode === 'mercury' && e.getLab() === L, n: e.labDefs.length };`);
  check(labOk.same && labOk.a && !labOk.b && !labOk.c && labOk.v === 1.5 && labOk.g === 2 && labOk.m === 0 && labOk.back && labOk.n >= 36, 'the Lab\'s dials are one object of the engine\'s: kept within their ranges, set together, and put back', `${labOk.n} dials`);
  // The drawer: every dial drawn, A/B and Reset, a readout; and shut it is hidden with no timer left.
  await open(`${DESK}&tier=1&bar=18.55&lab=1&hatMode=glass&contrast=1.5`);
  await until(`window.lab && window.lab.isOpen`, 15000, 'the drawer');
  await frames(95);
  await sleep(400);
  const dr = await js(`const box = document.getElementById('vizLab'), L = window.viz.getLab(), btn = t => [...box.querySelectorAll('.lh button')].find(b => b.textContent.startsWith(t));
    const rows = box.querySelectorAll('.row').length, sm = box.querySelectorAll('.sm').length, hud = box.querySelector('.st').textContent;
    btn('A/B').click(); const b = L.hatMode + ' ' + L.contrast; btn('B').click(); const a = L.hatMode + ' ' + L.contrast;
    const r = document.getElementById('vizLab_hatGain'); r.value = '2'; r.oninput(); const g = L.hatGain;
    box.querySelector('.sm.s').click(); const solo = L.chBass_s; btn('Next').click(); const flow = L.flowTopo;
    btn('Reset').click(); const z = L.hatMode + ' ' + L.hatGain + ' ' + L.chBass_s + ' ' + L.flowTopo;
    const shown = getComputedStyle(box).display; window.lab.close(); const hidden = getComputedStyle(box).display;
    return { rows, sm, hud, a, b, g, solo, flow, z, shown, hidden };`);
  check(errors.length === 0 && dr.rows === (await js(`return window.viz.labDefs.length;`)) && dr.sm === 20 && /section \d/.test(dr.hud) && dr.b === 'mercury 1.15' && dr.a === 'glass 1.5' && dr.g === 2 && dr.solo === 1 && dr.flow !== 'auto' && dr.z === 'mercury 0.62 0 auto' && dr.shown === 'flex' && dr.hidden === 'none',
    'the Lab\'s drawer: every dial, solo and mute for each sound, A/B, Next flow, Reset, and a readout', `${dr.rows} dials, ${dr.sm / 2} channels; A/B: "${dr.a}" and "${dr.b}"; "${dr.hud.split('\n')[2] || ''}"` + (errors.length ? ' | ' + errors[0] : ''));
  await size(390, 844, 2, true);
  await open(DESK + '&bar=18.55&tier=1&soft=0.9&motion=0.4&detail=1.4&pin=1');
  await frames(95);
  s = await stats(); l = await lit();
  check(errors.length === 0 && l.mean > 25 && s.out[1] > s.out[0] && s.field[1] > s.field[0], 'the Desk on a phone held upright, its wet return upright too, with the dials moved and the plate pinned', `${s.out.join('x')}, wet ${s.field.join('x')}, mean ${l.mean.toFixed(1)}`);
  await shot('desk-phone');
  await size(960, 540);

  }
  if (!only) {
  // ---- the other two Wells still stand ----
  await open('world=gravity_light&preset=dubstep&bar=33&tier=2');
  await frames(95);
  s = await stats(); l = await lit();
  check(errors.length === 0 && s.painted && !s.direct && l.max > 40, 'the painted Well draws', `out ${s.out.join('x')}, world ${s.scene.join('x')}, brightest ${l.max.toFixed(0)}`);
  await js(`window.viz.setTier(0); return true;`);
  await sleep(500);
  s = await stats();
  check(s.field[0] === 768 && errors.length === 0, 'and its canvas follows a change of quality', s.field.join('x'));
  await open('world=gravity_well&preset=dubstep&bar=33&tier=2');
  await frames(95);
  s = await stats(); l = await lit();
  check(errors.length === 0 && !s.painted && s.holeSteps === 56 && l.max > 40, 'the Well of solid things draws', `${s.holeSteps} steps, msaa ${s.samples}`);
  await js(`window.viz.setTier(0); return true;`);
  await until(`window.viz.ready && window.viz.stats().holeSteps === 24`, 30000, 'the Well rebuilt for LOW');
  await sleep(800);
  l = await lit();
  check(errors.length === 0 && l.max > 40, 'and a change of quality rebuilds it for its tier (its steps and its counts too)', `24 steps, brightest ${l.max.toFixed(0)}`);

  // ---- what the harness can leave out ----
  await open('world=gravity_tide&preset=dubstep&bar=18.55&tier=1&off=bloom,field,slice');
  await frames(95);
  s = await stats();
  check(errors.length === 0 && s.fieldSteps === 0 && s.calls <= 6, 'stages can be left out one at a time', `${s.calls} draws without the glow and the canvas`);
  await open('world=gravity_tide&preset=dubstep&bar=18.55&tier=1&off=raw');
  await frames(95);
  l = await lit();
  check(errors.length === 0 && l.max > 40, 'and the world shown with nothing of the optics');

  }
  // ---- dispose ----
  await js(`window.viz.dispose(); return true;`);
  check(await js(`return !document.querySelector('canvas');`), 'dispose leaves no canvas');
} catch (e) {
  console.log('FAIL  ' + e.message);
  if (errors.length) console.log('      ' + errors.slice(0, 5).join(' | '));
  failed++;
  try { await shot('failed'); } catch (x) {}
}
ws.close(); chrome.kill(); server.close();
try { fs.rmSync(profile, { recursive: true, force: true }); } catch (e) {}
console.log(failed ? `${failed} failed` : 'all passed');
process.exit(failed ? 1 : 0);
