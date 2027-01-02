// The whole page in a real browser, without ears and without speakers.
//
//   web/build-web.sh && node web/test/browser.mjs
//
// It serves web/dist on this machine only, starts headless Chrome with
// its sound output switched off (--disable-audio-output and --mute-audio:
// the engine runs, nothing reaches a device), and drives the page through
// the DevTools protocol: load, Start, presets, the station, a visitor, a
// Mark, a recording from Chrome's fake microphone, a tape, headlines,
// a reload with the network down.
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
if (!fs.existsSync(path.join(dist, 'spacedub.wasm'))) { console.error('build first: web/build-web.sh'); process.exit(2); }
const chromeBin = process.env.CHROME || ['google-chrome', 'chromium', 'chromium-browser'].find(b => {
  return (process.env.PATH || '').split(':').some(d => fs.existsSync(path.join(d, b)));
});
if (!chromeBin) { console.error('no Chrome found: set CHROME'); process.exit(2); }

// ---- a server for the folder, on this machine only ----
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.json': 'application/json', '.wasm': 'application/wasm', '.png': 'image/png' };
const server = http.createServer((req, res) => {
  let p = decodeURIComponent(new URL(req.url, 'http://x').pathname);
  if (p.endsWith('/')) p += 'index.html';
  const f = path.join(dist, path.normalize(p));
  if (!f.startsWith(dist) || !fs.existsSync(f)) { res.writeHead(404); return res.end(); }
  res.writeHead(200, { 'Content-Type': TYPES[path.extname(f)] || 'application/octet-stream', 'Cache-Control': 'no-store' });
  fs.createReadStream(f).pipe(res);
});
await new Promise(ok => server.listen(0, '127.0.0.1', ok));
// SPACEDUB_URL tests a deployed copy instead of web/dist.
const base = process.env.SPACEDUB_URL || `http://127.0.0.1:${server.address().port}/`;

// ---- Chrome ----
const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'spacedub-chrome-'));
const chrome = spawn(chromeBin, [
  '--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`,
  // Nothing may sound: the engine runs into a sink that goes nowhere.
  '--disable-audio-output', '--mute-audio',
  '--autoplay-policy=no-user-gesture-required',
  '--use-fake-device-for-media-stream', '--use-fake-ui-for-media-stream',
  '--no-first-run', '--no-default-browser-check', '--disable-gpu', 'about:blank',
], { stdio: ['ignore', 'ignore', 'pipe'] });
let wsUrl = '';
await new Promise((ok, no) => {
  const t = setTimeout(() => no(new Error('Chrome did not start')), 20000);
  chrome.stderr.on('data', d => {
    const m = String(d).match(/DevTools listening on (ws:\/\/\S+)/);
    if (m) { wsUrl = m[1]; clearTimeout(t); ok(); }
  });
});
const port = new URL(wsUrl).port;
const targets = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
const page = targets.find(t => t.type === 'page');
const ws = new WebSocket(page.webSocketDebuggerUrl);
await new Promise(ok => ws.addEventListener('open', ok));
let seq = 0;
const waiting = new Map(), errors = [];
ws.addEventListener('message', e => {
  const m = JSON.parse(e.data);
  if (m.id && waiting.has(m.id)) { waiting.get(m.id)(m); waiting.delete(m.id); }
  else if (m.method === 'Runtime.exceptionThrown') errors.push('exception: ' + (m.params.exceptionDetails.exception?.description || m.params.exceptionDetails.text));
  else if (m.method === 'Runtime.consoleAPICalled' && m.params.type === 'error') errors.push('console.error: ' + m.params.args.map(a => a.value ?? a.description).join(' '));
  else if (m.method === 'Log.entryAdded' && m.params.entry.level === 'error') errors.push('log: ' + m.params.entry.text + ' ' + (m.params.entry.url || ''));
});
const cdp = (method, params = {}) => new Promise(ok => { const id = ++seq; waiting.set(id, ok); ws.send(JSON.stringify({ id, method, params })); });
// Run an expression in the page, as if a hand had asked for it.
async function js(expr) {
  const r = await cdp('Runtime.evaluate', { expression: `(async () => { ${expr} })()`, awaitPromise: true, returnByValue: true, userGesture: true });
  if (r.result.exceptionDetails) throw new Error('in the page: ' + (r.result.exceptionDetails.exception?.description || r.result.exceptionDetails.text));
  return r.result.result.value;
}
const sleep = ms => new Promise(ok => setTimeout(ok, ms));
async function until(expr, ms = 15000, what = expr) {
  const t0 = Date.now();
  for (;;) {
    const v = await js(`return (${expr});`);
    if (v) return v;
    if (Date.now() - t0 > ms) throw new Error('timed out waiting for: ' + what);
    await sleep(150);
  }
}
await cdp('Runtime.enable'); await cdp('Log.enable'); await cdp('Page.enable'); await cdp('Network.enable');
// The page reads Eli's public daily file unless told otherwise. A test
// asks nothing of the network: both addresses start out empty here.
await cdp('Page.addScriptToEvaluateOnNewDocument', { source: `try {
  if (localStorage.getItem('sd_outside_urls') === null) localStorage.setItem('sd_outside_urls', '{}');
  if (localStorage.getItem('sd_headlines_url') === null) localStorage.setItem('sd_headlines_url', 'none');
} catch (e) {}` });

let failed = 0;
const check = (ok, what, detail = '') => { console.log((ok ? 'ok    ' : 'FAIL  ') + what + (detail ? ': ' + detail : '')); if (!ok) failed++; };
// The loudest the output has been since the last call, from the meters.
const PEAK = `(() => { const v = window.__peak || 0; window.__peak = 0; return v; })()`;
const load = async () => {
  await cdp('Page.navigate', { url: base });
  await until(`window.SD && SD.st.engine_alive && SD.st.strips.length > 0`, 20000, 'the engine to load');
  // Listen to the meters beside the page.
  await js(`window.__peak = 0; SD.on('meter', v => { window.__peak = Math.max(window.__peak, v[0]); }); return true;`);
};

// A desktop's window: headless Chrome's own is small enough to be taken
// for a phone, and the board would be its list.
const DESK = { width: 1600, height: 900, deviceScaleFactor: 1, mobile: false };
try {
  await cdp('Emulation.setDeviceMetricsOverride', DESK);
  await load();
  check(errors.length === 0, 'the page loads without an error', errors.join(' | '));
  check(await js(`return document.getElementById('board').classList.contains('open');`), 'the board is up from the load: it is the one view');
  const info = await js(`return { strips: SD.st.strips.length, params: Object.keys(SD.st.spec).length, presets: SD.st.presets, preset: SD.st.preset.name, sr: SD.st.audio.sr, state: SD.st.audio.state };`);
  check(info.strips === 26 && info.params > 250, 'the desk is laid out', `${info.strips} strips, ${info.params} controls`);
  check(info.presets.length >= 10 && info.preset === 'e1', 'the presets came with the page', `${info.presets.length}, "${info.preset}" loaded`);
  check(await js(`return document.getElementById('kStrips').children.length === 26 && document.getElementById('pList').children.length >= 10;`), 'the page built its controls');
  // The board (panel/static/board.js): the same controls as a desk, over the page.
  const brd = await js(`spacedubBoard(true); const q = s => document.querySelectorAll('#board ' + s).length; const say = [...document.querySelectorAll('#board .bd-push label')].filter(l => l.textContent === 'Say one now').length === 2; const r = [q('.bd-strip'), q('.bd-mod'), q('.bd-k'), q('.bd-pre'), say, q('.bd-style'), q('.bd-style.lit')]; spacedubBoard(false); return r;`);
  check(brd[0] === 26 && brd[1] >= 15 && brd[2] > 350 && brd[3] >= 10 && brd[4], 'the board shows every strip and dial', `${brd[0]} strips, ${brd[1]} modules, ${brd[2]} knobs and lamps, ${brd[3]} presets`);
  // The bass's styles are keys in a module of their own, and pressing one sets the style.
  const sty = await js(`spacedubBoard(true); const k = [...document.querySelectorAll('#board .bd-style')]; const was = SD.st.desk.feel_bass; k[16].click(); await new Promise(r => setTimeout(r, 500)); const r = [SD.st.desk.feel_bass, k.filter(b => b.classList.contains('lit')).map(b => b.textContent)]; P('feel_bass', was); spacedubBoard(false); return r;`);
  check(brd[5] >= 21 && brd[6] === 1 && sty[0] === 16 && sty[1].join() === 'Wobble', 'the board has a key for every bass style', `${brd[5]} keys; a press of the seventeenth plays "${sty[1].join()}"`);
  // The board's closer look, its search and its keys.
  const look = await js(`spacedubBoard(true); const q = s => document.querySelectorAll('#board ' + s), key = k => window.dispatchEvent(new KeyboardEvent('keydown', { key: k })), wait = ms => new Promise(r => setTimeout(r, ms));
    const h = [...q('.bd-mod h4')].find(e => e.textContent === 'Drums & groove'); h.click();
    const cells = q('.bd-focus.on .bd-fc').length, vals = [...q('.bd-focus.on .bd-fc em')].filter(e => e.textContent).length; key('ArrowRight'); const next = q('.bd-focus.on h3')[0].textContent; key('Escape');
    q('.bd-sname')[3].click(); const strip = [q('.bd-focus.on h3')[0].textContent, q('.bd-focus.on .bd-fc').length, q('.bd-focus.on .bd-fader').length]; key('Escape');
    const shut = q('.bd-focus.on').length;
    key('/'); const inp = q('.bd-find input')[0]; inp.value = 'spring'; inp.dispatchEvent(new Event('input')); const hits = q('.hit').length, dim = q('.bd-k:not(.hit)').length; inp.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }));
    const was = SD.st.desk.cond_auto; key('c'); await wait(300); const off = SD.st.desk.cond_auto; key('c'); await wait(300);
    const ring = q('.bd-mod .bd-ring')[12]; ring.dispatchEvent(new MouseEvent('mouseenter')); const k = [...q('.bd-tip em')][0], v0 = k.textContent; key('ArrowUp'); await wait(200); const v1 = k.textContent; key('ArrowDown'); ring.dispatchEvent(new MouseEvent('mouseleave'));
    key('?'); const help = q('.bd-help.on kbd').length; key('Escape'); const still = document.getElementById('board').classList.contains('open');
    spacedubBoard(false); return { cells, vals, next, strip, shut, hits, dim, cond: [was, off, SD.st.desk.cond_auto], nudge: v0 !== v1, help, still };`);
  check(look.cells >= 20 && look.vals === look.cells && look.next === 'The break' && look.strip[0] === 'Kick' && look.strip[1] === 4 && look.strip[2] === 1 && look.shut === 0,
    'the board looks closer at a module and at a strip, with every value', JSON.stringify(look));
  check(look.hits >= 26 && look.dim > 300 && look.cond[0] === 1 && look.cond[1] === 0 && look.cond[2] === 1 && look.nudge && look.help >= 15 && look.still,
    'the board finds controls by name, and its keys work (C, the arrows, ?, Esc)', JSON.stringify(look));
  // The board is the one view: up from the load, a list on a phone's
  // screen, and the page's own parts in a sheet.
  await cdp('Emulation.setDeviceMetricsOverride', { width: 390, height: 844, deviceScaleFactor: 2, mobile: true });
  await sleep(600);
  const ph = await js(`spacedubBoard(true); const q = s => document.querySelectorAll('#board ' + s), wait = ms => new Promise(r => setTimeout(r, ms));
    const phone = document.getElementById('board').classList.contains('phone'), rows = q('.bd-hrow').length, tiles = q('.bd-tile').length;
    [...q('.bd-hrow')].find(r => r.firstChild.textContent === 'Bass').click(); const cells = q('.bd-focus.on .bd-fc').length, full = q('.bd-focus.on')[0].getBoundingClientRect().width >= 389; q('.bd-focus.on .bd-fx')[0].click();
    q('.bd-tile')[3].click(); const strip = q('.bd-focus.on h3')[0].textContent; q('.bd-focus.on .bd-fx')[0].click();
    [...q('.bd-hrow')].find(r => r.firstChild.textContent === 'Listen').click(); const held = q('.bd-sheet.on #listen').length; q('.bd-sheet.on .bd-fx')[0].click(); await wait(100);
    const back = document.getElementById('listen').parentNode === document.body && !q('.bd-sheet.on').length;
    // The station has a row and a sheet of its own; Calibrate has no row, and is a line at the bottom of Listen.
    const names = [...q('.bd-home .bd-hrow')].map(r => r.firstChild.textContent), calRow = names.includes('Calibrate');
    [...q('.bd-hrow')].find(r => r.firstChild.textContent === 'Station').click(); const stn = q('.bd-sheet.on #station #stBtn').length, inListen = q('#listen #stBtn').length; q('.bd-sheet.on .bd-fx')[0].click(); await wait(100);
    [...q('.bd-hrow')].find(r => r.firstChild.textContent === 'Listen').click(); [...q('.bd-sheet.on .bd-hrow')].find(r => r.firstChild.textContent === 'Calibrate').click(); const cal = q('.bd-sheet.on #cal').length; q('.bd-sheet.on .bd-fx')[0].click(); await wait(100);
    return { phone, rows, tiles, cells, full, strip, held, back, calRow, stn, inListen, cal };`);
  await cdp('Emulation.setDeviceMetricsOverride', DESK);
  await sleep(600);
  const desk = await js(`const r = !document.getElementById('board').classList.contains('phone') && document.querySelectorAll('#board .bd-strip').length; spacedubBoard(false); return r;`);
  check(ph.phone && ph.rows >= 20 && ph.tiles === 26 && ph.cells >= 15 && ph.full && ph.strip === 'Kick' && ph.held === 1 && ph.back && !ph.calRow && ph.stn === 1 && ph.inListen === 0 && ph.cal === 1 && desk === 26,
    'on a phone the board is a list that opens full screen, the page\'s parts come in a sheet, and a wide window gets the desk back', JSON.stringify(ph));
  // The kinds of the dials: marked on the page and on the board, and inside
  // a group the timetable's come first, then the riddim's, then sound.
  const kd = await js(`spacedubBoard(true); const n = s => document.querySelectorAll(s).length;
    const ord = id => [...document.getElementById(id).children].map(c => +c.dataset.kind);
    const sorted = a => a.every((k, i) => !i || a[i - 1] >= k);
    const r = [n('.dial.k2'), n('.dial.k1'), n('#board .bd-k.k2'), n('#board .bd-k.k1'), sorted(ord('dForm')) && sorted(ord('dBass')) && sorted(ord('dBreak')), ord('dForm').slice(0, 5).join(''),
      ['x_phase_hat', 'x_cloud', 'x_ring', 'echo.head2'].every(k => !SD.st.kinds[k]), n('#board .bd-bpm'), document.getElementById('dTone').querySelectorAll('.k1, .k2').length];
    spacedubBoard(false); return r;`);
  // (Eleven of the timetable's: the six, and the five of the mix between tracks, 2027-01-01.)
  check(kd[0] === 11 && kd[1] >= 40 && kd[2] >= 6 && kd[3] >= 40 && kd[4] && kd[5] === '22222' && kd[6] && kd[7] === 1 && kd[8] === 0, 'the dials are marked by kind and put in that order, on the page and on the board', JSON.stringify(kd));
  const gl = await js(`return [document.querySelectorAll('#pList h3').length, [...document.querySelectorAll('#pList button, #stDay option')].some(b => b.textContent === 'e1'), document.getElementById('pNow').textContent];`);
  // (The board's bass key above was a hand on a dial: the preset has changes since.)
  check(gl[0] >= 7 && !gl[1] && gl[2].startsWith('Preset: the starting tuning'), 'the presets are under genres, and the starting tuning is in no list', JSON.stringify(gl));

  // START
  await js(`document.getElementById('show').click(); return true;`);
  await until(`SD.st.audio.state === 'running'`, 8000, 'the sound to start');
  await until(`(SD.st.band || {}).playing === 1`, 5000, 'the band to play');
  const t0 = Date.now();
  await until(`window.__peak > 0.001`, 6000, 'sound in the meters');
  check(true, 'Start makes sound', `within ${((Date.now() - t0) / 1000).toFixed(1)} s`);
  await until(`/ to go /.test(document.getElementById('nowMore').textContent) && typeof SD.st.now === 'string'`, 8000, 'the fuller readout');
  check(true, 'and more of what is going on', (await js(`return document.getElementById('nowMore').textContent;`)).split('\n').join(' | '));
  check(/PLAYING bar/.test(await js(`return document.getElementById('nowTxt').textContent;`)), '"Now playing" says what', await js(`return document.getElementById('nowTxt').textContent;`));
  await sleep(4000);
  // (A run that lands in a riddim's airlock hears the echo alone: the
  // level is looked for until the next riddim has come in.)
  let pk = await js(`return ${PEAK};`);
  for (let i = 0; i < 10 && pk <= 0.01; i++) { await sleep(2000); pk = await js(`return ${PEAK};`); }
  check(pk > 0.01 && pk <= 0.8913, 'the output is under the limiter', `peak ${(20 * Math.log10(pk)).toFixed(1)} dBFS`);
  // The first screen's name is one line however long it is, and at
  // 1280x800 the facts under it are not cut at the bottom.
  await cdp('Emulation.setDeviceMetricsOverride', { width: 1280, height: 800, deviceScaleFactor: 1, mobile: false });
  await sleep(600);
  const ttl = await js(`spacedubBoard(true); const wait = ms => new Promise(r => setTimeout(r, ms)), long = 'a riddim with a very long name indeed, in E flat minor, longer than any screen';
    const t = document.querySelector('#board .bd-lcdhead b'), f = document.querySelector('#board .bd-facts'); let held = false;
    for (let i = 0; i < 6 && !held; i++) { document.getElementById('nowShort').textContent = long; await wait(260); held = t.textContent === long; }
    const one = t.getBoundingClientRect().height < parseFloat(getComputedStyle(t).fontSize) * 1.6, small = parseFloat(t.style.fontSize) > 0;
    renderNow(); await wait(700);
    const last = f.lastElementChild, cut = last ? Math.round(last.getBoundingClientRect().bottom - f.getBoundingClientRect().bottom) : 0;
    const r = { held, one, small, wide: t.clientWidth, fits: t.scrollWidth <= t.clientWidth, lines: f.children.length, cut, name: t.textContent, h: Math.round(t.getBoundingClientRect().height) };
    spacedubBoard(false); return r;`);
  await cdp('Emulation.setDeviceMetricsOverride', DESK);
  await sleep(400);
  check(ttl.one && ttl.h < 20 && ttl.lines >= 3 && ttl.cut <= 0, 'the board\'s first screen has its name on one line, and its facts whole at 1280x800', JSON.stringify(ttl));

  // Builds and drops: the six dials are on the Dials tab, and "Build &
  // drop now" takes the floor away, pulls the returns down for the breath
  // and brings everything back. (Not in a riddim's last bars: a build
  // does not go into the wash.)
  const bd = await js(`return ['x_breakdown', 'x_build_filter', 'x_drop_gap', 'x_dub_build', 'x_snare_build', 'x_drop_impact', 'x_pitch_riser', 'build_now'].filter(k => SD.st.spec[k]).length
    + ':' + document.getElementById('dBuildNow').children.length + ':' + document.getElementById('dBuild').children.length + ':' + !!document.getElementById('dBuildDrop');`);
  // (The fifth dial in the conductor's group is the rewind.)
  check(bd === '8:1:5:true', 'the build dials and the button are on the page', bd);
  // The break ("Jungle and drum and bass"): its group of seven dials and a
  // switch, the tempo pin, the reese's dial, the pad and the rave stabs,
  // and the two on the Outside tab.
  const bk = await js(`return document.getElementById('dBreak').children.length + ':' + document.getElementById('dBreakSw').children.length
    + ':' + ['x_tempo_pin', 'x_reese_move', 'x_pad', 'x_rave', 'x_mic_stretch', 'x_mc_fast', 'x_rewind'].filter(k => SD.st.spec[k]).length;`);
  // (Two switches since New ground, batch 4: Double time and the second
  // set of breaks. That batch's other dials are on the page too.)
  // (Nine since 2026-12-31: the break's clap and the snare in its place.)
  check(bk === '9:2:7', 'the break has its group, and the other new dials are there', bk);
  const g4 = await js(`return ['x_kit', 'x_machine_perc', 'x_gate', 'x_break_set', 'x_steppers'].filter(k => SD.st.spec[k]).length + ':' + [...document.querySelectorAll('#pList button')].filter(b => ['electro', 'dancehall', 'steppers'].includes(b.textContent)).length;`);
  check(g4 === '5:3', 'machine drums, machine percussion, the gated room, the second set and Steppers are dials, and their three presets are listed', g4);
  // Story (`STORY_PLAN.md`): a group of eight dials, the key change's two
  // (New ground, batch 1) and the four of batches 6 and 8 (the brake's
  // key, the held chord, the echo's bass, half-time drops); Major keys is
  // with the chords.
  const sy = await js(`return document.getElementById('dStory').children.length
    + ':' + ['x_once', 'x_switch', 'x_drop_trip', 'x_intro', 'x_arc', 'x_saved', 'x_outro', 'x_motif', 'x_key', 'x_key_move', 'x_brake_key', 'x_hold_key', 'x_echo_bass', 'x_half_drop', 'x_major'].filter(k => SD.st.spec[k]).length;`);
  // (Seventeen since the creative batch: the fakeout's, the stereo story and the glitch catch are in it.)
  check(sy === '19:15', 'the Story group has its nineteen dials, and Major keys is there', sy);
  // New ground, batches 7 and 8: the ring modulator, Beatless, slowing into
  // the wash and the tempo lift are dials on the page and knobs on the
  // board, and `ambient dub` is listed.
  const g7 = await js(`spacedubBoard(true); const keys = ['x_ring', 'x_ring_tune', 'x_beatless', 'x_rit', 'x_lift', 'x_brake_key', 'x_hold_key', 'x_echo_bass', 'x_half_drop'];
    const names = ['Ring modulator', 'Ring modulator is', 'Beatless', 'Slowing into the wash', 'Tempo lift', 'The brake decides the key', 'Held chord leads the key', "Bass on the echo's rhythm", 'Half-time drops'];
    const labels = [...document.querySelectorAll('#board .bd-k label')].map(l => l.textContent);
    const r = keys.filter(k => SD.st.spec[k]).length + ':' + names.filter(n => labels.includes(n)).length + ':' + [...document.querySelectorAll('#pList button')].filter(b => b.textContent === 'ambient dub').length; spacedubBoard(false); return r;`);
  check(g7 === '9:9:1', 'the dials of the last three batches are on the page and on the board, and ambient dub is listed', g7);
  // Between tracks: the dial is on the page and the board; turned up, a few
  // dials lean, "Now playing" says how, the board marks them, the preset
  // has nothing "changed since" but the dial itself, and at 0 they are back.
  const bt = await js(`const before = Object.assign({}, SD.st.desk);
    SD.send({ cmd: 'p', k: 'x_between', v: 1 });
    for (let i = 0; i < 60 && !(SD.st.cond || {}).lean; i++) await new Promise(r => setTimeout(r, 100));
    const keys = ((SD.st.cond || {}).lean || '').split(',').filter(Boolean);
    const moved = keys.filter(k => Math.abs(SD.st.desk[k] - before[k]) > 1e-6).length;
    renderTape(); const line = document.getElementById('nowMore').textContent.split('\\n').find(x => /^This track: /.test(x)) || '';
    spacedubBoard(true); await new Promise(r => setTimeout(r, 700));
    const marks = document.querySelectorAll('#board .lean').length, knob = [...document.querySelectorAll('#board .bd-k label')].filter(l => l.textContent === 'Between tracks').length;
    spacedubBoard(false);
    SD.send({ cmd: 'p', k: 'x_between', v: 0 });
    for (let i = 0; i < 60 && (SD.st.cond || {}).lean; i++) await new Promise(r => setTimeout(r, 100));
    const back = keys.filter(k => Math.abs(SD.st.desk[k] - before[k]) < 1e-6).length;
    return { n: keys.length, moved, line, marks, knob, back, track: (SD.st.cond || {}).track };`);
  check(bt.n >= 2 && bt.moved === bt.n && /^This track: \w/.test(bt.line) && bt.marks >= bt.n && bt.knob === 1 && bt.back === bt.n && !bt.track,
    'Between tracks leans a few dials, says so, marks them on the board, and puts them back at 0', JSON.stringify(bt));
  if (await js(`return SD.st.band.bars - SD.st.band.bar > 24;`)) {
    await js(`document.getElementById('dBuildNow').firstChild.click(); return true;`);
    await until(`SD.st.desk['kick.mute'] === 1 && SD.st.desk['bass.mute'] === 1`, 12000, 'the floor to go');
    await until(`SD.st.desk['echo.ride'] < 0 && SD.st.desk['chamber.ride'] < 0`, 25000, 'the breath');
    await until(`SD.st.desk['kick.mute'] === 0 && SD.st.desk['echo.ride'] === 0 && SD.st.desk.bus_sweep === 20`, 8000, 'the drop');
    check(true, '"Build & drop now" takes the floor away and brings it back');
  } else check(true, '"Build & drop now" was not pressed: the riddim is in its last bars');

  // Pictures of the page as it plays, when asked for: --shots FOLDER.
  const shots = process.argv.includes('--shots') ? process.argv[process.argv.indexOf('--shots') + 1] : '';
  if (shots) {
    fs.mkdirSync(shots, { recursive: true });
    await cdp('Emulation.setDeviceMetricsOverride', { width: 430, height: 900, deviceScaleFactor: 1, mobile: true });
    for (const name of ['listen', 'dials', 'outside', 'dub', 'desk']) {
      await js(`tab('${name}'); return true;`);
      await sleep(400);
      const shot = await cdp('Page.captureScreenshot', { format: 'png' });
      fs.writeFileSync(path.join(shots, name + '.png'), Buffer.from(shot.result.data, 'base64'));
    }
    // And the bar at the bottom, opened.
    await js(`tab('listen'); document.getElementById('dockBtn').click(); return true;`);
    await sleep(400);
    const open = await cdp('Page.captureScreenshot', { format: 'png' });
    fs.writeFileSync(path.join(shots, 'dock.png'), Buffer.from(open.result.data, 'base64'));
    await js(`document.getElementById('dockBtn').click(); return true;`);
    await cdp('Emulation.clearDeviceMetricsOverride');
  }

  // The engine's share of the audio thread.
  const load1 = await js(`const c = SD.context(); if (!c.renderCapacity) return null;
    return await new Promise(ok => { c.renderCapacity.addEventListener('update', e => ok({ avg: e.averageLoad, peak: e.peakLoad, under: e.underrunRatio }), { once: true }); c.renderCapacity.start({ updateInterval: 3 }); });`);
  if (load1) check(load1.avg < 0.5 && load1.under === 0, 'the audio thread keeps up', `average load ${(load1.avg * 100).toFixed(0)}%, peak ${(load1.peak * 100).toFixed(0)}%, underruns ${load1.under}`);
  else console.log('      (this Chrome does not report render capacity)');

  // The tempo: read on the page and on the board, and the pin by steps.
  const bp = await js(`spacedubBoard(true); await new Promise(r => setTimeout(r, 500));
    const was = Math.round(SD.st.band.bpm), txt = document.getElementById('bpmNow').textContent, brd = document.querySelector('#board .bd-bpmnum').textContent;
    document.getElementById('bpmUp').click(); const up = SD.st.desk.x_tempo_pin;
    [...document.querySelectorAll('#board .bd-push')].find(b => b.textContent === 'BPM \u2212').dispatchEvent(new PointerEvent('pointerdown', { button: 0 })); const down = SD.st.desk.x_tempo_pin;
    await new Promise(r => setTimeout(r, 300)); const lit = [...document.querySelectorAll('#board .bd-push.lit')].some(b => b.textContent === 'Pin tempo');
    document.getElementById('bpmPin').click(); const off = SD.st.desk.x_tempo_pin; spacedubBoard(false);
    return [was, txt, brd, up, down, lit, off, document.getElementById('bpmPin').textContent];`);
  check(bp[1] === bp[0] + ' BPM' && bp[2] === String(bp[0]) && bp[3] === bp[0] + 1 && bp[4] === bp[0] && bp[5] && bp[6] === 0 && bp[7] === 'Pin', 'the tempo is shown, and the pin moves by a BPM and lets go', JSON.stringify(bp));
  await until(`(SD.st.band || {}).playing === 1`, 8000, 'the band to play on after the pin');

  // Presets, the station, a visitor, a hold.
  await js(`SD.send({ cmd: 'preset_load', name: 'deep night' }); return true;`);
  await until(`SD.st.preset.name === 'deep night' && !SD.st.preset.dirty`, 5000, 'the preset to load');
  check(Math.abs(await js(`return SD.st.desk.feel_slow;`) - 0.85) < 0.2, 'a preset loads', await js(`return document.getElementById('pNow').textContent;`));
  await js(`SD.send({ cmd: 'preset_load', name: 'e1' }); return true;`);
  await until(`SD.st.preset.name === 'e1'`, 5000);
  await js(`SD.send({ cmd: 'station', on: true, day: 'e1', night: 'deep night' }); return true;`);
  await until(`SD.st.station.on === true`, 5000, 'the station to come on');
  check(true, 'the station comes on', await js(`return document.getElementById('stTxt').textContent;`));
  // The length of a turn: from the picker to the engine and back.
  await js(`const s = document.getElementById('stPeriod'); s.value = '3600'; s.onchange(); return true;`);
  await until(`SD.st.station.period === 3600`, 5000, 'the station to turn in an hour');
  check(await js(`return SD.st.station.on && localStorage.getItem('sd_station').split('\\n')[3] === '3600';`), 'the station turns in an hour, and remembers it');
  await js(`SD.send({ cmd: 'station', on: false, day: 'e1', night: 'deep night' }); return true;`);
  await until(`SD.st.station.on === false`, 5000);
  await js(`SD.send({ cmd: 'p', k: 'visit_melodica', v: 1 }); SD.send({ cmd: 'p', k: 'echo.runaway', v: 1 }); return true;`);
  await sleep(1500);
  check(await js(`return SD.st.desk['echo.runaway'] === 1;`), 'a hold is held');
  await js(`SD.send({ cmd: 'release' }); return true;`);
  await until(`SD.st.desk['echo.runaway'] === 0`, 3000, 'the hold to be let go');
  await sleep(500);
  check(await js(`return ${PEAK};`) <= 0.8913, 'a runaway stays under the limiter');

  // MARK: the last 30 seconds as a WAV, and the record.
  await js(`SD.send({ cmd: 'mark', tags: ['this is it'], note: 'from the test' }); return true;`);
  await until(`SD.marks.list().then(l => l.length === 1 && l[0].clip)`, 10000, 'the mark to be kept');
  const mk = await js(`const m = (await SD.idb.all('marks'))[0]; const b = new Uint8Array(await m.wav.arrayBuffer());
    let peak = 0; for (let i = 44; i + 2 < b.length; i += 3) { const v = Math.abs(((b[i] | b[i+1] << 8 | b[i+2] << 16) << 8) >> 8) / 8388608; if (v > peak) peak = v; }
    return { bytes: b.length, riff: String.fromCharCode(b[0], b[1], b[2], b[3]), peak, name: m.record.band.name, seed: m.record.riddim.seed, dials: Object.keys(m.record.desk).length, tags: m.record.tags };`);
  check(mk.riff === 'RIFF' && mk.bytes > 300000 && mk.peak > 0.01, 'a Mark keeps a clip that is not silent', `${(mk.bytes / 1e6).toFixed(1)} MB, peak ${(20 * Math.log10(mk.peak)).toFixed(1)} dBFS`);
  check(mk.dials > 250 && mk.seed > 0 && mk.tags[0] === 'this is it', 'and a record of the moment', `${mk.name}, seed ${mk.seed}, ${mk.dials} dials`);

  // STOP: it dies away (the echo's tail is let run a while).
  await js(`document.getElementById('show').click(); return true;`);
  await until(`!(SD.st.band || {}).playing`, 5000, 'the band to stop');
  check(true, 'Stop stops the band');

  // A recording from Chrome's fake microphone (a beeping tone).
  await js(`SDRec.toggle(); return true;`);
  await until(`SDRec.state() === 'on'`, 8000, 'the recording to begin');
  await sleep(2500);
  await js(`SDRec.toggle(); return true;`);
  await until(`SDRec.state() === 'idle'`, 8000, 'the recording to be kept');
  check(await js(`return SD.st.outside.mic;`) === 1, 'a recording is kept', await js(`return SDRec.note();`));
  // A recording brought in from a file: a second of a tone as a WAV,
  // named as the panel names one.
  const brought = await js(`
    const sr = 48000, n = sr, b = new DataView(new ArrayBuffer(44 + n * 2)), w = (o, t) => [...t].forEach((c, i) => b.setUint8(o + i, c.charCodeAt(0)));
    w(0, 'RIFF'); b.setUint32(4, 36 + n * 2, true); w(8, 'WAVEfmt '); b.setUint32(16, 16, true); b.setUint16(20, 1, true); b.setUint16(22, 1, true);
    b.setUint32(24, sr, true); b.setUint32(28, sr * 2, true); b.setUint16(32, 2, true); b.setUint16(34, 16, true); w(36, 'data'); b.setUint32(40, n * 2, true);
    for (let i = 0; i < n; i++) b.setInt16(44 + i * 2, Math.sin(i * 0.05) * 8000, true);
    const f = new File([b.buffer], 'rec-20261229-185956-b34c.wav', { type: 'audio/wav' });
    const got = await SDRec.bring([f]); await SDRec.bring([f]);
    const out = got + ':' + SDRec.list().length + ':' + SDRec.list().filter(r => r.id.startsWith('file-')).length + ':' + SDRec.note();
    await SDRec.forgetOne('file-' + f.name);
    return out;`);
  check(String(brought).startsWith('1:2:1:'), 'a file is brought in as a recording, once', brought);
  await sleep(8000);
  // (The fake microphone beeps, with quiet between, and a piece is cut
  // from anywhere in the recording: one that falls in the quiet lights
  // nothing, which failed this check two runs in five. So up to four
  // pieces are asked for, and one of them has to light the board.)
  await js(`window.__peak = 0; window.__lit = false; spacedubBoard(true); return true;`);
  for (let i = 0; i < 4 && !(await js(`return window.__lit;`)); i++) {
    await js(`SD.send({ cmd: 'mic_play', newest: true });
      const t = setInterval(() => { if (document.querySelector('#board .bd-sname.on') && [...document.querySelectorAll('#board .bd-push.lit')].some(b => b.textContent === 'Say one now')) window.__lit = true; }, 100);
      setTimeout(() => clearInterval(t), 2400); return true;`);
    await sleep(2500);
  }
  check(await js(`spacedubBoard(false); return window.__lit;`), 'and the board lights its key and its strip while it sounds');
  const micPk = await js(`return ${PEAK};`);
  check(micPk > 0.0005, 'a piece of it plays', `peak ${(20 * Math.log10(Math.max(micPk, 1e-9))).toFixed(1)} dBFS (it sits low, in the echo)`);
  // Recordings are kept until they are deleted: one of three days ago is
  // still there, both are listed with when they were taken, and the key
  // beside one deletes that one alone.
  const rl = await js(`await SD.idb.put('recordings', { id: 'old-one', createdAt: Date.now() - 3 * 86400e3, sampleRate: 48000, pcm: new Float32Array(48000).fill(0.01) });
    await SDRec.sync(); renderOutside();
    const rows = () => [...document.querySelectorAll('#recList .rl')];
    const a = [SD.st.outside.mic, rows().length, rows()[1].textContent];
    const keys = rows()[1].querySelectorAll('button').length;
    rows()[1].querySelector('button:last-child').click();
    for (let i = 0; i < 40 && rows().length !== 1; i++) await new Promise(r => setTimeout(r, 100));
    return [...a, SD.st.outside.mic, rows().length, (await SD.idb.all('recordings')).length, document.getElementById('recTxt').textContent, keys];`);
  check(rl[0] === 2 && rl[1] === 2 && / 1 s/.test(rl[2]) && rl[3] === 1 && rl[4] === 1 && rl[5] === 1 && /One recording kept in this browser until you delete it/.test(rl[6]) && rl[7] === 2,
    'a recording of three days ago is kept and listed with a key to play it, and its key deletes it alone', JSON.stringify(rl));

  // A tape from a file: one second of a tone, made here.
  const tape = await js(`const sr = 48000, n = sr * 2, buf = new ArrayBuffer(44 + n * 4), v = new DataView(buf);
    const put = (o, s) => [...s].forEach((c, i) => v.setUint8(o + i, c.charCodeAt(0)));
    put(0, 'RIFF'); v.setUint32(4, 36 + n * 4, true); put(8, 'WAVEfmt '); v.setUint32(16, 16, true); v.setUint16(20, 1, true); v.setUint16(22, 2, true);
    v.setUint32(24, sr, true); v.setUint32(28, sr * 4, true); v.setUint16(32, 4, true); v.setUint16(34, 16, true); put(36, 'data'); v.setUint32(40, n * 4, true);
    for (let i = 0; i < n; i++) { const s = Math.round(Math.sin(i * 2 * Math.PI * 330 / sr) * 8000); v.setInt16(44 + i * 4, s, true); v.setInt16(46 + i * 4, s, true); }
    const err = await SD.loadTape([new File([buf], 'tone.wav', { type: 'audio/wav' })]);
    return err || 'ok';`);
  await until(`SD.st.tape.files === 1`, 5000, 'the tape to load');
  await sleep(6000);
  await js(`window.__peak = 0; SD.send({ cmd: 'tape', op: 'play' }); return true;`);
  await sleep(2000);
  const tapePk = await js(`return ${PEAK};`);
  check(tape === 'ok' && tapePk > 0.02, 'a tape loads and plays', `peak ${(20 * Math.log10(Math.max(tapePk, 1e-9))).toFixed(1)} dBFS`);
  await js(`SD.send({ cmd: 'tape', op: 'stop' }); return true;`);

  // A preset saved here, and one brought in from a file.
  await js(`SD.send({ cmd: 'p', k: 'feel_crunch', v: 0.9 }); SD.send({ cmd: 'preset_save', name: 'test one' });
    await SD.importPreset(new File(['# a preset\\nfeel_crunch: 0.11\\nfeel_deep: 0.22\\n'], 'From A File.yaml')); return true;`);
  await until(`SD.st.presets.includes('test one') && SD.st.presets.includes('from a file')`, 5000, 'the presets to be kept');
  await js(`SD.send({ cmd: 'preset_load', name: 'from a file' }); return true;`);
  await until(`SD.st.preset.name === 'from a file' && Math.abs(SD.st.desk.feel_crunch - 0.11) < 1e-6`, 5000, 'the file\'s preset to load');
  check(true, 'presets are saved in the browser and brought in from files');

  // A preset tapped with changes unsaved: the page asks in the page, and
  // never with the browser's own box, which stops the page (and on a
  // phone, the sound).
  await js(`window.confirm = () => { window.__boxed = true; return true; }; SD.send({ cmd: 'p', k: 'feel_deep', v: 0.7 }); return true;`);
  await until(`SD.st.preset.dirty === true && [...document.querySelectorAll('#pList button')].some(b => b.textContent === 'plain')`, 5000, 'the preset to show its changes');
  await js(`[...document.querySelectorAll('#pList button')].find(b => b.textContent === 'plain').click(); return true;`);
  await until(`document.querySelector('#askBox button.on')`, 3000, 'the page to ask');
  const stayed = await js(`return SD.st.preset.name;`);
  await js(`document.querySelector('#askBox button.on').click(); return true;`);
  await until(`SD.st.preset.name === 'plain'`, 5000, 'the preset to load once agreed');
  check(stayed === 'from a file' && !(await js(`return window.__boxed === true || !!document.getElementById('askBox');`)), 'a question is asked in the page, and nothing loads until it is answered');
  await js(`SD.send({ cmd: 'preset_load', name: 'from a file' }); return true;`);
  await until(`SD.st.preset.name === 'from a file' && SD.st.preset.dirty === false`, 5000, 'the file\'s preset again');

  // Totally random: a deal is a preset, and a second press is another deal.
  await js(`document.getElementById('pRandom').click(); return true;`);
  await until(`SD.st.preset.name === 'random' && SD.st.preset.dirty === false && SD.st.presets.includes('random')`, 5000, 'the deal to load');
  const deal1 = await js(`return JSON.stringify(SD.st.desk);`);
  check(await js(`return document.getElementById('pRandom').textContent;`) === 'Random again', 'Totally random deals a preset called "random"', await js(`return document.getElementById('pNow').textContent;`));
  await js(`document.getElementById('pRandom').click(); return true;`);
  await until(`SD.st.preset.name === 'random' && JSON.stringify(SD.st.desk) !== ${JSON.stringify(deal1)}`, 5000, 'the second deal');
  const moved = await js(`const a = ${deal1}, b = SD.st.desk; return Object.keys(a).filter(k => Math.abs(a[k] - b[k]) > 1e-6).length;`);
  check(moved > 80 && await js(`return SD.st.desk.band_trim === ${JSON.parse(deal1).band_trim};`), 'pressed again it deals again, without asking', `${moved} dials differ`);
  await js(`SD.send({ cmd: 'preset_load', name: 'from a file' }); return true;`);
  await until(`SD.st.preset.name === 'from a file' && SD.st.preset.dirty === false`, 5000, 'the file\'s preset after the deals');

  // The list of what has changed since the preset was saved.
  const chg = await js(`return await new Promise(ok => { SD.on('changes', m => ok(m)); SD.send({ cmd: 'p', k: 'feel_deep', v: 0.5 }); SD.send({ cmd: 'preset_changes' }); setTimeout(() => ok(null), 3000); });`);
  check(chg && chg.preset === 'from a file' && chg.total === 1 && chg.changes[0][0] === 'feel_deep' && Math.abs(chg.changes[0][1] - 0.5) < 1e-6 && Math.abs(chg.changes[0][2] - 0.22) < 1e-6,
    'the changes since a preset was saved are listed', chg ? JSON.stringify(chg.changes) : 'no answer');
  await js(`SD.send({ cmd: 'p', k: 'feel_deep', v: 0.22 }); return true;`);

  // Lines to speak, out of whatever an address answers with.
  const got = await js(`const o = SDOut._; return {
    json: o.linesFrom(JSON.stringify({ main: 'aabbcc', n: [1, 2], a: { text: 'One sentence here. And a second one follows it.', link: 'https://example.org/a b c' } })),
    posts: o.linesFrom(JSON.stringify({ feed: [{ post: { record: { text: 'A post of several words https://example.org/x' }, author: { description: 'not this one at all' } } }] })),
    feed: o.linesFrom('<rss><channel><title>The site</title><item><title>First title of the feed</title></item><item><title>Second title</title></item></channel></rss>'),
    plain: o.linesFrom('line one\\nline two'),
    long: o.phrases(Array(30).fill('word').join(' ')).map(x => x.split(' ').length),
    bsky: [o.sourceUrl('@someone.example'), o.sourceUrl('https://example.org/lines.txt')] };`);
  check(JSON.stringify(got.json) === JSON.stringify(['One sentence here.', 'And a second one follows it.']) && JSON.stringify(got.posts.map(x => x.trim())) === JSON.stringify(['A post of several words'])
    && JSON.stringify(got.feed) === JSON.stringify(['First title of the feed', 'Second title']) && got.plain.length === 2 && JSON.stringify(got.long) === JSON.stringify([12, 12, 6])
    && got.bsky[0].startsWith('https://public.api.bsky.app/') && got.bsky[0].endsWith('actor=someone.example') && got.bsky[1] === 'https://example.org/lines.txt',
    'lines are found in JSON, posts, a feed and plain text', JSON.stringify(got));

  // Headlines: spoken by the page's own synthesizer, through the vocoder.
  const hasSpeech = fs.existsSync(path.join(dist, 'vendor/mespeak/mespeak.js'));
  if (hasSpeech) {
    await js(`SDOut.setLines('The band plays on while the network is down\\nA second line for the chord to say', 'none'); return true;`);
    await until(`SD.st.outside.news >= 1`, 40000, 'the lines to be spoken');
    await sleep(7000);
    await js(`window.__peak = 0; SD.send({ cmd: 'news_play' }); return true;`);
    await sleep(2500);
    const nPk = await js(`return ${PEAK};`);
    check(await js(`return SDOut.ready().length === SD.st.outside.news && document.querySelectorAll('#newsGot div').length === SD.st.outside.news;`), 'the lines it holds are shown');
    check(nPk > 0.001, 'a line is spoken through the chord', `${await js(`return SD.st.outside.news;`)} lines, peak ${(20 * Math.log10(Math.max(nPk, 1e-9))).toFixed(1)} dBFS`);
    // The second speaker of each line, and every colour of the vocoder at once.
    const oth = await js(`return SDOut.others();`);
    check(oth.length === await js(`return SD.st.outside.news;`) && oth.every(d => d > 0.3), 'each line is said again by another speaker', oth.map(d => d.toFixed(2) + ' s').join(', '));
    await js(`for (const k of ['formant', 'smear', 'carrier', 'freeze', 'ensemble', 'voices']) SD.send({ cmd: 'p', k: 'x_news_' + k, v: 1 }); return true;`);
    let cPk = 0;
    for (let i = 0; i < 4; i++) {
      await js(`window.__peak = 0; SD.send({ cmd: 'news_play' }); return true;`);
      await sleep(2500);
      const pk = await js(`return ${PEAK};`);
      check(Number.isFinite(pk) && pk <= 1, 'a coloured line stays in bounds', `peak ${(20 * Math.log10(Math.max(pk, 1e-9))).toFixed(1)} dBFS`);
      cPk = Math.max(cPk, pk);
    }
    check(cPk > 0.001, 'lines are spoken with every colour of the vocoder up');
    await js(`for (const k of ['formant', 'smear', 'carrier', 'freeze', 'ensemble', 'voices']) SD.send({ cmd: 'p', k: 'x_news_' + k, v: 0 }); return true;`);
  } else console.log('      (no speech synthesizer in this build: headlines not tried)');
  check(errors.length === 0, 'no error so far', errors.join(' | '));
  // SHOTS=folder: pictures of the board and of two tabs of the page, for
  // whoever changed how they look.
  if (process.env.SHOTS) {
    const shot = async (name, w, h) => {
      await cdp('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
      await sleep(900);
      const r = await cdp('Page.captureScreenshot', { format: 'png', captureBeyondViewport: name !== 'board' });
      fs.writeFileSync(path.join(process.env.SHOTS, name + '.png'), Buffer.from(r.result.data, 'base64'));
    };
    fs.mkdirSync(process.env.SHOTS, { recursive: true });
    await js(`document.getElementById('show').click(); return true;`);
    await until(`(SD.st.band || {}).playing === 1`, 8000, 'the band to play for the pictures');
    await js(`spacedubBoard(true); return true;`);
    await shot('board', 1920, 1080);
    await js(`spacedubBoard(false); [...document.querySelectorAll('nav button')].find(b => /dials/i.test(b.textContent)).click();
      ['g_form', 'g_bass'].forEach(id => document.getElementById(id).open = true); return true;`);
    await shot('dials', 430, 2600);
    await js(`[...document.querySelectorAll('nav button')].find(b => /outside/i.test(b.textContent)).click(); return true;`);
    await shot('voice', 430, 1600);
    await cdp('Emulation.setDeviceMetricsOverride', DESK);
    await js(`document.getElementById('show').click(); return true;`);
  }

  // Load again with the network down: the page keeps a copy of itself,
  // and remembers its dials, its preset and its recording.
  await until(`navigator.serviceWorker && navigator.serviceWorker.controller || navigator.serviceWorker.ready.then(() => true)`, 10000, 'the page to keep a copy of itself');
  await sleep(1500);
  await cdp('Network.emulateNetworkConditions', { offline: true, latency: 0, downloadThroughput: 0, uploadThroughput: 0 });
  // (The emulation does not reach a service worker's own fetches; the
  // server going away does.)
  await new Promise(ok => server.close(ok));
  server.closeAllConnections?.();
  await load();
  await until(`SDRec.sync().then(n => n === 1)`, 8000, 'the recording to be found again');
  const again = await js(`return { preset: SD.st.preset.name, crunch: SD.st.desk.feel_crunch, presets: SD.st.presets.length, mic: SD.st.outside.mic };`);
  check(again.preset === 'from a file' && Math.abs(again.crunch - 0.11) < 1e-6 && again.mic === 1, 'with the network down it loads, and remembers', `preset "${again.preset}", ${again.presets} presets, ${again.mic} recording`);
  await js(`window.__peak = 0; document.getElementById('show').click(); return true;`);
  await until(`window.__peak > 0.001`, 10000, 'sound with the network down');
  check(true, 'and plays');
  check(errors.length === 0, 'no error at all', errors.join(' | '));
} catch (e) {
  failed++;
  console.log('FAIL  ' + e.message);
  if (errors.length) console.log('      page errors: ' + errors.join(' | '));
} finally {
  ws.close();
  chrome.kill();
  server.close();
  await sleep(300);
  fs.rmSync(profile, { recursive: true, force: true });
}
console.log(failed ? `\n${failed} FAILED` : '\nALL OK');
process.exit(failed ? 1 : 0);
