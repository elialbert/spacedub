// The visualizer's door: the VIZ button, the layer it opens, and the
// bridge from this page's engine to the picture. One file for both pages
// (panel/static/index.html loads it; web/build-web.sh copies it beside
// web/app/index.html), like board.js.
//
// This file is small and always loaded. Everything that draws (Three.js,
// the director, the world: viz/) is imported when the layer is opened
// and let go of when it is shut: closed, there is no canvas, no WebGL
// context and no frame loop, and the engine makes no score.
//
// Opening and closing never touch the sound. Only the play button does,
// and it presses the page's own.
(function () {
'use strict';
if (typeof st === 'undefined' || typeof send !== 'function') return;
const WASM = !!(window.SD && SD.vizNow);
const el = (tag, cls, txt) => { const e = document.createElement(tag); if (cls) e.className = cls; if (txt) e.textContent = txt; return e; };

// ---- the bridge: what is heard now, and the score that goes with it ----
// A track is one (session, revision) of the engine's score. On the panel
// its clock is anchored on the page's own steady clock from the samples
// that came soonest (a message can only be late, never early). With the
// sound coming through the phone's stream, everything is shown as late as
// the stream is: the score, and the moment a new track takes over.
const tracks = [];            // newest last: { key, s, rev, off, seen, score, asked, playing }
let active = null, clockLast = null, lagNow = 0, wantScore = null;
const keyOf = m => m.s + ':' + m.rev;
const lagWant = () => !WASM && typeof window.spacedubLag === 'function' ? Math.max(0, +window.spacedubLag() || 0) / 1000 : 0;

function onClock(m) {
  if (!m || typeof m.rel !== 'number') return;
  const now = performance.now() / 1000, key = keyOf(m);
  clockLast = m;
  let t = tracks.length ? tracks[tracks.length - 1] : null;
  if (!t || t.key !== key) {
    t = { key, s: m.s, rev: m.rev, off: m.rel - now, since: now, score: null, asked: 0, playing: !!m.playing, stopAt: 0 };
    tracks.push(t);
    while (tracks.length > 6) tracks.shift();
  }
  const off = m.rel - now;
  // A sample that is ahead of the anchor came sooner than any before it:
  // take it. One far from it is a jump (Skip, Broadcast, a moved clock):
  // take that too. The anchor gives way slowly otherwise, for drift.
  if (off > t.off || Math.abs(off - t.off) > 0.35) t.off = off; else t.off += (off - t.off) * 0.02;
  if (!!m.playing !== t.playing) { t.playing = !!m.playing; t.stopAt = now; }
  if (isOpen) askScore(t);
}
function askScore(t) {
  const now = performance.now();
  if (t.score || now - t.asked < 1500) return;
  t.asked = now;
  if (WASM) { wantScore = t; SD.vizGet(); return; }
  fetch('/api/viz-score', { cache: 'no-store' }).then(r => r.ok ? r.json() : null).then(j => {
    const sc = j && j.score;
    if (!sc) return;
    // A late answer for another track is that track's, or nobody's.
    const own = tracks.find(x => x.s === sc.s && x.rev === sc.rev);
    if (own) own.score = sc;
  }).catch(() => {});
}
if (WASM) {
  SD.on('viz_clock', onClock);
  SD.on('viz_score', sc => { const own = sc && tracks.find(x => x.s === sc.s && x.rev === sc.rev); if (own) own.score = sc; });
} else {
  window.spacedubVizClock = onClock;
}

const nowOut = { rel: 0, playing: false };
const source = {
  // What is heard now. The phone's stream is behind by its own estimate,
  // which moves: it is followed at no more than 0.4 s a second, so the
  // picture never jumps for it.
  now() {
    const now = performance.now() / 1000;
    if (WASM) {
      const c = SD.vizNow();
      if (!c) return null;
      const t = tracks.find(x => x.s === c.s && x.rev === c.rev);
      if (t && t !== active) take(t);
      // Between a new track's clock and its score there is nothing true to show.
      if (!t || !held(t)) return null;
      nowOut.rel = c.rel; nowOut.playing = !!c.playing;
      return nowOut;
    }
    const want = lagWant(), step = 0.4 / 60;
    lagNow = Math.abs(want - lagNow) > 3 ? want : lagNow + Math.max(-step, Math.min(step, want - lagNow));
    // The newest track that had begun, for the listener, by now.
    let t = null;
    for (let i = tracks.length - 1; i >= 0; i--) if (now - lagNow >= tracks[i].since || i === 0) { t = tracks[i]; break; }
    if (!t) return null;
    if (t !== active) take(t);
    if (!held(t)) return null;
    nowOut.rel = t.off + now - lagNow;
    nowOut.playing = t.playing ? true : now - lagNow < t.stopAt;
    return nowOut;
  },
  inputs() { return inputs; },
};
// analyser: the page's own output, where the page is the engine (the browser version); null on the panel.
const inputs = { desk: null, cond: null, meters: null, strips: null, analyser: null };
let scoreDirty = false, scoreShown = null;
// A track takes over, and its score with it in the same breath: a new
// track's seconds read by the last one's tempo is a wrong bar.
function take(t) { active = t; scoreDirty = true; held(t); }
function held(t) {
  if (!engine) return true;
  if (t.score && t.score !== scoreShown) { scoreShown = t.score; scoreDirty = false; engine.setScore(scoreShown); }
  return t.score === scoreShown && !!scoreShown;
}

// The page's meters, ten a second: only while the layer is open.
let meters0 = null;
function metersOn(on) {
  if (on && !meters0 && typeof window.meters === 'function') { meters0 = window.meters; window.meters = function (v) { inputs.meters = v; return meters0.apply(this, arguments); }; }
  else if (!on && meters0) { window.meters = meters0; meters0 = null; inputs.meters = null; }
}

// ---- the layer ----
let isOpen = false, gen = 0, root = null, engine = null, lib = null, bar = null, hideT = 0, wake = null, poll = 0, focusWas = null, worldKey = '';
let lab = null, labStored = null;
// Three dials that were on the bar and are not: how soft the forms, how much moves, how much fine detail.
// They rest where Eli had them (2027-01-02: "soft all the way down, detail and motion near the top"), and a
// browser that moved them while they were there keeps what it had.
let softPin = 0, motionPin = 1.3, detailPin = 1.3;
// The Lab (viz/lab.js, viz/labui.js): the Optical Desk's tuning drawer. Its values are kept here and given to the
// engine when it starts, whether or not the drawer is ever opened; /?vizlab opens it with the visualizer.
const LAB_KEY = 'sd_viz_lab_v3', LAB_OPEN = /[?&]vizlab(=1|&|$)/.test(location.search);
// /?vizstats: what a frame costs, on the bar and on the picture.
const STATS = /[?&]vizstats(=1|&|$)/.test(location.search);
try { const sv = localStorage.getItem('sd_viz_soft2'), mv = localStorage.getItem('sd_viz_motion'), dv = localStorage.getItem('sd_viz_detail');
  if (sv !== null && isFinite(+sv)) softPin = +sv; if (mv !== null && isFinite(+mv)) motionPin = +mv; if (dv !== null && isFinite(+dv)) detailPin = +dv;
  labStored = JSON.parse(localStorage.getItem(LAB_KEY) || 'null'); } catch (e) {}

// A phone's view: a narrow window or an upright one, by the board's own rule (board.js, `size`).
const phoneView = () => innerWidth < 900 || innerWidth < innerHeight * 1.15;
// The first visit on a phone, in the browser version (Eli, 2027-01-02): a sound is asked for once, by its
// genre, and a station plays between two of that genre's presets drawn by chance, a turn every twenty
// minutes. After that the presets are the board's. (Not on the panel: there the sound is the house's.)
const FIRST_KEY = 'sd_first_genre';
let firstDone = true, firstBox = null;
try { firstDone = !WASM || !!localStorage.getItem(FIRST_KEY); } catch (e) {}
function firstAsk() {
  if (firstDone || firstBox || !root || !phoneView() || typeof presetGroups !== 'function' || typeof presetList !== 'function') return;
  const groups = presetGroups(presetList()).filter(g => g[0] !== 'Yours' && g[1].length >= 2);
  if (!groups.length) return;                                // the presets have not come yet: asked again at the next tick
  const box = el('div'); box.id = 'vizFirst'; box.setAttribute('role', 'dialog'); box.setAttribute('aria-label', 'Choose a sound');
  const card = el('div', 'card');
  card.appendChild(el('h2', '', 'genre:'));
  for (const [title, names] of groups) {
    const b = el('button', '', title);
    b.onclick = () => {
      const a = names[Math.floor(Math.random() * names.length)], rest = names.filter(n => n !== a), n = rest[Math.floor(Math.random() * rest.length)];
      send({ cmd: 'station', on: true, day: a, night: n, period: 1200 });
      // The page's own button, from this touch: a browser lets sound start only from one.
      const sb = document.getElementById('show');
      if (sb && !playing()) sb.click();
      firstDone = true;
      try { localStorage.setItem(FIRST_KEY, title); } catch (e) {}
      box.remove(); firstBox = null;
      wakeBar();
    };
    card.appendChild(b);
  }
  box.appendChild(card); root.appendChild(box); firstBox = box;
}

const CSS = `
#vizRoot { position: fixed; inset: 0; z-index: 50; background: #030505; touch-action: none; overflow: hidden; }
#vizBar { position: absolute; left: 0; right: 0; top: 0; display: flex; flex-wrap: wrap; gap: 8px; align-items: center; padding: calc(10px + env(safe-area-inset-top)) 12px 18px;
  opacity: 0; pointer-events: none; transition: opacity .22s; background: linear-gradient(#000a, #0000); z-index: 2; }
#vizBar.on, #vizBar:focus-within { opacity: 1; pointer-events: auto; }
#vizBar button { font: 600 11px/1 system-ui, sans-serif; letter-spacing: .1em; color: #dfe6e0; background: #ffffff14; border: 1px solid #ffffff2e; border-radius: 99px;
  padding: 9px 13px; min-height: 34px; cursor: pointer; -webkit-backdrop-filter: blur(8px); backdrop-filter: blur(8px); }
#vizBar button:hover { background: #ffffff26; }
#vizBar .sp { flex: 1; }
#vizBar .ms { font: 500 10px/1 ui-monospace, monospace; color: #dfe6e099; white-space: nowrap; }
#vizBar button[aria-pressed=true] { background: #9fc9b455; border-color: #9fc9b4; }
#vizStats { position: absolute; left: 10px; bottom: calc(10px + env(safe-area-inset-bottom)); margin: 0; font: 10px/1.35 ui-monospace, monospace; color: #cde; background: #0009; padding: 6px 8px; border-radius: 6px; white-space: pre-wrap; pointer-events: none; z-index: 2; max-width: 94vw; }
#vizOpen { font: 700 12px system-ui, sans-serif; letter-spacing: .1em; padding: 4px 12px; border-radius: 99px; border: 0; color: #f4efe2; cursor: pointer; margin-left: 6px;
  background: linear-gradient(100deg, #12705e 0%, #2c4fae 34%, #7a2f9a 64%, #c2582c 100%); text-shadow: 0 1px 0 #0009; }
#vizOpen:hover { filter: brightness(1.18); }
/* On a phone the bar is the way back, play and full screen: no SHIFT, no LAB and no drawer (Eli, 2027-01-02). */
#vizRoot.phone #vizShift, #vizRoot.phone #vizLabBtn, #vizRoot.phone #vizLab { display: none !important; }
#vizFirst { position: absolute; inset: 0; z-index: 3; display: flex; align-items: center; justify-content: center; padding: calc(16px + env(safe-area-inset-top)) 16px calc(16px + env(safe-area-inset-bottom));
  background: #03050599; -webkit-backdrop-filter: blur(14px); backdrop-filter: blur(14px); overflow: auto; touch-action: pan-y; }
#vizFirst .card { width: 100%; max-width: 380px; margin: auto; display: flex; flex-direction: column; gap: 10px; }
#vizFirst h2 { margin: 0 0 4px; font: 700 22px/1.2 system-ui, sans-serif; color: #f4efe2; text-transform: none; letter-spacing: 0; }
#vizFirst button { font: 600 16px/1.2 system-ui, sans-serif; color: #f4efe2; text-align: left; background: #ffffff1a; border: 1px solid #ffffff30; border-radius: 16px; padding: 15px 18px; cursor: pointer; }
#vizFirst button:active { background: #9fc9b455; border-color: #9fc9b4; }
html.viz-open { overflow: hidden; }
/* The page under the picture is not drawn while the picture is up. It went on lighting its steps and moving its
   meters there, unseen, and the browser went on painting them: 20 to 30 ms at a time on the thread the picture's
   own drawing waits for, a frame in fourteen lost on tech house on the desktop and one in five on Eli's Mac. */
html.viz-open body > :not(#vizRoot) { visibility: hidden !important; }
`;

function wakeBar() {
  if (!bar) return;
  bar.classList.add('on');
  clearTimeout(hideT);
  hideT = setTimeout(() => { if (bar) bar.classList.remove('on'); }, 2500);
}
async function wakeLock(mine) {
  try {
    if (!navigator.wakeLock || document.hidden) return;
    const w = await navigator.wakeLock.request('screen');
    if (mine !== gen || !isOpen) { w.release().catch(() => {}); return; }   // shut while it was being asked for
    wake = w;
  } catch (e) {}
}
const onVis = () => { if (isOpen && !document.hidden) wakeLock(gen); };
const playing = () => !!(st.band && st.band.playing);

// Whose colours and whose genre: the loaded preset's; with the station
// on, its day turning into its night. The world is the Optical Desk.
function choose() {
  if (!lib || !engine) return;
  const P = lib.presets, seed = scoreShown ? scoreShown.seed : 1, stn = st.station || {};
  const name = (st.preset || {}).name || 'e1';
  let sig = P.signatureOf(name, inputs.desk, seed);
  if (stn.on && stn.day && stn.night) {
    const a = P.signatureOf(stn.day, inputs.desk, seed), b = P.signatureOf(stn.night, inputs.desk, seed), mix = Math.max(0, Math.min(1, +stn.mix || 0));
    sig = a.world === b.world ? P.mixSignatures(a, b, Math.round(mix * 50) / 50) : mix < 0.5 ? a : b;
    // (And the hour itself, 0 the day and 1 the night: the Desk's colours go by it.)
    sig = Object.assign({}, sig, { night: Math.round(mix * 50) / 50 });
  }
  const id = P.WORLDS[0].id;
  const key = id + '|' + sig.world + '|' + sig.bg + sig.primary + sig.accent + '|' + (sig.mix || 0) + '|' + sig.twist + '|' + (sig.family ? sig.family.id : '') + '|' + (sig.night === undefined ? '' : sig.night);
  if (key === worldKey) return;
  worldKey = key;
  engine.setWorld(id, sig);
}
function tick() {
  if (!isOpen) return;
  inputs.desk = typeof dk !== 'undefined' ? dk : st.desk; inputs.cond = st.cond; inputs.strips = st.strips;
  // (Asked for again while there is none: the sound may start after the layer opens.)
  if (!inputs.analyser && WASM && SD.vizTap) inputs.analyser = SD.vizTap(true);
  if (tracks.length) askScore(tracks[tracks.length - 1]);
  firstAsk();
  if (engine && active) held(active);
  choose();
  const pb = document.getElementById('vizPlay');
  // What a frame costs here (/?vizstats).
  const ms = document.getElementById('vizMs');
  if (ms && engine && engine.webgl) {
    // The middle frame and the slow one in twenty, and the share that came late.
    const s = engine.stats();
    ms.textContent = s.tier + ' ' + Math.round(100 * s.scale) + '% ' + s.p50.toFixed(1) + '/' + s.p95.toFixed(1) + ' ms ' + (100 * s.missedShare).toFixed(1) + '% late';
    const box = document.getElementById('vizStats');
    if (box) box.textContent = engine.statsText();
  }
  if (pb) { const on = playing(); pb.textContent = on ? '\u25A0' : '\u25B6'; pb.setAttribute('aria-label', on ? 'Stop' : 'Start'); }
}

async function open() {
  if (isOpen) return;
  isOpen = true;
  const mine = ++gen;
  focusWas = document.activeElement;
  root = el('div'); root.id = 'vizRoot';
  root.setAttribute('role', 'application'); root.setAttribute('aria-label', 'Visualizer');
  bar = el('div'); bar.id = 'vizBar';
  const back = el('button', '', 'BOARD'); back.onclick = close; back.setAttribute('aria-label', 'Back to the board');
  const play = el('button'); play.id = 'vizPlay';
  // The page's own button, with whatever it asks before it starts.
  play.onclick = () => { const b = document.getElementById('show'); if (b) b.click(); wakeBar(); };
  const full = el('button', '', '\u26F6'); full.setAttribute('aria-label', 'Full screen');
  full.onclick = () => { if (document.fullscreenElement) document.exitFullscreen(); else root.requestFullscreen().catch(() => {}); };
  // SHIFT: another mood and another plate, glided to from here.
  const shiftB = el('button', '', 'SHIFT'); shiftB.id = 'vizShift'; shiftB.title = 'Another mood and another painting';
  shiftB.onclick = () => { if (engine && engine.shift) engine.shift(); wakeBar(); };
  // LAB: the tuning drawer, beside the picture (his: "a bunch of debug dials"). Its module is fetched the
  // first time it is opened.
  const labB = el('button', '', 'LAB'); labB.id = 'vizLabBtn'; labB.title = 'The tuning dials'; labB.setAttribute('aria-pressed', 'false');
  labB.onclick = () => { openLab(); wakeBar(); };
  // The bar has what is needed and no more (Eli, 2027-01-02): the way back, another painting, the Lab,
  // play and full screen. The world and look selectors, the sparkles, the three dials and PIN are gone
  // from it; the milliseconds are there with /?vizstats.
  bar.appendChild(back); bar.appendChild(shiftB); bar.appendChild(labB);
  bar.appendChild(el('span', 'sp'));
  if (STATS) { const ms = el('span', 'ms'); ms.id = 'vizMs'; ms.title = 'The quality tier, and a frame\'s milliseconds (16.7 is sixty a second)'; bar.appendChild(ms); }
  bar.appendChild(play);
  if (root.requestFullscreen) bar.appendChild(full);
  root.appendChild(bar);
  // /?vizstats: what is drawn at what size and what it costs, left on the
  // picture for reading out from a phone.
  if (STATS) { const box = el('pre'); box.id = 'vizStats'; root.appendChild(box); }
  document.body.appendChild(root);
  onSize();
  addEventListener('resize', onSize);
  firstAsk();
  document.documentElement.classList.add('viz-open');
  root.addEventListener('pointermove', e => { if (e.pointerType === 'mouse') wakeBar(); });
  // A finger in the dish: a drag across the picture (a finger, or the mouse held down) stirs the liquid
  // where it goes. A tap is still a tap: it wakes the bar or puts it away.
  let dragId = -1, dragX = 0, dragY = 0, dragFar = 0;
  root.addEventListener('pointerdown', e => { if (e.target.closest('#vizBar') || e.target.closest('#vizLab')) return; dragId = e.pointerId; dragX = e.clientX; dragY = e.clientY; dragFar = 0; });
  root.addEventListener('pointermove', e => {
    if (e.pointerId !== dragId || !engine || !engine.stir) return;
    // (A mouse let go of over the Lab, or outside the window, never says so here: its button does.)
    if (e.pointerType === 'mouse' && !(e.buttons & 1)) { dragId = -1; return; }
    const w = root.clientWidth || 1, h = root.clientHeight || 1, dx = e.clientX - dragX, dy = e.clientY - dragY;
    dragX = e.clientX; dragY = e.clientY; dragFar += Math.abs(dx) + Math.abs(dy);
    if (dragFar > 10) engine.stir(e.clientX / w - 0.5, 0.5 - e.clientY / h, dx / w, -dy / h);
  });
  root.addEventListener('pointercancel', () => { dragId = -1; });
  root.addEventListener('pointerup', e => { const dragged = e.pointerId === dragId && dragFar > 10; if (e.pointerId === dragId) dragId = -1; if (dragged || e.target.closest('#vizBar') || e.target.closest('#vizLab')) return; if (e.pointerType !== 'mouse' && bar.classList.contains('on')) bar.classList.remove('on'); else wakeBar(); });
  wakeBar();
  metersOn(true);
  document.addEventListener('visibilitychange', onVis);
  wakeLock(mine);
  if (!WASM && st.viz_clock && !tracks.length) onClock(st.viz_clock);
  poll = setInterval(tick, 250);
  try {
    const [eng, presets] = await Promise.all([import('./viz/engine.js'), import('./viz/presets.js')]);
    if (mine !== gen || !isOpen) return;                    // shut while it loaded
    lib = { presets };
    const q = new URLSearchParams(location.search);
    const e = await eng.createEngine(root, source, { stats: STATS, forceFallback: q.get('vizfallback') === '1', tier: q.has('viztier') ? +q.get('viztier') : undefined, maxTier: q.has('viztier') ? +q.get('viztier') : undefined });
    if (mine !== gen || !isOpen) { e.dispose(); return; }   // a late engine is nobody's: let go of it
    e.setSoft(softPin); e.setMotion(motionPin); e.setDetail(detailPin); e.setPin(false); e.setSpark('off');
    if (labStored && typeof labStored === 'object') e.setLabAll(labStored);
    engine = e; worldKey = ''; scoreShown = null; scoreDirty = true;
    window.spacedubViz.engine = e;
    tick();
    if (LAB_OPEN && !phoneView()) openLab();
  } catch (e) {
    console.info('spacedub visualizer: could not start', e && e.message);
  }
}
// The Lab's drawer: made when first asked for, then shown and hidden.
async function openLab() {
  if (!engine || !root || phoneView()) return;
  if (lab) { lab.toggle(); return; }
  const mine = gen, e = engine;
  try {
    const m = await import('./viz/labui.js');
    if (mine !== gen || !isOpen || e !== engine || lab) return;
    lab = m.createLab(root, e, { store: LAB_KEY, onToggle: on => { const b = document.getElementById('vizLabBtn'); if (b) b.setAttribute('aria-pressed', String(on)); } });
    lab.open();
  } catch (x) { console.info('spacedub visualizer: no Lab', x && x.message); }
}
function onSize() { if (root) root.classList.toggle('phone', phoneView()); }
function close() {
  if (!isOpen) return;
  isOpen = false; gen++;
  removeEventListener('resize', onSize);
  if (firstBox) { firstBox.remove(); firstBox = null; }
  clearInterval(poll); clearTimeout(hideT);
  metersOn(false);
  if (WASM && SD.vizTap) SD.vizTap(false);
  inputs.analyser = null;
  document.removeEventListener('visibilitychange', onVis);
  if (wake) { wake.release().catch(() => {}); wake = null; }
  if (document.fullscreenElement === root) document.exitFullscreen().catch(() => {});
  // (What the Lab holds now is what the next opening starts from.)
  if (lab) { lab.dispose(); lab = null; try { labStored = JSON.parse(localStorage.getItem(LAB_KEY) || 'null'); } catch (x) {} }
  if (engine) { engine.dispose(); engine = null; }
  window.spacedubViz.engine = null;
  if (root) root.remove();
  root = null; bar = null; lib = null; scoreShown = null;
  for (const t of tracks) t.score = null;                   // nothing is kept for a closed layer
  document.documentElement.classList.remove('viz-open');
  if (focusWas && focusWas.focus && focusWas.isConnected) { try { focusWas.focus({ preventScroll: true }); } catch (e) {} }
}

// Keys: Esc and V shut it; nothing reaches the board underneath.
addEventListener('keydown', e => {
  const typing = /^(INPUT|TEXTAREA|SELECT)$/.test((e.target || {}).tagName || '');
  if (!isOpen) {
    if (!typing && !e.ctrlKey && !e.metaKey && !e.altKey && (e.key === 'v' || e.key === 'V') && !document.getElementById('askBox')) { e.preventDefault(); e.stopImmediatePropagation(); open(); }
    return;
  }
  if (e.key === 'Escape' || (!typing && (e.key === 'v' || e.key === 'V'))) { e.preventDefault(); close(); }
  else if (e.key === 'Tab') { wakeBar(); return; }
  if (!typing || e.key === 'Escape') e.stopImmediatePropagation();
}, true);

const css = el('style'); css.textContent = CSS; document.head.appendChild(css);
// The classic page's header: a pill beside BOARD.
const header = document.querySelector('header');
if (header) { const b = el('button', '', 'VIZ'); b.id = 'vizOpen'; b.title = 'The visualizer (V)'; b.onclick = open; header.appendChild(b); }

window.spacedubViz = { open, close, toggle: () => isOpen ? close() : open(), get isOpen() { return isOpen; }, engine: null, tracks, now: () => source.now(), openLab, get lab() { return lab; } };
// /?viz and /#viz open it with the page: a spare screen left running.
// And on a phone the page opens on it (Eli, 2027-01-02): the picture is the home page there, and BOARD is
// the way to the rest. Not at /board, which asks for the board by name.
if (/[?&]viz(&|=|$)/.test(location.search) || location.hash === '#viz' || (phoneView() && !/board(\.html)?\/?$/.test(location.pathname))) setTimeout(open, 0);
})();
