// The kick in the picture against the kick in the sound, on the real
// page, without ears and without speakers, against either engine.
//
//   web/build-web.sh && node web/test/viz-kick.mjs              the browser engine (web/dist)
//   VIZ_URL=http://127.0.0.1:8470/ node web/test/viz-kick.mjs   the dev panel (SuperCollider's dev engine)
//   PRESETS="dubstep,dub plate" SECS=40                         which, and for how long each
//   WHERE=1                                                    the bars the second share fell in
//
// Eli, 2027-01-01: "sometimes when the kick stops i still see the ring
// and vice versa". The score had the drums as written; it has them as
// played now (`drums`, VISUALIZER_SPEC.md 11.1). This plays each preset
// with the visualizer open and reads, twenty-five times a second, the
// kick strip's meter as the director follows it and the kicks the
// director has from the score, and says two shares:
//   - of the score's kicks, those with no kick heard on the strip in the
//     third of a second after;
//   - of the times the strip comes up (a kick heard), those with no kick
//     of the score's near;
// A kick of the score's is one the plan has playing (not out of its
// block), in a build too. The meters come ten times a second and the
// director follows them, so a kick heard is told coarsely: fewer are
// counted than are played.
// Before `drums` a script that is lost had, on dubstep, the ring with
// no kick sounding 12% of the time, and on dub plate the kick sounding
// through 60% of the frames with no event (measured another way than
// here). It prints and judges nothing: the numbers are for reading.
//
// Headless Chrome with its sound switched off, as web/test/viz.mjs.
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
  await until(`typeof st !== 'undefined' && (st.strips || []).length > 0 && window.spacedubViz`, 25000, 'the page and its engine');
};
// Drawn in software, so at the lowest tier: the clock is read off the
// frames, and a frame that takes seconds says nothing about the clock.
const TIER = '?viztier=0';
const V = 'window.spacedubViz', E = V + '.engine';

try {
  await cdp('Emulation.setDeviceMetricsOverride', { width: 960, height: 540, deviceScaleFactor: 1, mobile: false });
  await load(TIER);
  const wasm = await js(`return !!window.SD;`);
  console.log(`${wasm ? 'the browser engine' : 'the panel (SuperCollider)'} at ${base}`);
  await js(`${V}.open(); return true;`);
  await until(`${E} && ${E}.ready`, 30000, 'the visualizer to open');
  const secs = +(process.env.SECS || 40);
  for (const preset of (process.env.PRESETS || 'dubstep,dub plate').split(',')) {
    await js(`send({ cmd: 'preset_load', name: ${JSON.stringify(preset)} }); return true;`);
    await until(`(st.preset || {}).name === ${JSON.stringify(preset)}`, 10000, 'the preset ' + preset);
    if (!(await js(`return (st.band || {}).playing;`))) await js(`document.getElementById('vizPlay').click(); return true;`);
    await until(`(st.band || {}).playing`, 20000, 'the band to play');
    await until(`${E}.fs.valid && ${E}.fs.playing && ${E}.fs.live.fresh > 0.5`, 30000, 'a score, a clock and meters');
    await sleep(3000);
    const rows = await js(`const e = ${E}, out = [], t0 = performance.now();
      await new Promise(ok => { const iv = setInterval(() => {
        const f = e.fs; let age = 9, n = 0;
        for (const ev of f.events) if (ev.live && ev.voice === 0 && ev.p > 0.04) { n++; if (ev.age < age) age = ev.age; }
        out.push([(performance.now() - t0) / 1000, f.live.strip.kick, age, f.barF, f.live.fresh, f.off & 2 ? 1 : 0]);
        if (performance.now() - t0 > ${secs * 1000}) { clearInterval(iv); ok(); } }, 40); });
      return { rows: out, drums: !!(e.director.score() || {}).drums };`);
    const R = rows.rows.filter(r => r[4] > 0.5);
    // A kick of the score's: the moment its age is the youngest it has been.
    let kicks = 0, silent = 0, rises = 0, unscored = 0, lastRise = -9; const rose = {};
    for (let i = 1; i < R.length; i++) {
      if (R[i][2] < R[i - 1][2] - 0.05 && R[i][2] < 0.2) {
        kicks++;
        let top = 0;
        for (let j = i; j < R.length && R[j][0] - R[i][0] <= 0.35; j++) top = Math.max(top, R[j][1]);
        if (top < 0.12) silent++;
      }
      // (A kick heard: the strip coming up by a sixth within a tenth of a second. A tail is not one.)
      if (i >= 2 && R[i][1] - R[i - 2][1] > 0.16 && R[i][0] - lastRise > 0.25) {
        rises++; lastRise = R[i][0];
        let young = 9;
        for (let j = Math.max(0, i - 8); j < R.length && R[j][0] - R[i][0] <= 0.2; j++) young = Math.min(young, R[j][2]);
        if (young > 0.45) { unscored++; rose[Math.floor(R[i][3])] = (rose[Math.floor(R[i][3])] || 0) + 1; }
      }
    }
    // (WHERE=1: the bars those moments fell in, and how many in each.)
    if (process.env.WHERE) console.log('      ' + Object.keys(rose).map(b => b + ':' + rose[b]).join(' '));
    console.log(`${preset}: bars ${R.length ? R[0][3].toFixed(1) : '-'} to ${R.length ? R[R.length - 1][3].toFixed(1) : '-'}, the score ${rows.drums ? 'has' : 'has NOT'} the drums as played; `
      + `${kicks} kicks of the score's, ${silent} with no kick heard (${kicks ? Math.round(100 * silent / kicks) : 0}%); `
      + `${rises} times the strip came up, ${unscored} with no kick of the score's (${rises ? Math.round(100 * unscored / rises) : 0}%)`);
  }
  await js(`if ((st.band || {}).playing) document.getElementById('show').click(); return true;`);
  if (errors.length) console.log('errors in the page: ' + errors.slice(0, 4).join(' | '));
} catch (e) {
  console.log('FAILED  ' + e.message);
  if (errors.length) console.log('      ' + errors.slice(0, 5).join(' | '));
}
ws.close(); chrome.kill(); if (server) server.close();
try { fs.rmSync(profile, { recursive: true, force: true }); } catch (e) {}
process.exit(0);
