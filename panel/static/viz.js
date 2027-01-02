// The visualizer's door: the VIZ button, the layer it opens, and the
// bridge from this page's engine to the picture. One file for both pages
// (panel/static/index.html loads it; web/build-web.sh copies it beside
// web/app/index.html), like board.js.
//
// This file is small and always loaded. Everything that draws (Three.js,
// the director, the worlds: viz/) is imported when the layer is opened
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
let pin = 'auto', lookPin = 'auto', softPin = 0.5, motionPin = 1, detailPin = 1, compPin = false, sparkPin = 'off', lab = null, labStored = null;
// The Lab (viz/lab.js, viz/labui.js): the Optical Desk's tuning drawer. Its values are kept here and given to the
// engine when it starts, whether or not the drawer is ever opened; /?vizlab opens it with the visualizer.
const LAB_KEY = 'sd_viz_lab_v3', LAB_OPEN = /[?&]vizlab(=1|&|$)/.test(location.search);
const STATS = /[?&]vizstats(=1|&|$)/.test(location.search);
try { pin = localStorage.getItem('sd_viz_world') || 'auto'; lookPin = localStorage.getItem('sd_viz_look') || 'auto'; const sv = localStorage.getItem('sd_viz_soft2'); if (sv !== null && isFinite(+sv)) softPin = +sv;
  const mv = localStorage.getItem('sd_viz_motion'), dv = localStorage.getItem('sd_viz_detail');
  if (mv !== null && isFinite(+mv)) motionPin = +mv; if (dv !== null && isFinite(+dv)) detailPin = +dv;
  // (His best look had nothing floating over it: the sparks are off until chosen. A new name, so the old choice is not kept.)
  sparkPin = localStorage.getItem('sd_viz_spark3') || 'off';
  labStored = JSON.parse(localStorage.getItem(LAB_KEY) || 'null'); } catch (e) {}

const CSS = `
#vizRoot { position: fixed; inset: 0; z-index: 50; background: #030505; touch-action: none; overflow: hidden; }
#vizBar { position: absolute; left: 0; right: 0; top: 0; display: flex; flex-wrap: wrap; gap: 8px; align-items: center; padding: calc(10px + env(safe-area-inset-top)) 12px 18px;
  opacity: 0; pointer-events: none; transition: opacity .22s; background: linear-gradient(#000a, #0000); z-index: 2; }
#vizBar.on, #vizBar:focus-within { opacity: 1; pointer-events: auto; }
#vizBar button, #vizBar select { font: 600 11px/1 system-ui, sans-serif; letter-spacing: .1em; color: #dfe6e0; background: #ffffff14; border: 1px solid #ffffff2e; border-radius: 99px;
  padding: 9px 13px; min-height: 34px; cursor: pointer; -webkit-backdrop-filter: blur(8px); backdrop-filter: blur(8px); }
#vizBar select { max-width: 24vw; text-overflow: ellipsis; letter-spacing: .04em; }
#vizBar select option { background: #0b0d0c; color: #dfe6e0; }
#vizBar button:hover, #vizBar select:hover { background: #ffffff26; }
#vizBar .sp { flex: 1; }
#vizBar .ms { font: 500 10px/1 ui-monospace, monospace; color: #dfe6e099; white-space: nowrap; }
#vizBar input[type=range] { width: 14vw; max-width: 96px; min-width: 48px; accent-color: #9fc9b4; }
#vizBar label { display: flex; gap: 5px; align-items: center; font: 600 9px/1 system-ui, sans-serif; letter-spacing: .1em; color: #dfe6e0aa; text-transform: uppercase; }
#vizBar button[aria-pressed=true] { background: #9fc9b455; border-color: #9fc9b4; }
#vizStats { position: absolute; left: 10px; bottom: calc(10px + env(safe-area-inset-bottom)); margin: 0; font: 10px/1.35 ui-monospace, monospace; color: #cde; background: #0009; padding: 6px 8px; border-radius: 6px; white-space: pre-wrap; pointer-events: none; z-index: 2; max-width: 94vw; }
#vizOpen { font: 600 12px system-ui, sans-serif; letter-spacing: .08em; padding: 3px 10px; border-radius: 99px; border: 1px solid var(--line, #333); color: var(--dim, #999); background: none; cursor: pointer; margin-left: 6px; }
#vizOpen:hover { color: #46c08a; border-color: #46c08a; }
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

// Which world, and whose colours: the pinned one, or the loaded preset's;
// with the station on, its day turning into its night.
function choose() {
  if (!lib || !engine) return;
  const P = lib.presets, seed = scoreShown ? scoreShown.seed : 1, stn = st.station || {};
  const name = (st.preset || {}).name || 'e1';
  let sig = P.signatureOf(name, inputs.desk, seed);
  if (stn.on && stn.day && stn.night) {
    const a = P.signatureOf(stn.day, inputs.desk, seed), b = P.signatureOf(stn.night, inputs.desk, seed), mix = Math.max(0, Math.min(1, +stn.mix || 0));
    sig = a.world === b.world ? P.mixSignatures(a, b, Math.round(mix * 50) / 50) : mix < 0.5 ? a : b;
  }
  // (Auto is Flow for every preset: the preset's genre, which is the world
  // it used to have, leans Flow's moods and scenes.)
  const id = pin !== 'auto' ? pin : 'flow';
  const key = id + '|' + sig.world + '|' + sig.bg + sig.primary + sig.accent + '|' + (sig.mix || 0) + '|' + sig.twist;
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
  if (engine && active) held(active);
  choose();
  const pb = document.getElementById('vizPlay');
  // What a frame costs here, for saying so: nothing of it was ever measured on his screens.
  const ms = document.getElementById('vizMs');
  if (ms && engine && engine.webgl) {
    // The middle frame and the slow one in twenty, and the share that came late.
    const s = engine.stats();
    ms.textContent = s.tier + (s.direct ? ' ' + Math.round(100 * s.scale) + '%' : '') + ' ' + s.p50.toFixed(1) + '/' + s.p95.toFixed(1) + ' ms ' + (100 * s.missedShare).toFixed(1) + '% late';
    const box = document.getElementById('vizStats');
    if (box) box.textContent = engine.statsText();
  }
  if (pb) { const on = playing(); pb.textContent = on ? '\u25A0' : '\u25B6'; pb.setAttribute('aria-label', on ? 'Stop' : 'Start'); }
}

async function open() {
  if (isOpen) return;
  isOpen = true; compPin = false;
  const mine = ++gen;
  focusWas = document.activeElement;
  root = el('div'); root.id = 'vizRoot';
  root.setAttribute('role', 'application'); root.setAttribute('aria-label', 'Visualizer');
  bar = el('div'); bar.id = 'vizBar';
  const back = el('button', '', 'BOARD'); back.onclick = close; back.setAttribute('aria-label', 'Back to the board');
  const sel = el('select'); sel.id = 'vizWorld'; sel.setAttribute('aria-label', 'World');
  const play = el('button'); play.id = 'vizPlay';
  // The page's own button, with whatever it asks before it starts.
  play.onclick = () => { const b = document.getElementById('show'); if (b) b.click(); wakeBar(); };
  const full = el('button', '', '\u26F6'); full.setAttribute('aria-label', 'Full screen');
  full.onclick = () => { if (document.fullscreenElement) document.exitFullscreen(); else root.requestFullscreen().catch(() => {}); };
  const lsel = el('select'); lsel.id = 'vizLook'; lsel.setAttribute('aria-label', 'Look');
  const soft = el('input'); soft.id = 'vizSoft'; soft.type = 'range'; soft.min = '0'; soft.max = '1'; soft.step = '0.05'; soft.value = String(softPin); soft.setAttribute('aria-label', 'Softness'); soft.title = 'Softness';
  soft.oninput = () => { softPin = +soft.value; try { localStorage.setItem('sd_viz_soft2', String(softPin)); } catch (x) {} if (engine) engine.setSoft(softPin); wakeBar(); };
  // Three dials that are three decisions: how soft the forms, how much
  // moves, how much fine detail. And PIN, which holds the composition
  // (where the eye stands, what fills the frame) where it is.
  const dial = (id, name, min, max, get, set) => {
    const l = el('label', '', name), r = el('input'); r.id = id; r.type = 'range'; r.min = String(min); r.max = String(max); r.step = '0.05'; r.value = String(get()); r.setAttribute('aria-label', name); r.title = name;
    r.oninput = () => { set(+r.value); wakeBar(); };
    l.appendChild(r); return l;
  };
  const softL = el('label', '', 'soft'); softL.appendChild(soft);
  const motion = dial('vizMotion', 'motion', 0, 1.5, () => motionPin, v => { motionPin = v; try { localStorage.setItem('sd_viz_motion', String(v)); } catch (x) {} if (engine) engine.setMotion(v); });
  const detail = dial('vizDetail', 'detail', 0, 1.5, () => detailPin, v => { detailPin = v; try { localStorage.setItem('sd_viz_detail', String(v)); } catch (x) {} if (engine) engine.setDetail(v); });
  const pinB = el('button', '', 'PIN'); pinB.id = 'vizPin'; pinB.title = 'Hold this composition'; pinB.setAttribute('aria-pressed', 'false');
  pinB.onclick = () => { compPin = !compPin; pinB.setAttribute('aria-pressed', String(compPin)); if (engine) engine.setPin(compPin); wakeBar(); };
  // SHIFT: another mood and another scene, glided to from here.
  const shiftB = el('button', '', 'SHIFT'); shiftB.id = 'vizShift'; shiftB.title = 'Another mood and another scene';
  shiftB.onclick = () => { if (engine && engine.shift) engine.shift(); wakeBar(); };
  // What floats over the Optical Desk on the hats (his: "sparkles? confetti?",
  // and "try a few things and see what works"): each kind, to be compared.
  const spark = el('select'); spark.id = 'vizSpark'; spark.setAttribute('aria-label', 'Sparkles'); spark.title = 'What the hats throw over the Optical Desk';
  for (const [v, n] of [['off', 'Sparks: none'], ['mix', 'Sparks: motes + petals'], ['motes', 'Sparks: motes'], ['bokeh', 'Sparks: bokeh'], ['petals', 'Sparks: petals']]) spark.appendChild(new Option(n, v));
  spark.value = sparkPin; if (spark.value !== sparkPin) { sparkPin = 'off'; spark.value = 'off'; }
  spark.onchange = () => { sparkPin = spark.value; try { localStorage.setItem('sd_viz_spark3', sparkPin); } catch (x) {} if (engine) engine.setSpark(sparkPin); spark.blur(); wakeBar(); };
  // LAB: the Optical Desk's tuning drawer, beside the picture (his: "a bunch of debug dials"). Its module
  // is fetched the first time it is opened.
  const labB = el('button', '', 'LAB'); labB.id = 'vizLabBtn'; labB.title = 'The Optical Desk\'s tuning dials'; labB.setAttribute('aria-pressed', 'false');
  labB.onclick = () => { openLab(); wakeBar(); };
  bar.appendChild(back); bar.appendChild(sel); bar.appendChild(lsel); bar.appendChild(spark); bar.appendChild(softL); bar.appendChild(motion); bar.appendChild(detail); bar.appendChild(pinB); bar.appendChild(shiftB); bar.appendChild(labB); const ms = el('span', 'ms'); ms.id = 'vizMs'; ms.title = 'The quality tier, and a frame\'s milliseconds (16.7 is sixty a second)';
  bar.appendChild(el('span', 'sp')); bar.appendChild(ms); bar.appendChild(play);
  if (root.requestFullscreen) bar.appendChild(full);
  root.appendChild(bar);
  // /?vizstats: what is drawn at what size and what it costs, left on the
  // picture for reading out from a phone.
  if (STATS) { const box = el('pre'); box.id = 'vizStats'; root.appendChild(box); }
  document.body.appendChild(root);
  document.documentElement.classList.add('viz-open');
  root.addEventListener('pointermove', e => { if (e.pointerType === 'mouse') wakeBar(); });
  root.addEventListener('pointerup', e => { if (e.target.closest('#vizBar') || e.target.closest('#vizLab')) return; if (e.pointerType !== 'mouse' && bar.classList.contains('on')) bar.classList.remove('on'); else wakeBar(); });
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
    sel.appendChild(new Option('Auto (Flow, by the genre)', 'auto'));
    for (const w of presets.WORLDS) sel.appendChild(new Option(w.name, w.id));
    sel.value = pin; if (sel.value !== pin) { pin = 'auto'; sel.value = 'auto'; }
    sel.onchange = () => { pin = sel.value; try { localStorage.setItem('sd_viz_world', pin); } catch (e) {} worldKey = ''; choose(); sel.blur(); };
    const q = new URLSearchParams(location.search);
    const e = await eng.createEngine(root, source, { stats: STATS, forceFallback: q.get('vizfallback') === '1', tier: q.has('viztier') ? +q.get('viztier') : undefined, maxTier: q.has('viztier') ? +q.get('viztier') : undefined });
    if (mine !== gen || !isOpen) { e.dispose(); return; }   // a late engine is nobody's: let go of it
    lsel.appendChild(new Option('Looks: each in turn', 'auto'));
    e.looks.forEach((n, i) => lsel.appendChild(new Option(n, String(i))));
    lsel.value = lookPin; if (lsel.value !== lookPin) { lookPin = 'auto'; lsel.value = 'auto'; }
    const setLook = () => e.setLook(lookPin === 'auto' ? -1 : +lookPin);
    lsel.onchange = () => { lookPin = lsel.value; try { localStorage.setItem('sd_viz_look', lookPin); } catch (x) {} setLook(); lsel.blur(); };
    setLook(); e.setSoft(softPin); e.setMotion(motionPin); e.setDetail(detailPin); e.setPin(compPin); e.setSpark(sparkPin);
    if (labStored && typeof labStored === 'object') e.setLabAll(labStored);
    engine = e; worldKey = ''; scoreShown = null; scoreDirty = true;
    window.spacedubViz.engine = e;
    tick();
    if (LAB_OPEN) openLab();
  } catch (e) {
    console.info('spacedub visualizer: could not start', e && e.message);
  }
}
// The Lab's drawer: made when first asked for, then shown and hidden.
async function openLab() {
  if (!engine || !root) return;
  if (lab) { lab.toggle(); return; }
  const mine = gen, e = engine;
  try {
    const m = await import('./viz/labui.js');
    if (mine !== gen || !isOpen || e !== engine || lab) return;
    lab = m.createLab(root, e, { store: LAB_KEY, onToggle: on => { const b = document.getElementById('vizLabBtn'); if (b) b.setAttribute('aria-pressed', String(on)); } });
    lab.open();
  } catch (x) { console.info('spacedub visualizer: no Lab', x && x.message); }
}
function close() {
  if (!isOpen) return;
  isOpen = false; gen++;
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
if (/[?&]viz(&|=|$)/.test(location.search) || location.hash === '#viz') setTimeout(open, 0);
})();
