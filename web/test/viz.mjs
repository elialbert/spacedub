// The visualizer in a real browser, without ears and without speakers,
// against either engine.
//
//   web/build-web.sh && node web/test/viz.mjs            the browser engine (web/dist)
//   VIZ_URL=http://127.0.0.1:8470/ node web/test/viz.mjs  the dev panel (SuperCollider's dev engine)
//   SHOTS=folder   keeps pictures of what it saw
//   NOSTART=1      does not press Start (the band is already playing)
//
// Headless Chrome with its sound switched off (--disable-audio-output and
// --mute-audio) and WebGL drawn in software, driven through the DevTools
// protocol. It looks at the button, the layer, the clock against the
// engine's own bar, the score, a change of preset, the plain picture
// where there is no WebGL, and that shutting it leaves nothing behind.
//
// No packages: Node's own http and WebSocket.
import http from 'node:http';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const dist = path.join(here, '../dist');
const shots = process.env.SHOTS || '';
if (shots) fs.mkdirSync(shots, { recursive: true });
let base = process.env.VIZ_URL || '', server = null;
if (!base) {
  if (!fs.existsSync(path.join(dist, 'spacedub.wasm'))) { console.error('build first: web/build-web.sh'); process.exit(2); }
  const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.json': 'application/json', '.wasm': 'application/wasm', '.png': 'image/png' };
  server = http.createServer((req, res) => {
    let p = decodeURIComponent(new URL(req.url, 'http://x').pathname);
    if (p.endsWith('/')) p += 'index.html';
    const f = path.join(dist, path.normalize(p));
    if (!f.startsWith(dist) || !fs.existsSync(f)) { res.writeHead(404); return res.end(); }
    res.writeHead(200, { 'Content-Type': TYPES[path.extname(f)] || 'application/octet-stream', 'Cache-Control': 'no-store' });
    fs.createReadStream(f).pipe(res);
  });
  await new Promise(ok => server.listen(0, '127.0.0.1', ok));
  base = `http://127.0.0.1:${server.address().port}/`;
}
const chromeBin = process.env.CHROME || ['google-chrome', 'chromium', 'chromium-browser'].find(b => (process.env.PATH || '').split(':').some(d => fs.existsSync(path.join(d, b))));
if (!chromeBin) { console.error('no Chrome found: set CHROME'); process.exit(2); }
const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'spacedub-viz-'));
const chrome = spawn(chromeBin, [
  '--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`,
  // Nothing may sound: the engine runs into a sink that goes nowhere.
  '--disable-audio-output', '--mute-audio', '--autoplay-policy=no-user-gesture-required',
  '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist',
  '--no-first-run', '--no-default-browser-check', 'about:blank',
], { stdio: ['ignore', 'ignore', 'pipe'] });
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
  else if (m.method === 'Runtime.consoleAPICalled' && m.params.type === 'error') errors.push('console.error: ' + m.params.args.map(a => a.value ?? a.description).join(' '));
});
const cdp = (method, params = {}) => new Promise(ok => { const id = ++seq; waiting.set(id, ok); ws.send(JSON.stringify({ id, method, params })); });
async function js(expr) {
  const r = await cdp('Runtime.evaluate', { expression: `(async () => { ${expr} })()`, awaitPromise: true, returnByValue: true, userGesture: true });
  if (!r.result) throw new Error('the browser refused: ' + JSON.stringify(r.error) + ' for ' + expr.slice(0, 120));
  if (r.result.exceptionDetails) throw new Error('in the page: ' + (r.result.exceptionDetails.exception?.description || r.result.exceptionDetails.text));
  return r.result.result.value;
}
const sleep = ms => new Promise(ok => setTimeout(ok, ms));
async function until(expr, ms = 20000, what = expr) {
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
await cdp('Page.addScriptToEvaluateOnNewDocument', { source: `try {
  if (localStorage.getItem('sd_outside_urls') === null) localStorage.setItem('sd_outside_urls', '{}');
  if (localStorage.getItem('sd_headlines_url') === null) localStorage.setItem('sd_headlines_url', 'none');
} catch (e) {}` });
const load = async (extra = '') => {
  await cdp('Page.navigate', { url: base + extra });
  await until(`typeof st !== 'undefined' && (st.strips || []).length > 0 && !!window.spacedubViz`, 25000, 'the page and its engine');
};
// Drawn in software, so at the lowest tier: the clock is read off the
// frames, and a frame that takes seconds says nothing about the clock.
const TIER = '?viztier=0';
const V = 'window.spacedubViz', E = V + '.engine';
const state = () => js(`const e = ${E}; if (!e) return null; const f = e.fs; return { webgl: e.webgl, world: e.world, tier: e.tier, ms: e.frameMs, ready: e.ready, valid: f.valid, playing: f.playing, ms1: e.frameMs, barF: (() => { const c = ${V}.now(); return c && e.director.score() ? e.director.stepAt(c.rel) / 16 : f.barF; })(), bars: f.bars, bpm: f.bpm, standby: f.standby, bar: (st.band || {}).bar, on: (st.band || {}).playing, info: e.info(), tracks: ${V}.tracks.length };`);

try {
  const wasm = await (async () => { await cdp('Emulation.setDeviceMetricsOverride', { width: 1600, height: 900, deviceScaleFactor: 1, mobile: false }); await load(TIER); return js(`return !!window.SD;`); })();
  console.log(`      ${wasm ? 'the browser engine' : 'the panel (SuperCollider)'} at ${base}`);
  check(errors.length === 0, 'the page loads without an error', errors.join(' | '));

  // ---- the button, at the very top ----
  const where = id => js(`const b = document.getElementById('${id}'); if (!b) return null; const r = b.getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height, shown: r.width > 0 && r.height > 0 };`);
  await js(`spacedubBoard(true); return true;`);
  let b = await where('bdVizOpen');
  check(b && b.shown && b.y < 90, 'the board has VIZ at its top, on a desktop', b ? `at ${Math.round(b.x)}, ${Math.round(b.y)}` : 'no button');
  await shot('button-desktop');
  await js(`spacedubBoard(false); return true;`);
  b = await where('vizOpen');
  check(b && b.shown && b.y < 80, 'the classic page has VIZ in its header', b ? `at ${Math.round(b.x)}, ${Math.round(b.y)}` : 'no button');
  await js(`spacedubBoard(true); return true;`);

  // ---- open ----
  check(!(await js(`return !!document.querySelector('canvas') && !!document.getElementById('vizRoot');`)), 'closed, there is no layer');
  await js(`document.getElementById('bdVizOpen').click(); return true;`);
  await until(`${E} && ${E}.ready`, 30000, 'the visualizer to open');
  let s = await state();
  check(s.webgl, 'it opens with WebGL', `${s.world}, ${s.tier}, ${s.info.w}x${s.info.h}`);
  await sleep(1200);
  await shot('standby');
  check(!(await js(`return (st.band || {}).playing;`)) || process.env.NOSTART === '1', 'opening it started no sound');

  // ---- playing: the clock, the score ----
  if (process.env.NOSTART !== '1') await js(`document.getElementById('vizPlay').click(); return true;`);
  await until(`(st.band || {}).playing`, 20000, 'the band to play');
  await until(`${E}.fs.valid && ${E}.fs.playing`, 20000, 'a score and a clock');
  await sleep(2500);
  s = await state();
  const sc = await js(`const t = ${V}.tracks.find(t => t.score); const c = t && t.score; return c ? { bars: c.bars, bpm: c.bpm, gestures: c.gestures.length, builds: c.builds.length, blocks: c.blocks.length, bytes: JSON.stringify(c).length } : null;`);
  check(!!sc && sc.bars > 0 && sc.blocks > 0, 'the engine gave its score', sc ? `${sc.bars} bars at ${sc.bpm}, ${sc.gestures} gestures, ${sc.builds} builds, ${sc.bytes} bytes` : 'none');
  check(Math.abs(s.barF - s.bar) < 1.6, 'the picture is at the bar the engine is at', `bar ${s.barF.toFixed(2)} against the engine's ${s.bar}`);
  const STEP = `(() => { const c = ${V}.now(); return ${E}.director.stepAt(c.rel); })()`;
  const a0 = await js(`return ${STEP};`); await sleep(2000); const a1 = await js(`return ${STEP};`);
  const want = 2 / (15 / s.bpm);
  check(Math.abs((a1 - a0) - want) < want * 0.25 + 1, 'and moves at the tempo', `${(a1 - a0).toFixed(1)} steps in two seconds, ${want.toFixed(1)} expected`);
  await shot('playing-a');
  const p0 = (await cdp('Page.captureScreenshot', { format: 'png' })).result.data; await sleep(1500);
  const p1 = (await cdp('Page.captureScreenshot', { format: 'png' })).result.data;
  check(p0 !== p1, 'the picture changes from one moment to the next', `about ${s.ms.toFixed(0)} ms a frame here, in software`);

  // ---- another preset: its world, its colours ----
  await js(`send({ cmd: 'preset_load', name: 'techno' }); return true;`);
  await until(`(st.preset || {}).name === 'techno'`, 10000, 'the preset');
  await until(`${E}.world === 'optical_desk' && ${E}.ready`, 15000, 'the Optical Desk for the new preset');
  await until(`${E}.fs.valid && ${E}.fs.playing`, 20000, 'the new track');
  await sleep(2500);
  s = await state();
  const fl = await js(`return ${E}.stats();`);
  check(s.world === 'optical_desk' && !!fl.plate && !!fl.mood && fl.plateBakes >= 1, 'every preset is the Optical Desk: a plate and a mood are dealt for it', `${fl.plate}, ${fl.mood}`);
  await js(`document.getElementById('vizShift').click(); return true;`);
  await sleep(1500);
  const fl2 = await js(`return ${E}.stats();`);
  check(fl2.mood !== fl.mood || fl2.plate !== fl.plate || await js(`return ${E}.knobs.shift === 1;`), 'SHIFT asks for another mood and plate', `${fl2.plate}, ${fl2.mood}`);
  check(Math.abs(s.barF - s.bar) < 1.6, 'and the picture is on the new track', `bar ${s.barF.toFixed(2)} against ${s.bar}`);
  if (Math.abs(s.barF - s.bar) >= 1.6) console.log('      ' + JSON.stringify(await js(`const c = ${V}.now(), sc = ${E}.director.score(); return { now: c, shown: sc && { s: sc.s, rev: sc.rev, bpm: sc.bpm, bars: sc.bars }, band: st.band, tracks: ${V}.tracks.map(t => ({ rev: t.rev, score: !!t.score, bpm: t.score && t.score.bpm, off: t.off })) };`)));
  await shot('techno');
  // ---- drawn once, at the pixels it is shown at ----
  const ts = await js(`return ${E}.stats();`);
  check(ts.drawn_at[0] <= ts.out[0] && ts.drawn_at[0] >= 0.5 * ts.out[0] - 8 && ts.field && ts.looks[0] === 'Clear', 'it is drawn at the pixels it is shown at (or a part of them, when frames are late), with no look laid on it', `${ts.drawn_at.join('x')} of ${ts.out.join('x')}, canvas ${ts.field.join('x')}, ${ts.calls} draws`);
  // ---- the bar: what is needed and no more ----
  const barS = await js(`const k = ${E}.knobs; return { ids: [...document.querySelectorAll('#vizBar button, #vizBar select, #vizBar input')].map(b => b.id || b.textContent.trim() || b.getAttribute('aria-label')), soft: k.soft, motion: k.motion, detail: k.detail, pin: k.pin, spark: k.spark };`);
  check(/^BOARD vizShift vizLabBtn vizPlay( \u26F6)?$/.test(barS.ids.join(' ')), 'the bar has the way back, SHIFT, LAB, play and full screen, and nothing else', barS.ids.join(', '));
  check(barS.soft === 0 && barS.motion === 1.3 && barS.detail === 1.3 && barS.pin === false && barS.spark === 'off', 'the three dials that left it rest where he had them: soft all the way down, motion and detail near the top', `soft ${barS.soft}, motion ${barS.motion}, detail ${barS.detail}`);
  await shot('bar');
  // ---- the Optical Desk and its Lab: the drawer opens on the picture, a dial reaches the engine and is kept ----
  await js(`document.getElementById('vizLabBtn').click(); return true;`);
  await until(`${V}.lab && ${V}.lab.isOpen && !!document.getElementById('vizLab_hatMode')`, 15000, 'the Lab\'s drawer');
  await sleep(700);
  await js(`const s = document.getElementById('vizLab_hatMode'); s.value = 'glass'; s.onchange(); const r = document.getElementById('vizLab_bloomAmt'); r.value = '0.5'; r.oninput(); return true;`);
  // (The readout is written a few times a second: until it says so, and not for half a second. "Stepped glass", the hats' style by name: a school and a surface have glass in their names too.)
  await until(`/Stepped glass/i.test(document.querySelector('#vizLab .st').textContent) && localStorage.getItem('sd_viz_lab_v3') === '{"bloomAmt":0.5,"hatMode":"glass"}'`, 8000, 'the readout to say glass');
  const labS = await js(`const L = ${E}.getLab(), t = ${E}.telemetry(); return { mode: L.hatMode, bloom: L.bloomAmt, kept: localStorage.getItem('sd_viz_lab_v3'), hud: document.querySelector('#vizLab .st').textContent, pressed: document.getElementById('vizLabBtn').getAttribute('aria-pressed'), tel: t && t.hatMode, spark: ${E}.knobs.spark };`);
  check(labS.mode === 'glass' && labS.bloom === 0.5 && labS.kept === '{"bloomAmt":0.5,"hatMode":"glass"}' && labS.pressed === 'true' && labS.tel === 'glass' && /Stepped glass/i.test(labS.hud) && labS.spark === 'off',
    'the Optical Desk has its Lab: a dial moved is in the engine and is kept, the readout says what is up, and nothing floats over the picture unless chosen', `${labS.kept}; "${(labS.hud.split('\n')[3] || '').trim()}"`);
  await shot('desk-lab');
  await js(`[...document.querySelectorAll('#vizLab .lh button')].find(b => b.textContent === 'Reset').click(); return true;`);
  await sleep(400);
  check(await js(`return ${E}.getLab().hatMode === 'mercury' && localStorage.getItem('sd_viz_lab_v3') === '{}';`), 'and Reset puts it all back');
  await js(`document.getElementById('vizLabBtn').click(); return true;`);
  check(await js(`return !${V}.lab.isOpen && getComputedStyle(document.getElementById('vizLab')).display === 'none';`), 'LAB again puts the drawer away');

  // ---- shut ----
  await js(`window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })); return true;`);
  await sleep(300);
  check(await js(`return !document.getElementById('vizRoot') && !${E} && !document.querySelector('canvas[data-engine]');`), 'Esc shuts it and leaves no layer');
  check(await js(`return !!(st.band || {}).playing;`), 'and the band plays on');
  // Open and shut quickly, several times: nothing late turns up after.
  for (let i = 0; i < 4; i++) { await js(`${V}.open(); return true;`); await sleep(i * 60); await js(`${V}.close(); return true;`); }
  await sleep(1500);
  check(await js(`return !document.getElementById('vizRoot') && !${E};`), 'opened and shut four times quickly, nothing is left');

  // ---- without WebGL ----
  await load('?vizfallback=1&viz');
  await until(`${E} && ${E}.ready`, 20000, 'the plain picture');
  s = await state();
  check(!s.webgl, 'without WebGL it draws the plain picture, and throws nothing');
  await js(`${V}.close(); return true;`);

  // ---- a phone: the picture is the home page ----
  if (process.env.NOSTART !== '1') await js(`if ((st.band || {}).playing) document.getElementById('show').click(); return true;`);
  await cdp('Emulation.setDeviceMetricsOverride', { width: 390, height: 844, deviceScaleFactor: 2, mobile: true });
  await load(TIER);
  await until(`${V}.isOpen && document.getElementById('vizBar')`, 8000, 'the visualizer up with the page on a phone');
  check(true, 'on a phone the page opens on the visualizer');
  const shown = `(id => { const e = document.getElementById(id); return !!e && getComputedStyle(e).display !== 'none'; })`;
  let bar = await js(`return { shift: ${shown}('vizShift'), lab: ${shown}('vizLabBtn'), back: [...document.querySelectorAll('#vizBar button')].some(b => b.textContent === 'BOARD'), play: ${shown}('vizPlay') };`);
  check(!bar.shift && !bar.lab && bar.back && bar.play, 'its bar there has BOARD and play, and neither SHIFT nor LAB', JSON.stringify(bar));
  await js(`${V}.openLab(); return true;`);
  await sleep(300);
  check(await js(`return !${shown}('vizLab');`), 'and the Lab does not open there when asked');
  if (wasm) {
    // The first visit: a sound is asked for by its genre, and a station plays between two of its presets.
    await until(`document.querySelectorAll('#vizFirst button').length >= 8`, 8000, 'the first visit\'s question');
    const asked = await js(`return { titles: [...document.querySelectorAll('#vizFirst button')].map(b => b.textContent), genres: GENRES.map(g => g[0]), playing: !!(st.band || {}).playing };`);
    check(asked.titles.join('|') === asked.genres.join('|') && !asked.playing, 'the first visit asks for a genre, every one of the list and no preset, before anything plays', asked.titles.join(', '));
    await shot('phone-first');
    await js(`[...document.querySelectorAll('#vizFirst button')].find(b => b.textContent === 'Techno').click(); return true;`);
    await until(`(st.station || {}).on && (st.band || {}).playing`, 10000, 'the station on and the band playing');
    const stn = await js(`const s = st.station, names = GENRES.find(g => g[0] === 'Techno')[1]; return { day: s.day, night: s.night, period: s.period, inGenre: names.includes(s.day) && names.includes(s.night), box: !!document.getElementById('vizFirst'), kept: localStorage.getItem('sd_first_genre') };`);
    check(stn.inGenre && stn.day !== stn.night && stn.period === 1200 && !stn.box && stn.kept === 'Techno', 'a genre chosen starts a station between two of its presets, a turn every twenty minutes, and the question goes', JSON.stringify(stn));
  } else {
    await sleep(800);
    check(await js(`return !document.getElementById('vizFirst');`), 'the panel asks nothing on a first visit');
    if (process.env.NOSTART !== '1') await js(`if (!(st.band || {}).playing) document.getElementById('show').click(); return true;`);
  }
  await until(`${E} && ${E}.ready`, 30000, 'the visualizer on a phone');
  await until(`${E}.fs.valid`, 20000, 'its score');
  await sleep(2500);
  s = await state();
  check(s.webgl && s.info.w * s.info.h <= 2.3e6, 'it draws there, within the lowest tier\'s pixels', `${s.info.w}x${s.info.h}, ${s.tier}`);
  await shot('phone');
  // BOARD is the way to the rest, and VIZ the way back.
  await js(`[...document.querySelectorAll('#vizBar button')].find(b => b.textContent === 'BOARD').click(); return true;`);
  await sleep(300);
  await js(`spacedubBoard(true); return true;`);
  await sleep(400);
  b = await where('bdVizOpen');
  check(!(await js(`return ${V}.isOpen;`)) && b && b.shown && b.y < 70 && b.x + b.w <= 390, 'BOARD goes to the board, which has VIZ in its top row', b ? `at ${Math.round(b.x)}, ${Math.round(b.y)}, ${Math.round(b.w)} wide` : 'no button');
  await shot('button-phone');
  if (process.env.NOSTART !== '1') await js(`if ((st.band || {}).playing) document.getElementById('show').click(); return true;`);
  if (wasm) {
    // The next visit: the picture again, and no question.
    await load(TIER);
    await until(`${V}.isOpen && document.getElementById('vizBar')`, 8000, 'the visualizer up on the next visit');
    await sleep(1500);
    check(await js(`return !document.getElementById('vizFirst') && !!(st.station || {}).on;`), 'the next visit opens on the picture with the station as it was, and asks nothing');
    await js(`${V}.close(); return true;`);
  }
  // A wide window opens as it did.
  await cdp('Emulation.setDeviceMetricsOverride', { width: 1600, height: 900, deviceScaleFactor: 1, mobile: false });
  await load(TIER);
  await sleep(800);
  check(await js(`return !${V}.isOpen && !document.getElementById('vizFirst');`), 'a wide window opens on the board as before, with no question');
  if (process.env.NOSTART !== '1') await js(`if ((st.band || {}).playing) document.getElementById('show').click(); return true;`);
  check(errors.length === 0, 'no error in the page from start to end', errors.slice(0, 4).join(' | '));
} catch (e) {
  console.log('FAIL  ' + e.message);
  if (errors.length) console.log('      ' + errors.slice(0, 5).join(' | '));
  failed++;
  try { await shot('failed'); } catch (x) {}
}
ws.close(); chrome.kill(); if (server) server.close();
try { fs.rmSync(profile, { recursive: true, force: true }); } catch (e) {}
console.log(failed ? `${failed} failed` : 'all passed');
process.exit(failed ? 1 : 0);
