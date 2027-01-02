// The board: the one view of the machine (Eli, 2026-12-30: "make it 1
// view only"). On a wide screen it is the whole machine as a desk with
// knobs, faders, lamps, meters and two small screens. On a phone it is
// the same screens and buttons over a list of the modules and the strips,
// each of which opens at a size for a thumb. It covers the page (the same
// page, so the same engine) from the moment the page loads; what the
// board does not draw itself (output, recording, calibrate) is the page's
// own section, shown in a sheet over the board. ?panel in the address
// leaves the old page as it was.
//
// One file for both pages: panel/static/index.html loads it from the
// panel, and web/build-web.sh copies it beside web/app/index.html.
//
// It shows and it plays. Every knob, fader and switch follows the engine,
// and every one answers a hand: drag a knob or a fader up and down (Shift
// for a fine hand), turn the wheel over it, press a lamp, hold a throw. A
// hand sets the parameter through the page's own P(), and the big buttons
// press the page's own. A module's title or a strip's name opens a closer
// look at it, with every name, value and what it does; / finds a control
// by name and ? is the help.
//
// How it knows every dial: the page builds each control with ctl() and
// toggle() inside build(). This file wraps those three, so it sees every
// control the page makes, with its name, its range and the group it went
// into, and lays the same controls out again as hardware. A dial added to
// the page turns up here by itself. It redraws through the page's own
// reg(), so a knob moves when the page's slider would.
(function () {
'use strict';
if (typeof build !== 'function' || typeof ctl !== 'function' || typeof toggle !== 'function' || typeof reg !== 'function') return;

// ---- what the page builds ----
let cat = [];
const ctl0 = window.ctl, toggle0 = window.toggle, build0 = window.build, meters0 = window.meters;
window.ctl = function (parent, key, label, unit, log) {
  if ((st.spec || {})[key]) cat.push({ parent, key, label, unit, log: !!log });
  return ctl0.apply(this, arguments);
};
window.toggle = function (parent, key, label, onTxt, offTxt, lit) {
  cat.push({ parent, key, label, sw: true, lit: !!lit });
  return toggle0.apply(this, arguments);
};
window.build = function () {
  const was = builtFor, keep = cat;
  cat = [];
  const r = build0.apply(this, arguments);
  if (builtFor === was) cat = keep;          // nothing was rebuilt
  else {
    hooked = new Set();                      // the page threw its redraws away, and ours with them
    if (root) { try { layout(); } catch (e) { console.error('board', e); } }
  }
  return r;
};
let meterV = null;
const hist = [];   // the output's peak and the sub's level, ten a second, for the picture
window.meters = function (v) {
  meterV = v;
  hist.push([v[0], v[2]]); if (hist.length > 300) hist.shift();
  if (open) drawMeters();
  return meters0.apply(this, arguments);
};

// The page's groups, as modules, in four bays: what is played, how the
// track is told, how it sounds, and what comes from outside. A module's
// colour is its bay's. A group this list does not know goes into "More",
// so nothing the page has is left off the board.
const BAYS = {
  riddim: ['The riddim', '#f0a63a', 'what is played'],
  show: ['The show', '#5aa9f5', 'how the track is told'],
  sound: ['The sound', '#4fd1c5', 'how it sounds'],
  outside: ['From outside', '#ff8fb0', 'your voice and the headlines'],
  desk: ['The desk', '#b9d86a', 'the effects and the mix'],
};
const DIALS = [
  ['Tempo & form', ['dForm', 'dFormSw'], 'riddim'], ['Bass', ['dBass', 'dBassSw'], 'riddim'], ['Bass style', [], 'riddim'],
  ['Chords & melody', ['dChords', 'dChordsSw'], 'riddim'], ['Drums & groove', ['dDrums'], 'riddim'], ['The break', ['dBreak', 'dBreakSw'], 'riddim'],
  ['Conductor', ['cBias', 'dCond', 'dCondSw'], 'show'], ['Builds & drops', ['dBuild'], 'show'], ['Story', ['dStory'], 'show'], ['Visitors', ['dVisit'], 'show'],
  ['Tone', ['dTone'], 'sound'], ['Space', ['dSpace', 'dSpaceSw'], 'sound'], ['Phaser', ['dPhase'], 'sound'],
  ['Your voice', ['oMicSw', 'oMicCtl'], 'outside'], ['Headlines', ['oNewsSw', 'oNewsCtl'], 'outside'],
];
// Groups of the page that are left off the board: the day's lean on the
// keys (Eli, 2026-12-29: it does not need to be here).
const LEFT_OFF = ['oLeanSw'];
const RACK = [
  ['Tape echo', ['kEcho'], 'desk'], ['Echo time', [], 'desk'], ['Spring', ['kSpring'], 'desk'], ['Chamber', ['kChamber'], 'desk'],
  ['Bus', ['kBus', 'dRide', 'dMix', 'dMixSw'], 'desk'], ['Room tone', ['kRoom'], 'desk'], ['Tape', [], 'desk'],
];
const SEND = { echo: '#f0a63a', spring: '#8bd450', chamber: '#5aa9f5' };
const SHORT = { 'echo.head2': 'Head 2 level', 'echo.head2_ratio': 'Head 2 time', 'echo.smear': 'Time smear', 'echo.run_fb': 'Runaway feedback', 'bus_sweep': 'Sweep' };
const VIS = { perc: /hand drums|\bperc\b/ };
const STRIP_KEY = /^(fader|hpf|mute|pre|send_\w+|throw_\w+)$/;
// The strips by what they carry, with a name over each run of them.
const VISITORS = ['melodica', 'horn', 'perc', 'sigh', 'siren', 'drone'];
const GROUP = { band: 'BAND', vis: 'VISITORS', out: 'OUTSIDE', tape: 'TAPE', room: '', fx: 'RETURNS' };
const stripKind = n => FX.includes(n) ? 'fx' : n === 'room' ? 'room' : TAPE.includes(n) ? 'tape' : OUTSIDE[n] ? 'out' : VISITORS.includes(n) ? 'vis' : 'band';
// The echo's time as a note of the bar, as the page's Dub pads have it.
const DIVS = [['1/4', 1], ['1/8 dot', 0.75], ['1/4 trip', 2 / 3], ['1/8', 0.5], ['1/8 trip', 1 / 3], ['1/16', 0.25]];
// A dial that chooses between things: at the bottom of its turn it is
// still choosing one, so it is not drawn as "at nothing".
const CHOOSES = /^Which | is$| is in$| goes$| covers$|^Key change is|pitch$/;

const el = (tag, cls, txt) => { const e = document.createElement(tag); if (cls) e.className = cls; if (txt !== undefined) e.textContent = txt; return e; };
const clamp = x => Math.max(0, Math.min(1, x));
const fullName = c => (c.label || '').split(': ')[0].replace(/:\s*$/, '').trim() || c.key;
const shortName = c => SHORT[c.key] || (c.label || '').split(':')[0].replace(/\s*\(.*$/, '').trim() || c.key;
const hint = c => { const h = c.label && c.label.includes(': ') ? c.label.slice(c.label.indexOf(': ') + 2).trim() : ''; return h ? h[0].toUpperCase() + h.slice(1) : ''; };
const txt = id => { const e = $(id); return e ? e.textContent : ''; };
const put = (node, t) => { if (node.textContent !== t) node.textContent = t; };
const press = id => () => { const b = $(id); if (b && !b.disabled) b.click(); };

// ---- redraws ----
// Two sets of controls can be up at once: the desk (M) and a closer look
// at one module or one strip (F). Each control joins the set that is
// being built, and a closer look takes its own away when it shuts. One
// redraw is given to the page for each parameter, whoever wants it.
let root = null, open = false, quiet = false, recent = [], batch = [], batchT = 0;
let phone = false;   // a narrow or upright window: the list, not the desk
const M = { binds: [], ticks: [] }, F = { binds: [], ticks: [], lv: null };
let cx = M, hooked = new Set();
const subs = {};
function bind(key, fn) {
  (subs[key] = subs[key] || new Set()).add(fn);
  cx.binds.push([key, fn]);
  if (!hooked.has(key)) { hooked.add(key); reg(key, () => { if (open && subs[key]) subs[key].forEach(f => f()); }); }
}
function release(c) { c.binds.forEach(([k, f]) => { if (subs[k]) subs[k].delete(f); }); c.binds = []; c.ticks = []; }
const live = fn => cx.ticks.push(fn);   // done five times a second, with what is going on
function touched(node, key) {
  if (quiet) return;
  node.classList.add('hot');
  clearTimeout(node._hot);
  node._hot = setTimeout(() => node.classList.remove('hot'), 900);
  if (node._close) return;   // the closer look's copy: the desk's own has said it
  batch.push(key);
  if (!batchT) batchT = setTimeout(() => {
    batchT = 0;
    const b = batch; batch = [];
    if (b.length > 8) recent.unshift({ txt: b.length + ' controls moved at once' });
    else b.forEach(k => { recent = recent.filter(r => r.key !== k); recent.unshift({ key: k }); });
    recent.length = Math.min(recent.length, 4);
  }, 40);
}
function valText(k) {
  const v = dk[k];
  if (v === undefined) return '';
  if (/\.throw_\w+$/.test(k)) return v > 0.5 ? 'thrown' : 'let go';
  try { return dialVal(k, v); } catch (e) { return String(v); }
}
function nameText(k) {
  const m = k.match(/^(.+)\.throw_(\w+)$/);
  if (m) return stripName(m[1]) + ': into the ' + m[2];
  const q = k.match(/^(.+)\.(mute|pre)$/);
  if (q) return stripName(q[1]) + (q[2] === 'mute' ? '' : ': sends');
  try { return dialName(k); } catch (e) { return k; }
}

// The label by the hand: the name and the value of the control under the
// pointer, and of the one being held, as it moves; then what it does, and
// whose it is just now. `info` is a parameter (`key`), or a `title` and a
// `val` for a key that is not one.
let tip = null, tipAt = null, tipsOn = true;
try { tipsOn = localStorage.getItem('sd_board_tips') !== '0'; } catch (e) {}
const OUTS = [['oSpeakers', 'Speakers'], ['oPhone', 'Phone only'], ['oBoth', 'Both'], ['oKitchen', 'Kitchen only'], ['oOff', 'Silence']];
// What kind of dial a parameter is, as the engine says: 2 moves the
// timetable (the music jumps to another riddim), 1 writes the riddim (the
// pattern changes as it plays), 0 is sound. The first two are marked.
const kindOf = key => (st.kinds || {})[key] || 0;
const KIND_TIP = ['', 'Writes the riddim: the pattern changes as it plays.', 'Moves the timetable: the music jumps to another riddim.'];
function kindMark(box, key) {
  const k = kindOf(key);
  if (k) box.classList.add('k' + k);
  return box;
}
function tipShow(node, info) { tipAt = Object.assign({ node }, info); tipDraw(); }
function tipHide(node) { if (tipAt && (!node || tipAt.node === node) && !tipAt.stay) { tipAt = null; tipDraw(); } }
function tipDraw() {
  if (!tip) return;
  const on = !!tipAt && open && (tipsOn || !!tipAt.stay);
  tip.classList.toggle('on', on);
  if (!on) return;
  const { node, key, title, val, more, how } = tipAt;
  if (!node.isConnected) { tipAt = null; tip.classList.remove('on'); return; }
  const [tName, tVal, tMore, tWho, tHow] = tip.children;
  put(tName, title !== undefined ? title : nameText(key).replace(/:\s*$/, ''));
  put(tVal, val !== undefined ? val : key ? valText(key) : '');
  put(tMore, more || '');
  const k = key ? kindOf(key) : 0;
  tip.className = 'bd-tip on' + (k ? ' k' + k : '');
  put(tWho, [key ? KIND_TIP[k] : '',
    key && mine.has(key) ? 'In your hands: the conductor leaves it alone until GIVE BACK.' : '',
    key && leans.has(key) && !mine.has(key) ? 'Leaning on this track (Between tracks): the preset has it elsewhere, and it goes back when the next track starts.' : ''].filter(Boolean).join(' '));
  put(tHow, how || '');
  const r = node.getBoundingClientRect(), w = tip.offsetWidth, h = tip.offsetHeight;
  tip.style.left = Math.max(4, Math.min(innerWidth - w - 4, r.left + r.width / 2 - w / 2)) + 'px';
  tip.style.top = (r.top - h - 8 < 4 ? r.bottom + 8 : r.top - h - 8) + 'px';
}
function hover(node, info) {
  node.addEventListener('mouseenter', () => { if (!phone && (!tipAt || !tipAt.stay)) tipShow(node, info); });
  node.addEventListener('mouseleave', () => tipHide(node));
}
const HOW_TURN = 'Drag up or down \u00b7 Shift: fine \u00b7 wheel \u00b7 double click: as the preset has it';
// In your hands: a control the conductor was playing, taken by a hand,
// here or on the phone. The engines name them in `cond.hands`. An engine
// from before that only says how many there are, and then this is a best
// guess: when the number goes up, the controls touched last are the ones
// marked, and every mark goes when the number is back to nought.
const mine = new Set(), boxes = {}, home = {};
let cands = [], ovWas = 0, handsWas = null;
const each = fn => { for (const k in boxes) { boxes[k] = boxes[k].filter(b => b.isConnected); boxes[k].forEach(b => fn(b, k)); } };
function markMine() { each((b, k) => { b.classList.toggle('mine', mine.has(k)); b.classList.toggle('lean', leans.has(k) && !mine.has(k)); }); }
// Leaning on this track: a dial that Between tracks (`x_between`) has moved
// a little away from the preset for the riddim in play. The engines name
// them in `cond.lean`. Ringed in amber where a hand's is white: it goes
// back, or leans another way, when the next track starts.
const leans = new Set();
let leanWas = '';
const markLean = markMine;
setInterval(() => {
  const named = (st.cond || {}).lean || '';
  if (named === leanWas) return;
  leanWas = named; leans.clear(); named.split(',').filter(Boolean).forEach(k => leans.add(k)); markLean();
}, 300);
function took(key) {
  if (mine.has(key) || !dk.cond_auto || !(st.band || {}).playing) return;
  cands = cands.filter(c => c.key !== key);
  cands.push({ key, t: Date.now() });
}
setInterval(() => {
  const n = (st.cond || {}).overrides || 0, named = (st.cond || {}).hands;
  // An engine that names them (cond.hands) is believed; the guess is for
  // one that does not yet.
  if (typeof named === 'string') {
    if (named !== handsWas) { handsWas = named; mine.clear(); named.split(',').filter(Boolean).forEach(k => mine.add(k)); markMine(); }
    cands = []; ovWas = n;
    return;
  }
  handsWas = null;
  cands = cands.filter(c => Date.now() - c.t < 8000);
  if (n > ovWas && cands.length) { cands.slice(ovWas - n).forEach(c => mine.add(c.key)); cands = []; markMine(); }
  if (!n && mine.size) { mine.clear(); markMine(); }
  ovWas = n;
}, 150);
// Back to the preset: a double click asks the engine what has changed
// since the preset was saved (the page's own list), and puts this one
// control back to what the preset has.
let back = null, backN = 0, movedAt = 0;
const changes0 = window.renderChanges;
window.renderChanges = function (m) {
  if (back) {
    const { node, key } = back, row = (m.changes || []).find(r => r[0] === key);
    back = null;
    if (row) { P(key, row[2]); draw(key); took(key); }
    const note = row ? 'back to ' + valText(key) : m.total > (m.changes || []).length ? 'not in the engine\'s list' : 'already as the preset has it';
    const n = ++backN;
    tipShow(node, { key, val: note }); tipAt.stay = true;
    setTimeout(() => { if (n === backN && tipAt && tipAt.node === node) { tipAt = null; tipDraw(); } }, 1400);
  }
  return changes0.apply(this, arguments);
};
function reset(node, key) {
  node._back = () => {
    back = { node, key };
    send({ cmd: 'preset_changes' });
    setTimeout(() => { if (back && back.node === node) back = null; }, 2000);
  };
  node.addEventListener('dblclick', e => {
    e.preventDefault();
    // Two short pulls on a control are not a double click.
    if (Date.now() - movedAt < 600) return;
    node._back();
  });
  // A finger gets no dblclick from a control it can drag: two taps that
  // did not move, inside four tenths of a second, are counted here.
  let down = null, tapped = 0;
  node.addEventListener('pointerdown', e => { if (e.pointerType !== 'mouse') down = { t: Date.now(), x: e.clientX, y: e.clientY }; });
  node.addEventListener('pointerup', e => {
    if (e.pointerType === 'mouse' || !down) return;
    const still = Date.now() - down.t < 300 && Math.hypot(e.clientX - down.x, e.clientY - down.y) < 8;
    down = null;
    if (!still) { tapped = 0; return; }
    if (Date.now() - tapped < 400) { tapped = 0; node._back(); } else tapped = Date.now();
  });
}

// A hand on a control. Dragged up and down (Shift for a fine hand), it
// sets the parameter through the page's own P(), so the engine, the
// page's slider and this control all move together. While it is held the
// engine's word for it is not drawn, as with the page's sliders. The
// wheel moves it a hundredth of its turn a notch (Shift: a fifth of
// that), but not a dial of the timetable: a stray wheel there would send
// the music to another riddim.
function grab(box, key, toX, toV, redraw, span) {
  box.classList.add('bd-live');
  box.style.touchAction = 'none';
  box.addEventListener('pointerdown', e => {
    if (e.button || dk[key] === undefined || box.classList.contains('grab')) return;
    e.preventDefault();
    clearTimeout(box._free);
    let x = toX(dk[key]), y = e.clientY, last = 0, v;
    const len = span ? span() : 170;
    try { box.setPointerCapture(e.pointerId); } catch (err) {}
    box._held = true; box.classList.add('grab');
    tipShow(box, { key }); tipAt.stay = true;
    const move = ev => {
      x = clamp(x + (y - ev.clientY) / len * (ev.shiftKey ? 0.15 : 1)); y = ev.clientY;
      v = toV(x); movedAt = Date.now();
      dk[key] = v; redraw(true); tipDraw();
      if (!last) took(key);
      if (Date.now() - last > 40) { last = Date.now(); P(key, v); draw(key); tick(); }
    };
    const end = () => {
      box.removeEventListener('pointermove', move);
      ['pointerup', 'pointercancel', 'lostpointercapture'].forEach(n => box.removeEventListener(n, end));
      if (v !== undefined) { P(key, v); draw(key); }
      box.classList.remove('grab');
      if (tipAt && tipAt.node === box) { tipAt.stay = false; if (phone || !box.matches(':hover')) tipHide(box); else tipDraw(); }
      box._free = setTimeout(() => { box._held = false; redraw(); }, 400);
    };
    box.addEventListener('pointermove', move);
    ['pointerup', 'pointercancel', 'lostpointercapture'].forEach(n => box.addEventListener(n, end));
  });
  // A step of so many hundredths of the turn: the wheel's, and the arrow keys'.
  box._step = (n, fine) => {
    if (dk[key] === undefined || box._held) return;
    // (A dial that picks a bass style goes a whole style at a step.)
    const v = /^feel_bass_[bc]$/.test(key) ? Math.max(toV(0), Math.min(toV(1), Math.round(dk[key]) + Math.sign(n)))
      : toV(clamp(toX(dk[key]) + n * (fine ? 0.002 : 0.01)));
    movedAt = Date.now();
    took(key); P(key, v); draw(key);
    if (!tipAt || !tipAt.stay) tipShow(box, tipAt && tipAt.node === box ? tipAt : { key });
  };
  box.addEventListener('wheel', e => {
    if (dk[key] === undefined || box._held) return;
    e.preventDefault();
    if (kindOf(key) === 2) return;
    const d = (e.deltaY || e.deltaX) * (e.deltaMode === 1 ? 33 : 1);
    box._step(-Math.max(-3, Math.min(3, d / 100)), e.shiftKey);
  }, { passive: false });
}
// Where a control lives: its module or its strip, for a closer look at it
// (a click of the other button, and Enter in the search).
let curMod = -1, curStrip = -1;
function place(box, key) {
  (boxes[key] = boxes[key] || []).push(box);
  if (cx !== M) { box._close = true; return; }
  const at = curMod >= 0 ? ['mod', curMod] : curStrip >= 0 ? ['strip', curStrip] : null;
  if (!at) return;
  if (!home[key] || at[0] === 'mod') home[key] = at;
  box.addEventListener('contextmenu', e => { e.preventDefault(); focusOpen(at[0], at[1], key); });
}
// A knob for one parameter: a pointer and a lit arc. A parameter that
// goes both ways from nought is lit from the middle. One that is at
// nothing is drawn dim, so that what the preset uses stands out.
function knob(c, cls) {
  const sp = (st.spec || {})[c.key];
  const box = el('div', 'bd-k ' + (cls || ''));
  const ring = el('div', 'bd-ring'), cap = el('div', 'bd-cap');
  cap.appendChild(el('i'));
  ring.appendChild(cap); box.appendChild(ring);
  if (c.label !== undefined && !cls) box.appendChild(el('label', '', shortName(c)));
  if (!sp) { box.classList.add('none'); return box; }
  const [lo, hi] = sp, log = c.log && lo > 0;
  const toX = v => clamp(log ? Math.log(Math.max(v, lo) / lo) / Math.log(hi / lo) : (v - lo) / (hi - lo));
  const toV = x => log ? lo * Math.pow(hi / lo, x) : lo + (hi - lo) * x;
  // Lit from the middle where the range is the same both ways from nought
  // (a lean, a shift), from the top where nought is the top (a duck in
  // dB), and from the bottom otherwise: a send at "off" has no arc.
  const zero = !log && lo < 0 && Math.abs(lo + hi) < 1e-6 ? 0.5 : !log && lo < 0 && hi === 0 ? 1 : 0;
  const chooses = CHOOSES.test(fullName(c));
  let last = null;
  const redraw = mine => {
    const v = dk[c.key];
    if (v === undefined || (ring._held && !mine)) return;
    const x = Math.round(toX(v) * 500) / 500;
    if (x === last) return;
    box.style.setProperty('--r', x);
    box.style.setProperty('--a', Math.min(x, zero));
    box.style.setProperty('--b', Math.max(x, zero));
    box.classList.toggle('nil', !chooses && Math.abs(x - zero) < 0.004);
    if (last !== null) touched(box, c.key);
    last = x;
  };
  bind(c.key, redraw);
  grab(ring, c.key, toX, toV, redraw);
  reset(ring, c.key);
  hover(ring, { key: c.key, more: hint(c), how: HOW_TURN });
  place(box, c.key);
  return box;
}
// A lamp for a switch: a press turns it over. A held one (a throw, the
// runaway) is on for as long as it is held.
function lamp(key, label, cls, colour, held, more) {
  const box = el('div', 'bd-k bd-sw bd-live ' + (cls || ''));
  const l = el('div', 'bd-led');
  if (colour) l.style.setProperty('--c', colour);
  box.appendChild(l);
  if (label) box.appendChild(el('label', '', label));
  let last = null;
  bind(key, () => {
    const on = dk[key] > 0.5;
    if (on === last) return;
    l.classList.toggle('on', on); box.classList.toggle('nil', !on);
    if (last !== null) touched(box, key);
    last = on;
  });
  if (held) hold(box, () => { P(key, 1); draw(key); }, () => { P(key, 0); draw(key); });
  else box.onclick = () => { P(key, dk[key] > 0.5 ? 0 : 1); draw(key); took(key); tick(); };
  hover(box, { key, more, how: held ? 'Hold it down' : 'Press to turn it over' });
  if (held) { (boxes[key] = boxes[key] || []).push(box); if (cx !== M) box._close = true; } else place(box, key);
  return box;
}
// A button that does one thing when it is pressed.
function push(label, fn, info) {
  const box = el('div', 'bd-k bd-push bd-live');
  box.appendChild(el('div', 'bd-key'));
  box.appendChild(el('label', '', label));
  box.addEventListener('pointerdown', e => { if (e.button || box.classList.contains('off')) return; e.preventDefault(); fn(); box.classList.add('hot'); setTimeout(() => box.classList.remove('hot'), 300); });
  if (info) hover(box, Object.assign({ title: label }, info));
  return box;
}
// One of a row of small keys of which one is lit (the bass's styles, the
// echo's times). In a closer look it has what it is written under it.
function skey(cls, name, what, fn) {
  const b = el('div', 'bd-k bd-skey bd-live ' + cls);
  b.appendChild(el('label', '', name));
  if (what && cx === F) b.appendChild(el('small', '', what));
  b.onclick = () => { if (!b.classList.contains('off')) { fn(); tick(); } };
  return b;
}
function fader(key) {
  const sp = (st.spec || {})[key];
  const box = el('div', 'bd-fader');
  const cap = el('div', 'bd-fcap');
  const lv = el('div', 'bd-lv'); lv.appendChild(el('i'));
  box.appendChild(el('div', 'bd-slot')); box.appendChild(lv); box.appendChild(cap);
  box._lv = lv.firstChild;
  if (!sp) return box;
  const [lo, hi] = sp;
  const toX = v => clamp((v - lo) / (hi - lo));
  box.style.setProperty('--z', toX(0));   // where 0 dB is: a line across the slot
  let last = null;
  const redraw = mine => {
    const v = dk[key];
    if (v === undefined || (box._held && !mine)) return;
    const x = Math.round(toX(v) * 500) / 500;
    if (x === last) return;
    box.style.setProperty('--x', x);
    if (last !== null) touched(box, key);
    last = x;
  };
  bind(key, redraw);
  // The cap follows the hand at the hand's own speed.
  grab(box, key, toX, x => lo + (hi - lo) * x, redraw, () => Math.max(40, box.getBoundingClientRect().height - 13));
  reset(box, key);
  hover(box, { key, how: HOW_TURN });
  place(box, key);
  return box;
}

// What the board does not draw is the page's own: each of these is a
// part of the page, shown in a sheet over the board (sheetOpen).
// One with a fifth word has no button of its own: it is a line at the
// bottom of that sheet (Calibrate, under Listen: his word, 2026-12-30,
// "it doesnt need its own button. im calibrated").
const SHEETS = [
  ['listen', 'LISTEN', 'Listen: output, presets, marks', 'Where the sound goes, the main volume, saving and deleting presets, a mark with a note. Calibrate is at its bottom.'],
  ['outside', 'OUTSIDE', 'From outside: your voice, the headlines', 'Record your voice, the recordings kept, and the headlines.'],
  ['station', 'STATION', 'Station: two presets and the clock', 'The station: a preset for the day, one for the night, how long the turn between them takes, and its switch.'],
  ['cal', 'CALIBRATE', 'Calibrate', 'Test tones for the room, behind their lock.', 'listen'],
];

// ---- the frame: built once ----
const S = { rowN: 0 };   // the parts that are redrawn
function vu(name) {
  // -40 to +3 dB across 100 degrees.
  const ang = d => -50 + (Math.max(-40, Math.min(3, d)) + 40) / 43 * 100;
  const pt = (d, r) => { const a = ang(d) * Math.PI / 180; return [(60 + r * Math.sin(a)).toFixed(1), (80 - r * Math.cos(a)).toFixed(1)]; };
  let s = '<svg viewBox="0 0 120 66"><rect width="120" height="66" rx="3" class="bd-vuface"/>';
  const [ax, ay] = pt(-40, 60), [bx, by] = pt(0, 60), [cx2, cy] = pt(3, 60);
  s += `<path d="M${ax} ${ay} A60 60 0 0 1 ${bx} ${by}" class="bd-vuarc"/><path d="M${bx} ${by} A60 60 0 0 1 ${cx2} ${cy}" class="bd-vuarc red"/>`;
  for (const d of [-40, -30, -20, -10, -6, -3, 0, 3]) {
    const [x1, y1] = pt(d, 56), [x2, y2] = pt(d, 64), [tx, ty] = pt(d, 49);
    s += `<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" class="bd-vutick${d >= 0 ? ' red' : ''}"/><text x="${tx}" y="${ty}" class="bd-vunum${d >= 0 ? ' red' : ''}">${d > 0 ? '+' + d : Math.abs(d)}</text>`;
  }
  s += `<text x="60" y="58" class="bd-vuname">${name}</text><line x1="60" y1="80" x2="60" y2="18" class="bd-needle"/><rect y="62" width="120" height="4" class="bd-vulip"/></svg>`;
  const box = el('div', 'bd-vu'); box.innerHTML = s;
  const n = box.querySelector('.bd-needle'), num = el('div', 'bd-vuread', '\u2212\u221e');
  box.appendChild(num);
  return { box, num, name: box.querySelector('.bd-vuname'), set: d => { n.style.transform = 'rotate(' + ang(d).toFixed(1) + 'deg)'; } };
}
function ladder(n, cls) {
  const box = el('div', 'bd-ladder ' + (cls || '')), leds = [];
  for (let i = 0; i < n; i++) { const l = el('i'); leds.push(l); box.appendChild(l); }
  return { box, set: k => leds.forEach((l, i) => l.classList.toggle('on', i < k)), one: k => leds.forEach((l, i) => l.classList.toggle('on', i === k)) };
}
function button(label, cls, fn, more) {
  const b = el('div', 'bd-btn ' + (cls || ''));
  b.appendChild(el('i')); b.appendChild(el('span', '', label));
  b.onclick = () => { if (!b.classList.contains('off')) fn(); };
  if (more) hover(b, { title: label, more });
  return b;
}
// A small flat key on a plate: Find, Help, the presets' keys.
function flat(label, fn, more, led) {
  const b = el('div', 'bd-back');
  if (led) b.appendChild(el('i', 'bd-led'));
  b.appendChild(el('span', '', label));
  b.onclick = () => { if (!b.classList.contains('off')) fn(); };
  if (more) hover(b, typeof more === 'function' ? { title: label, get more() { return more(); } } : { title: label, more });
  return b;
}

function frame() {
  const css = el('style'); css.textContent = CSS; document.head.appendChild(css);
  root = el('div'); root.id = 'board';
  const stage = S.stage = el('div', 'bd-stage');
  root.appendChild(stage);

  // The top: name, buttons, two screens, meters.
  const top = el('div', 'bd-top');
  const brand = el('div', 'bd-plate bd-brand');
  brand.innerHTML = '<div class="bd-brow"><div class="bd-logo">SPACEDUB</div></div><div class="bd-sub">DUB MACHINE &middot; MODEL 1</div>';
  // The visualizer (viz.js), from the very top of the board.
  // (Easy to find, at his word, 2027-01-02: a bar of the picture's own colours under the name, the one
  // thing on the board that is not the board's grey. On a phone it is the pill beside the name.)
  const viz = el('button', 'bd-viz'); viz.id = 'bdVizOpen'; viz.type = 'button'; viz.title = 'The visualizer: the music as a moving painting (V)';
  viz.setAttribute('aria-label', 'Visualizer');
  viz.innerHTML = '<span class="w">VISUALIZER</span><span class="n">VIZ</span>';
  viz.onclick = () => { if (window.spacedubViz) window.spacedubViz.open(); };
  brand.firstChild.appendChild(viz);
  S.engine = el('div', 'bd-eng'); S.engine.appendChild(el('i', 'bd-led')); S.engineTxt = el('span'); S.engine.appendChild(S.engineTxt);
  // The engine's lamp is the page's power button (Listen tab), where the page has one.
  S.engine.onclick = () => { if (S.engine.classList.contains('can')) press('power')(); };
  brand.appendChild(S.engine);
  // Where the sound goes: the page's own output buttons, as one selector.
  S.outBox = el('div', 'bd-out'); S.outBox.appendChild(el('span', '', 'OUTPUT'));
  S.out = el('select'); S.outBox.appendChild(S.out);
  // Only a press on the selector chooses: a key or the wheel over it while
  // it has the focus must not put the band on the speakers.
  S.out.addEventListener('pointerdown', () => { S.out._armed = true; });
  S.out.addEventListener('keydown', e => { if (!S.out._armed && e.key !== 'Tab') { e.preventDefault(); S.out.blur(); } });
  S.out.addEventListener('wheel', e => { e.preventDefault(); S.out.blur(); }, { passive: false });
  S.out.addEventListener('blur', () => { S.out._armed = false; });
  S.out.onchange = () => {
    const ok = S.out._armed; S.out._armed = false;
    if (ok) { press(S.out.value)(); S.out._hold = Date.now() + 3000; }
    S.out.blur();
  };
  brand.appendChild(S.outBox);
  const foot = el('div', 'bd-foot');
  foot.appendChild(flat('FIND  /', () => findOpen(), 'Type a few letters of a name: the controls that match stay lit and the rest go dim. Enter takes a closer look at the first.'));
  foot.appendChild(flat('HELP  ?', () => helpShow(!helpOn), 'How to play the board, how to read it, and every key.'));
  S.tips = flat('TIPS', () => { tipsOn = !tipsOn; try { localStorage.setItem('sd_board_tips', tipsOn ? '1' : '0'); } catch (e) {} tipDraw(); tick(); }, 'The label by the pointer, on or off.', true);
  S.tips.classList.add('bd-tips');
  foot.appendChild(S.tips);
  SHEETS.forEach(([id, name, , more, under]) => { if ($(id) && !under) foot.appendChild(flat(name, () => sheetOpen(id), more)); });
  brand.appendChild(foot);
  top.appendChild(brand);

  const tr = el('div', 'bd-plate bd-transport');
  S.start = button('START', 'big go', press('show'));
  S.hold = button('HOLD', 'amber', press('bHold'), 'Keeps this riddim going round until it is let go.');
  S.skip = button('SKIP', '', press('bSkip'), 'On to the next riddim.');
  S.cond = button('CONDUCTOR', 'amber', press('cAuto'), 'The conductor plays the desk: cuts, throws, sweeps. Off, the desk is yours alone.');
  S.mark = button('MARK', 'red', () => { press('mMark')(); S.mark.classList.add('on'); setTimeout(() => S.mark.classList.remove('on'), 500); }, 'Marks this moment for the agent to look at: what was playing and where every dial stood.');
  S.give = button('GIVE BACK', '', press('cGive'), 'Hands every control with a white ring back to the conductor.');
  S.drop = button('BUILD & DROP', 'red', () => { send({ cmd: 'p', k: 'build_now', v: 1 }); S.drop._pressed = true; S.drop.classList.add('on'); setTimeout(() => { S.drop._pressed = false; }, 500); }, 'Four bars of breakdown and build from the next bar line, then the drop.');
  [S.start, S.hold, S.skip, S.mark, S.cond, S.give, S.drop].forEach(b => tr.appendChild(b));
  top.appendChild(tr);

  // The first screen: what is playing, as a name, a tempo, a line of where
  // the track is, then what the page's "Now playing" says, a fact a line;
  // the bar of this eight and the step of the bar along the bottom.
  const a = el('div', 'bd-lcd bd-main');
  a.innerHTML = '<div class="bd-lcdhead"><b></b><em></em></div><div class="bd-lcdsub"></div><div class="bd-facts"></div><div class="bd-run"><span>BAR</span><span>STEP</span></div><div class="bd-prog"><i></i></div>';
  S.title = a.querySelector('b'); S.bpmBig = a.querySelector('em'); S.sub = a.querySelector('.bd-lcdsub'); S.facts = a.querySelector('.bd-facts'); S.prog = a.querySelector('.bd-prog i');
  S.bar = ladder(8, 'bar'); S.step = ladder(16, 'step');
  const run = a.querySelector('.bd-run'); run.insertBefore(S.bar.box, run.lastChild); run.appendChild(S.step.box);
  top.appendChild(a);
  const b = el('div', 'bd-lcd bd-side');
  b.innerHTML = '<div class="bd-lcdcap">PRESET</div><div class="bd-lcdline"></div><div class="bd-lcdcap">LAST MOVED</div><pre></pre><div class="bd-lcdcap bd-piccap"></div><canvas></canvas>';
  S.preset = b.querySelector('.bd-lcdline'); S.hands = b.querySelector('pre'); S.pic = b.querySelector('canvas'); S.picCap = b.querySelector('.bd-piccap');
  top.appendChild(b);

  const m = el('div', 'bd-plate bd-meters');
  S.vu = [vu('OUT'), vu('AFTER LIMITER'), vu('SUB')];
  const vus = el('div', 'bd-vus'); S.vu.forEach(v => vus.appendChild(v.box)); m.appendChild(vus);
  const side = el('div', 'bd-mside');
  S.gr = ladder(8, 'gr'); S.gate = el('i', 'bd-led');
  const grBox = el('div', 'bd-mcol'); grBox.appendChild(el('label', '', 'LIMIT')); grBox.appendChild(S.gr.box); S.grNum = el('label', 'num', '0.0'); grBox.appendChild(S.grNum);
  hover(grBox, { title: 'Limiter', more: 'How many dB the limiter is taking off the peaks, a lamp for each 1.5.' });
  side.appendChild(grBox);
  const cBox = el('div', 'bd-cond');
  S.c = {};
  [['density', 'BAND', 'How much of the band the conductor has in.'], ['wetness', 'WET', 'How much it is sending into the effects.'], ['tension', 'TENSION', 'How near it is to a big gesture.']].forEach(([k, name, more]) => {
    const r = el('div', 'bd-crow'), barBox = el('div', 'bd-bar'), fill = el('i'), num = el('span', 'num', '');
    barBox.appendChild(fill); r.appendChild(el('label', '', name)); r.appendChild(barBox); r.appendChild(num); cBox.appendChild(r);
    S.c[k] = { fill, num };
    hover(r, { title: 'The conductor: ' + name.toLowerCase(), more });
  });
  const r3 = el('div', 'bd-crow'); r3.appendChild(el('label', '', 'THIRD'));
  S.ver = el('div', 'bd-vers'); ['TIGHT', 'DUBBY', 'DEEP'].forEach(t => S.ver.appendChild(el('span', '', t))); r3.appendChild(S.ver); cBox.appendChild(r3);
  hover(r3, { title: 'The third of the riddim', more: 'A riddim is played three ways, one after the other: tight, dubby, deep. The Versions dial says how different they are.' });
  const r4 = el('div', 'bd-crow'); r4.appendChild(el('label', '', 'GATE')); r4.appendChild(S.gate); S.gateTxt = el('span', 'num wide', ''); r4.appendChild(S.gateTxt); cBox.appendChild(r4);
  hover(r4, { title: 'The gate', more: 'Shut, nothing reaches the speakers: the engine has stepped aside or has been silenced.' });
  side.appendChild(cBox); m.appendChild(side);
  top.appendChild(m);
  stage.appendChild(top);

  S.home = el('div', 'bd-home'); stage.appendChild(S.home);
  S.dials = el('div', 'bd-flow bd-dials'); stage.appendChild(S.dials);
  const low = S.low = el('div', 'bd-low');
  S.strips = el('div', 'bd-plate bd-strips'); S.rack = el('div', 'bd-flow bd-rack'); S.presets = el('div', 'bd-plate bd-presets');
  low.appendChild(S.strips); low.appendChild(S.rack); low.appendChild(S.presets);
  stage.appendChild(low);

  // Along the bottom: what the marks mean, and the few things to know.
  const rail = el('div', 'bd-rail');
  // Resting on a mark shows what it marks: everything else on the board goes dim.
  const shows = (e, k) => { e.addEventListener('mouseenter', () => { root.dataset.leg = k; }); e.addEventListener('mouseleave', () => { if (root.dataset.leg === k) delete root.dataset.leg; }); };
  const leg = (cls, t, more) => { const e = el('span', 'bd-leg ' + cls, t); hover(e, { title: t, more }); shows(e, cls); rail.appendChild(e); };
  Object.keys(BAYS).forEach(k => { const e = el('span', 'bd-leg bay', BAYS[k][0].toUpperCase()); e.style.setProperty('--c', BAYS[k][1]); hover(e, { title: BAYS[k][0], more: 'The modules in this colour: ' + BAYS[k][2] + '. They are lit while the pointer is here.' }); shows(e, k); rail.appendChild(e); });
  rail.appendChild(el('span', 'bd-sep'));
  leg('k2', 'TIMETABLE', KIND_TIP[2] + ' Named in red.');
  leg('k1', 'RIDDIM', KIND_TIP[1] + ' Named in purple. Every other dial is sound, and the conductor may play it.');
  leg('mine', 'IN YOUR HANDS', 'A white ring: the conductor was playing this control and a hand took it. It is left alone until GIVE BACK.');
  leg('lean', 'LEANING THIS TRACK', 'An amber ring: Between tracks has moved this dial a little away from the preset for the track in play.');
  leg('hot', 'JUST MOVED', 'A glow: the control moved in the last second, by a hand here, on the phone, or the conductor\'s.');
  leg('nil', 'AT NOTHING', 'Dim: the dial is at the bottom of its turn, or the switch is off.');
  rail.appendChild(el('span', 'bd-how', 'Drag \u2195 \u00b7 Shift fine \u00b7 wheel \u00b7 double click: as the preset has it \u00b7 click a title or a strip\u2019s name for a closer look \u00b7 Space start and stop \u00b7 / find \u00b7 ? help and keys'));
  stage.appendChild(rail);

  // Over the desk: a closer look, the search, the help.
  S.shade = el('div', 'bd-shade'); S.shade.onclick = () => { focusShut(); helpShow(false); sheetShut(); }; stage.appendChild(S.shade);
  S.sheet = el('div', 'bd-focus bd-sheet'); stage.appendChild(S.sheet);
  S.focus = el('div', 'bd-focus'); stage.appendChild(S.focus);
  S.help = el('div', 'bd-focus bd-help'); S.help.innerHTML = HELP; stage.appendChild(S.help);
  S.help.querySelector('.bd-fx').onclick = () => helpShow(false);
  S.find = el('div', 'bd-find');
  S.find.innerHTML = '<span>FIND</span><input type="text" spellcheck="false" autocomplete="off" placeholder="a few letters of a name"><em></em><i class="bd-fnav bd-fx"></i>';
  S.findIn = S.find.querySelector('input'); S.findN = S.find.querySelector('em');
  S.findX = S.find.querySelector('.bd-fx'); S.findX.onclick = findShut;
  S.findIn.addEventListener('input', findApply);
  S.findIn.addEventListener('keydown', e => {
    e.stopPropagation();
    if (e.key === 'Escape') findShut();
    else if (e.key === 'Enter' && findFirst) { const at = findFirst; focusOpen(at[0], at[1], at[2]); S.findIn.blur(); }
  });
  stage.appendChild(S.find);
  tip = el('div', 'bd-tip'); ['b', 'em', 'span', 'small', 'i'].forEach(t => tip.appendChild(el(t))); root.appendChild(tip);
  document.body.appendChild(root);
}
const HELP = `<div class="bd-fhead"><em class="bd-chip">HELP</em><h3>The board</h3><small>the whole machine on one screen</small><i class="bd-fnav bd-fx">ESC</i></div>
<div class="bd-hcols">
<div><h5>Playing it</h5>
<p><b>Drag</b> a knob or a fader up and down. <b>Shift</b> makes it a fine hand.</p>
<p><b>The wheel</b> over a control moves it a hundredth of its turn a notch. Not the dials named in red: those move the timetable.</p>
<p><b>Double click</b>, or two quick taps of a finger, puts a control back to what the preset has.</p>
<p><b>Press</b> a lamp to turn a switch over. <b>Hold</b> a throw key or Runaway: it is on while it is held.</p>
<p><b>A closer look:</b> click a module's title or a strip's name, or click any control with the other button. Every dial is there at a size to read, with its value and what it does. The arrows go to the next one.</p>
<p><b>Find:</b> press / and type. What matches stays lit, Enter looks closer at the first.</p></div>
<div><h5>Reading it</h5>
<p><b>A lit arc</b> is how far a dial is turned. A dial at nothing, or a switch that is off, is dim: what is bright is what this preset uses.</p>
<p><b>A glow</b> is a control that has just moved: your hand, the phone's, or the conductor's. LAST MOVED on the second screen names them.</p>
<p><b class="w">A white ring</b> is in your hands: the conductor was playing it and leaves it alone until GIVE BACK.</p>
<p><b class="a">An amber ring</b> is leaning on this track: Between tracks moved it a little from the preset, until the next track.</p>
<p><b class="k2">A name in red</b> moves the timetable: the music jumps to another riddim. <b class="k1">A name in purple</b> writes the riddim: the pattern changes as it plays. The rest is sound.</p>
<p><b>The colours of the modules</b> are the bays named along the bottom.</p></div>
<div><h5>Keys</h5>
<p class="keys"><kbd>Space</kbd> start and stop<br><kbd>H</kbd> hold this riddim<br><kbd>N</kbd> on to the next (skip)<br><kbd>M</kbd> mark this moment<br><kbd>C</kbd> the conductor, on and off<br><kbd>G</kbd> give back what is in your hands<br><kbd>B</kbd> build and drop<br><kbd>A</kbd> flip to the preset before (A/B)</p>
<p class="keys"><kbd>/</kbd> or <kbd>Ctrl</kbd> <kbd>F</kbd> find<br><kbd>?</kbd> this card &nbsp; <kbd>T</kbd> tips on and off<br><kbd>Esc</kbd> shuts what is open</p>
<h5>With the pointer on a control</h5>
<p class="keys"><kbd>&uarr;</kbd> <kbd>&darr;</kbd> a step up or down (<kbd>Shift</kbd> fine)<br><kbd>Backspace</kbd> as the preset has it<br><kbd>Enter</kbd> a closer look at it<br><kbd>&larr;</kbd> <kbd>&rarr;</kbd> the next one, in a closer look</p>
<h5>On the desk</h5>
<p>Each strip, top to bottom: sends to the echo, the spring and the chamber, high-pass, three keys that throw it into an effect while held, sends before the fader, cut, and the fader with its meter. The line across a fader's slot is 0 dB.</p></div>
</div>`;

// ---- the controls: built again whenever the page builds its own ----
// A module is a plate of knobs with a title. Its title opens a closer
// look at it.
let mods = [];
function module(mod, i) {
  const m = el('div', 'bd-plate bd-mod');
  m.style.setProperty('--c', mod.hue); m.dataset.bay = mod.bay;
  const h = el('h4', '', mod.title);
  h.onclick = () => focusOpen('mod', i);
  hover(h, { title: mod.title, val: BAYS[mod.bay][0], more: 'Click for a closer look: every dial at a size to read, with its value and what it does.' });
  m.appendChild(h);
  const g = el('div', 'bd-grid'); m.appendChild(g);
  return { m, g };
}
// The timetable's dials first, then the riddim's, then sound (`kinds`).
const byKind = l => l.map((c, i) => [c, i]).sort((a, b) => (kindOf(b[0].key) - kindOf(a[0].key)) || (a[1] - b[1])).map(x => x[0]);

// What a module has besides the page's dials: keys, lamps, a readout.
// `g` is where they go; `big` says it is the closer look.
function extras(spec) {
  const X = {};
  X['Tape echo'] = (g, big) => {   // the tape that the echo is: it turns at the echo's time
    if (!big) {
      const r = el('div', 'bd-k bd-reels');
      r.innerHTML = '<div class="bd-reelbox"><svg viewBox="0 0 40 40"><circle cx="20" cy="20" r="18"/><path d="M20 4v10M20 26v10M6.1 12l8.7 5M25.2 23l8.7 5M6.1 28l8.7-5M25.2 17l8.7-5"/><circle cx="20" cy="20" r="5"/></svg><svg viewBox="0 0 40 40"><circle cx="20" cy="20" r="18"/><path d="M20 4v10M20 26v10M6.1 12l8.7 5M25.2 23l8.7 5M6.1 28l8.7-5M25.2 17l8.7-5"/><circle cx="20" cy="20" r="5"/></svg></div><label>Tape loop</label>';
      g.appendChild(r);
      live(env => {
        r.classList.toggle('run', env.on);
        r.style.setProperty('--spin', Math.max(0.4, (dk['echo.time'] || 0.4) * 6).toFixed(2) + 's');
      });
    }
    if (dk['echo.runaway'] !== undefined || spec['echo.runaway']) g.appendChild(lamp('echo.runaway', 'Runaway', '', '#ff5a4a', true, 'While it is held the echo feeds back at Runaway feedback, and builds on itself.'));
  };
  // The echo's time as a note of the bar at the tempo playing, the page's
  // Dub pads: the one the echo is at is lit. Tap sets that tempo by hand,
  // and the two keys beside it halve and double it.
  X['Echo time'] = g => {
    if (!spec['echo.time']) return;
    g.classList.add('bd-styles');
    const bpm = () => dk.tape_bpm || 120;
    const keys = DIVS.map(([name, beats]) => {
      const b = skey('bd-div', name, '', () => { P('echo.time', 60 / bpm() * beats); draw('echo.time'); took('echo.time'); });
      b.style.setProperty('--c', SEND.echo);
      hover(b, { key: 'echo.time', title: 'Echo time: ' + name, more: 'The echo repeats every ' + name + ' note at the tempo playing.' });
      g.appendChild(b);
      return [b, beats];
    });
    bind('echo.time', () => keys.forEach(([b, beats]) => b.classList.toggle('lit', Math.abs((dk['echo.time'] || 0) / (60 / bpm() * beats) - 1) < 0.02)));
    if (!spec.tape_bpm) return;
    const how = { get val() { return (dk.tape_bpm || 0).toFixed(1) + ' BPM'; } };
    [['Tap', () => { const t = $('dTap'); if (t) t.dispatchEvent(new PointerEvent('pointerdown', { button: 0, bubbles: true, cancelable: true })); }, 'Tap four or more beats: the tempo these keys count the echo\'s time from. The band sets it when a riddim starts.'],
      ['\u00f72', press('dHalf'), 'Half that tempo: every key above is twice as long.'], ['\u00d72', press('dDouble'), 'Twice that tempo: every key above is half as long.']].forEach(([name, fn, more]) => {
      const b = skey('bd-div', name, '', fn);
      hover(b, Object.assign({ title: 'Tempo for the echo\'s keys', more }, how));
      g.appendChild(b);
    });
  };
  X['Spring'] = g => g.appendChild(push('Strike the spring', () => send({ cmd: 'strike' }), { more: 'A knock on the spring tank: the crash of the dub plates.' }));
  X['Room tone'] = g => { if (dk.room_on !== undefined || spec.room_on) g.appendChild(lamp('room_on', 'Room tone', '', '', false, 'Hum, air, hiss and crackle under everything, so that a silence is a room.')); };
  // The tape's deck, where a tape is loaded: play, back to the start, and its place.
  X['Tape'] = g => {
    if (!((st.tape || {}).files > 0) || !$('tPlay')) return;
    const d = el('div', 'bd-k bd-read'), num = el('div', 'bd-readnum', '');
    d.appendChild(num); d.appendChild(el('label', '', 'Tape')); g.appendChild(d);
    const play = push('Play', press('tPlay'), { title: 'The tape', more: 'Plays the loaded tape through its strips, or stops it.' });
    g.appendChild(play); g.appendChild(push('Rewind', press('tRew'), { title: 'The tape', more: 'Back to the start.' }));
    live(() => {
      const t = st.tape || {};
      put(num, typeof clock === 'function' ? clock(t.pos || 0) : String(Math.round(t.pos || 0)));
      play.classList.toggle('lit', !!t.playing); put(play.lastChild, t.playing ? 'Stop' : 'Play');
    });
  };
  // The bass's style, a module of its own beside the bass's dials: a key
  // for each style, as the page's Bass buttons are, and the one that is
  // playing lit. The names and what each one is are the page's own
  // (`BASS_STYLES`), so a style added there turns up here.
  X['Bass style'] = g => {
    const list = window.BASS_STYLES || [];
    if (!spec.feel_bass || !list.length) return;
    g.classList.add('bd-styles');
    const keys = list.map(([name, what], i) => {
      const b = kindMark(skey('bd-style', name, what, () => { P('feel_bass', i); draw('feel_bass'); took('feel_bass'); }), 'feel_bass');
      hover(b, { key: 'feel_bass', title: 'Bass: ' + name, val: '', more: what, how: 'Press to play it' });
      g.appendChild(b);
      return b;
    });
    let last = null;
    bind('feel_bass', () => {
      const on = Math.round(dk.feel_bass || 0);
      if (on === last) return;
      keys.forEach((b, i) => b.classList.toggle('lit', i === on));
      if (last !== null && keys[on]) touched(keys[on], 'feel_bass');
      last = on;
    });
    (boxes.feel_bass = boxes.feel_bass || []).push(...keys);
    if (cx === M) home.feel_bass = ['mod', curMod];
  };
  // The tempo as heard, and the Tempo pin by steps of one BPM: the page's
  // own row (Tempo & form). The pin's key is lit while it is on.
  X['Tempo & form'] = g => {
    if (!spec.x_tempo_pin || typeof bpmStep !== 'function') return;
    const d = el('div', 'bd-k bd-bpm k2'), num = el('div', 'bd-bpmnum', '');
    d.appendChild(num); d.appendChild(el('label', '', 'BPM'));
    g.appendChild(d);
    const more = 'Deals the day again at that tempo: the music jumps to another riddim.';
    let pin = null;
    [['BPM \u2212', -1], ['BPM +', 1], ['Pin tempo', 0]].forEach(([name, step]) => {
      const b = push(name, () => { bpmStep(step); took('x_tempo_pin'); tick(); }, { key: 'x_tempo_pin', more });
      b.classList.add('k2');
      g.appendChild(b);
      if (!step) pin = b;
    });
    live(env => {
      put(num, env.playing && env.b.bpm && typeof heardBpm === 'function' ? String(heardBpm(env.b)) : dk.x_tempo_pin >= 60 ? String(Math.round(dk.x_tempo_pin)) : '\u2014');
      pin.classList.toggle('lit', dk.x_tempo_pin >= 60);
    });
  };
  X['Visitors'] = g => [['melodica', 'Melodica'], ['horn', 'Hook & answer'], ['perc', 'Hand drums'], ['sigh', 'Sigh'], ['siren', 'Siren'], ['drone', 'Drone']].forEach(([v, name]) => {
    if (!spec['x_' + v]) return;
    const b = push(name + ' now', () => send({ cmd: 'p', k: 'visit_' + v, v: 1 }), { more: 'Calls it in at once. Lit while the conductor says it is playing.' });
    const re = VIS[v] || new RegExp('\\b' + v + '\\b');
    live(env => b.classList.toggle('lit', re.test(env.doing)));
    g.appendChild(b);
  });
  X['Conductor'] = g => { if (dk.cond_auto !== undefined || spec.cond_auto) g.appendChild(lamp('cond_auto', 'Conductor on', '', '', false, 'The conductor plays the desk. Off, the desk is yours alone.')); };
  // The page's own "Say one now" (From outside): a headline through the vocoder at once.
  // And its "Play one now" (Your voice): one of the recordings into the echo at once.
  // Each key, and the name of its strip, is lit while the conductor names
  // one or its strip's meter moves (over -70 dB: the recordings sit low,
  // most of them in their sends), which is how one asked for by hand is seen too.
  const say = (id, strip, re, more) => g => {
    if (!$(id)) return;
    const b = push('Say one now', press(id), { more });
    live(env => { b.classList.toggle('off', $(id).disabled); b.classList.toggle('lit', env.sounding(strip, re)); });
    g.appendChild(b);
  };
  X['Your voice'] = say('recPlay', 'mic', /\brecording\b|\bmic to\b/, 'A piece of one of your recordings into the echo, at once. Dim while there is none.');
  X['Headlines'] = say('newsPlay', 'news', /\b(headline|mc)\b/, 'A headline through the vocoder, at once. Dim while there is none.');
  return X;
}

function layout() {
  const was = foc;
  focusShut();
  release(M); tipAt = null; tipDraw();
  for (const k in boxes) delete boxes[k];
  for (const k in home) delete home[k];
  mods = [];
  const strips = st.strips || [], spec = st.spec || {};
  [S.dials, S.rack, S.strips].forEach(e => e.textContent = '');
  presetSig = ''; factSig = ''; S.lv = []; S.lvHold = []; S.sname = {};
  S.kindN = Object.keys(st.kinds || {}).length;
  S.tapeHas = (st.tape || {}).files > 0;
  root.classList.toggle('bd-empty', !strips.length);
  S.home.textContent = ''; S.tile = []; S.hrow = [];
  if (!strips.length) {
    const wait = (st.power || {}).off ? 'THE ENGINE IS OFF' : 'WAITING FOR THE ENGINE';
    S.dials.appendChild(el('div', 'bd-wait', wait)); S.home.appendChild(el('div', 'bd-wait', wait));
    homeMore();
    return;
  }

  // Each parameter once: the desk's own units first, then the music dials.
  const seen = new Set(), where = {};
  [...RACK, ...DIALS].forEach(([, ids]) => ids.forEach(id => where[id] = true));
  const take = ids => cat.filter(c => {
    const i = c.key.indexOf('.');
    if (i > 0 && strips.includes(c.key.slice(0, i)) && STRIP_KEY.test(c.key.slice(i + 1))) return false;  // on a strip
    if (!ids.includes(c.parent) || seen.has(c.key)) return false;
    seen.add(c.key); return true;
  });
  const X = extras(spec);
  // The rack's parameters are taken first, but the dials are put first in
  // the list, so that the arrows of a closer look go across the desk as
  // it is read.
  const make = list => list.map(([title, ids, bay]) => ({ title, bay, hue: BAYS[bay][1], items: take(ids), extra: X[title] }));
  const rack = make(RACK), dials = make(DIALS);
  const rest = [...new Set(cat.map(c => c.parent).filter(p => !where[p] && !LEFT_OFF.includes(p) && !/^ks[rb]_|^dMutes$|^dVisitLv$/.test(p)))];
  if (rest.length) dials.push(...make([['More', rest, 'sound']]));
  const fill = (into, list) => list.forEach(mod => {
    if (!mod.items.length && !mod.extra) return;
    const i = mods.length;
    const { m, g } = module(mod, i);
    curMod = i;
    if (mod.extra) mod.extra(g, false);
    byKind(mod.items.filter(c => !c.sw)).forEach(c => g.appendChild(kindMark(knob(c), c.key)));
    byKind(mod.items.filter(c => c.sw)).forEach(c => g.appendChild(kindMark(lamp(c.key, shortName(c), '', '', false, hint(c)), c.key)));
    curMod = -1;
    if (!g.children.length) return;
    mods.push(mod); mod.node = m;
    into.appendChild(m);
  });
  fill(S.dials, dials); fill(S.rack, rack);

  // The strips.
  const gut = el('div', 'bd-gutter');
  ['', '', 'ECHO', 'SPRING', 'CHAMBER', 'HIGH-PASS', 'THROW', 'PRE-FADER', 'CUT'].forEach(t => gut.appendChild(el('span', '', t)));
  // The fader's scale, from the first strip's range.
  const sc = el('div', 'bd-scale'), fsp = spec[strips[0] + '.fader'] || [-60, 6];
  [[fsp[1], '+' + fsp[1]], [0, '0'], [-12, '12'], [-24, '24'], [-36, '36'], [-48, '48'], [fsp[0], '\u221e']].forEach(([d, t]) => {
    const s = el('span', '', t); s.style.setProperty('--y', clamp((d - fsp[0]) / (fsp[1] - fsp[0]))); sc.appendChild(s);
  });
  gut.appendChild(sc);
  S.strips.appendChild(gut);
  strips.forEach((n, i) => {
    const kind = stripKind(n), first = !i || stripKind(strips[i - 1]) !== kind;
    const s = el('div', 'bd-strip ' + kind + (i && first ? ' gap' : ''));
    curStrip = i;
    s.appendChild(el('div', 'bd-sgroup', first ? GROUP[kind] : ''));
    const name = S.sname[n] = el('div', 'bd-sname', stripName(n).replace(' return', ' rtn').replace('Room tone', 'Room').replace('Your voice', 'Voice').replace('Headlines', 'News'));
    name.onclick = () => focusOpen('strip', i);
    hover(name, { title: stripName(n), val: GROUP[kind] ? GROUP[kind].toLowerCase() : '', more: 'Click for a closer look at this strip.' });
    s.appendChild(name);
    FX.forEach(f => { const k = knob({ key: n + '.send_' + f }, 'mini'); k.style.setProperty('--c', SEND[f]); s.appendChild(k); });
    const h = knob({ key: n + '.hpf', log: true }, 'mini'); h.style.setProperty('--c', '#d8d2c0'); s.appendChild(h);
    const th = el('div', 'bd-throws');
    FX.forEach(f => { if (dk[n + '.throw_' + f] !== undefined || spec[n + '.send_' + f]) th.appendChild(lamp(n + '.throw_' + f, '', 'tiny', SEND[f], true)); });
    s.appendChild(th);
    const pre = el('div', 'bd-throws'); if (dk[n + '.pre'] !== undefined || spec[n + '.pre']) pre.appendChild(lamp(n + '.pre', '', 'tiny pre', '#f0a63a', false, 'On, the sends are taken before the fader: the strip can be pulled down and still feed the effects.')); s.appendChild(pre);
    const cut = el('div', 'bd-cut');
    if (dk[n + '.mute'] !== undefined || spec[n + '.mute']) {
      cut.appendChild(lamp(n + '.mute', '', 'cut', '#ff4a3a', false, 'Cut: the strip is silent, and what is already in the effects rings on.'));
      bind(n + '.mute', () => s.classList.toggle('muted', dk[n + '.mute'] > 0.5));
    }
    s.appendChild(cut);
    const fd = fader(n + '.fader'); S.lv[i] = fd._lv; S.lvHold[i] = 0;
    s.appendChild(fd);
    S.strips.appendChild(s);
  });
  curStrip = -1;
  homeList();
  lowCols();
  markMine();
  if (open) { drawAll(); fitAll(); findApply(); }
  if (was && open) { const n = was.kind === 'mod' ? mods.length : strips.length; if (was.i < n) focusOpen(was.kind, was.i); }
}
// The phone's list: the presets, every module by its bay, every strip as
// a tile with its meter, and the page's own parts. A row opens what it
// names, full screen.
function hrow(title, note, fn, hue) {
  const r = el('div', 'bd-hrow');
  if (hue) r.style.setProperty('--c', hue);
  r.appendChild(el('b', '', title)); const n = el('small', '', note); r.appendChild(n); r.appendChild(el('i', '', '\u203a'));
  r.onclick = fn; r._note = n;
  return r;
}
function homeMore() {
  S.home.appendChild(el('h5', '', 'More'));
  SHEETS.forEach(([id, , title, , under]) => { if ($(id) && !under) S.home.appendChild(hrow(title.split(':')[0], (title.split(': ')[1] || ''), () => sheetOpen(id))); });
  S.home.appendChild(hrow('Help', 'how to play it and how to read it', () => helpShow(true)));
}
function homeList() {
  const h = S.home, strips = st.strips || [];
  const find = hrow('Find a control', 'by a few letters of its name', () => findOpen()); find.classList.add('find'); h.appendChild(find);
  S.hpre = hrow('Presets', '', () => { root.classList.add('bd-presets-up'); }, '#5dfc9a'); h.appendChild(S.hpre);
  let bay = '';
  mods.forEach((mod, i) => {
    if (mod.bay !== bay) { bay = mod.bay; const t = el('h5', '', BAYS[bay][0]); t.style.setProperty('--c', BAYS[bay][1]); t.appendChild(el('small', '', BAYS[bay][2])); h.appendChild(t); }
    const n = mod.items.length;
    h.appendChild(S.hrow[i] = hrow(mod.title, n ? n + (n === 1 ? ' dial' : ' dials') : 'keys', () => focusOpen('mod', i), mod.hue));
  });
  h.appendChild(el('h5', '', 'The strips'));
  const tiles = el('div', 'bd-tiles');
  strips.forEach((n, i) => {
    const t = el('div', 'bd-tile ' + stripKind(n)), lv = el('i');
    t.appendChild(el('b', '', stripName(n).replace(' return', ' rtn'))); const bar = el('span'); bar.appendChild(lv); t.appendChild(bar);
    t.onclick = () => focusOpen('strip', i);
    if (dk[n + '.mute'] !== undefined) bind(n + '.mute', () => t.classList.toggle('muted', dk[n + '.mute'] > 0.5));
    S.tile[i] = lv; tiles.appendChild(t);
  });
  h.appendChild(tiles);
  homeMore();
}
function lowCols() {
  const n = (st.strips || []).length;
  if (n && !phone) S.low.style.gridTemplateColumns = Math.min(n * 46 + 78, Math.round(S.W * 0.55)) + 'px 1fr ' + Math.round(S.W * 0.17) + 'px';
}

// ---- a closer look: one module, or one strip, at a size to read ----
// Every dial with its whole name, its value as it moves and what it does;
// the same controls, on the same parameters. Esc or a click beside it
// shuts it, and the arrows go to the next.
let foc = null;
function focusShut() {
  if (!foc) return;
  release(F); F.lv = null; foc = null;
  S.focus.classList.remove('on'); S.focus.textContent = '';
  shade();
  tipAt = null; tipDraw();
}
function focusOpen(kind, i, hiKey) {
  if (!open) return;
  focusShut(); helpShow(false); sheetShut();
  foc = { kind, i };
  cx = F;
  try { if (kind === 'mod') lookMod(mods[i], hiKey); else lookStrip(i, hiKey); }
  catch (e) { console.error('board', e); }
  finally { cx = M; }
  S.focus.classList.add('on'); S.focus.scrollTop = 0; shade();
  quiet = true; F.binds.forEach(([, f]) => { try { f(); } catch (e) {} }); quiet = false;
  markMine(); tick();
}
function focusStep(d) {
  if (!foc) return;
  const n = foc.kind === 'mod' ? mods.length : (st.strips || []).length;
  focusOpen(foc.kind, (foc.i + d + n) % n);
}
function lookHead(chip, title, note) {
  const h = el('div', 'bd-fhead');
  h.appendChild(el('em', 'bd-chip', chip.toUpperCase())); h.appendChild(el('h3', '', title)); h.appendChild(el('small', '', note));
  const nav = (t, d, what) => { const b = el('i', 'bd-fnav', t); b.title = what; b.onclick = () => focusStep(d); h.appendChild(b); };
  nav('\u2039', -1, 'The one before (left arrow)'); nav('\u203a', 1, 'The next (right arrow)');
  const x = el('i', 'bd-fnav bd-fx', phone ? 'CLOSE' : 'ESC'); x.onclick = focusShut; h.appendChild(x);
  S.focus.appendChild(h);
}
// One control at reading size: the knob or the lamp, its name, its value
// as it moves, and what it does.
function cell(c, hiKey, colour) {
  const f = kindMark(el('div', 'bd-fc' + (c.key === hiKey ? ' sought' : '')), c.key);
  const k = c.sw ? lamp(c.key, '', 'big', '', false, hint(c)) : knob(c, 'big');
  if (colour) k.style.setProperty('--c', colour);
  f.appendChild(k);
  const t = el('div', 'bd-ft'), val = el('em', '', '');
  t.appendChild(el('b', '', fullName(c))); t.appendChild(val);
  const more = hint(c);
  if (more) { const s = el('span', '', more); s.title = more; t.appendChild(s); }
  f.appendChild(t);
  bind(c.key, () => { put(val, valText(c.key)); f.classList.toggle('nil', k.classList.contains('nil')); });
  return f;
}
function lookMod(mod, hiKey) {
  const p = S.focus, n = mod.items.length;
  p.style.setProperty('--c', mod.hue);
  lookHead(BAYS[mod.bay][0], mod.title, n ? n + (n === 1 ? ' dial' : ' dials') + ' \u00b7 ' + BAYS[mod.bay][2] : BAYS[mod.bay][2]);
  if (mod.extra) {
    const keys = el('div', 'bd-fkeys');
    mod.extra(keys, true);
    if (keys.children.length) p.appendChild(keys);
  }
  if (!n) { p.style.setProperty('--cols', 3); return; }
  const grid = el('div', 'bd-fgrid');
  byKind(mod.items.filter(c => !c.sw)).concat(byKind(mod.items.filter(c => c.sw))).forEach(c => grid.appendChild(cell(c, hiKey)));
  p.style.setProperty('--cols', n <= 3 ? Math.max(2, n) : n <= 9 ? 3 : n <= 16 ? 4 : n <= 25 ? 5 : 6);
  p.appendChild(grid);
}
function lookStrip(i, hiKey) {
  const n = st.strips[i], p = S.focus, spec = st.spec || {}, kind = stripKind(n);
  p.style.setProperty('--c', '#e9e2cd'); p.style.setProperty('--cols', 2);
  lookHead(GROUP[kind] || 'strip', stripName(n), 'strip ' + (i + 1) + ' of ' + st.strips.length);
  const body = el('div', 'bd-fstrip'), left = el('div', 'bd-ffader');
  const fd = fader(n + '.fader'), fv = el('em', '', '');
  F.lv = { i, el: fd._lv, hold: 0 };
  left.appendChild(el('b', '', 'Fader')); left.appendChild(fd); left.appendChild(fv);
  bind(n + '.fader', () => put(fv, valText(n + '.fader')));
  body.appendChild(left);
  const right = el('div', 'bd-fright'), grid = el('div', 'bd-fgrid');
  FX.forEach(f => grid.appendChild(cell({ key: n + '.send_' + f, label: 'Send to the ' + f + ': how much of this strip goes into the ' + f }, hiKey, SEND[f])));
  grid.appendChild(cell({ key: n + '.hpf', label: 'High-pass: everything under this is taken out of the strip', log: true }, hiKey, '#d8d2c0'));
  right.appendChild(grid);
  const keys = el('div', 'bd-fkeys');
  FX.forEach(f => { if (dk[n + '.throw_' + f] !== undefined || spec[n + '.send_' + f]) keys.appendChild(lamp(n + '.throw_' + f, 'Throw into the ' + f, 'big', SEND[f], true, 'While it is held the strip goes into the ' + f + ' at the throw level, whatever its send.')); });
  if (dk[n + '.pre'] !== undefined || spec[n + '.pre']) keys.appendChild(lamp(n + '.pre', 'Sends before the fader', 'big', '#f0a63a', false, 'On, the sends are taken before the fader: the strip can be pulled down and still feed the effects.'));
  if (dk[n + '.mute'] !== undefined || spec[n + '.mute']) keys.appendChild(lamp(n + '.mute', 'Cut', 'big', '#ff4a3a', false, 'Cut: the strip is silent, and what is already in the effects rings on.'));
  right.appendChild(keys);
  body.appendChild(right);
  p.appendChild(body);
}

// ---- a sheet: a part of the page itself, over the board ----
// The page's own section is moved here while the sheet is up and put back
// where it was when it shuts, so its buttons are the page's buttons.
let sheet = null;
function sheetShut() {
  if (!sheet) return;
  sheet.mark.parentNode.insertBefore(sheet.node, sheet.mark); sheet.mark.remove();
  sheet = null;
  S.sheet.classList.remove('on'); S.sheet.textContent = '';
  shade();
}
function sheetOpen(id) {
  const def = SHEETS.find(d => d[0] === id), node = $(id);
  if (!open || !def || !node) return;
  focusShut(); helpShow(false); sheetShut();
  try { tab(id); } catch (e) {}   // the page shows that part, and loads what it needs
  const mark = document.createComment('sheet');
  node.parentNode.insertBefore(mark, node);
  const h = el('div', 'bd-fhead');
  h.appendChild(el('em', 'bd-chip', 'PANEL')); h.appendChild(el('h3', '', def[2].split(':')[0])); h.appendChild(el('small', '', def[2].split(': ')[1] || ''));
  const x = el('i', 'bd-fnav bd-fx', phone ? 'CLOSE' : 'ESC'); x.onclick = sheetShut; h.appendChild(x);
  const body = el('div', 'bd-sheetbody');
  S.sheet.appendChild(h); S.sheet.appendChild(body); body.appendChild(node);
  SHEETS.forEach(d => { if (d[4] === id && $(d[0])) S.sheet.appendChild(hrow(d[2], d[3], () => sheetOpen(d[0]))); });
  sheet = { node, mark };
  S.sheet.classList.add('on'); S.sheet.scrollTop = 0;
  shade();
}
function shade() { S.shade.classList.toggle('on', !!foc || helpOn || !!sheet); }

// ---- find ----
// A few letters of a name: every control whose name or description has
// them stays lit, with the keys and the presets that match, and the rest
// of the desk goes dim. Enter looks closer at the first.
let findFirst = null;
function findOpen() { if (!open) return; focusShut(); helpShow(false); sheetShut(); S.find.classList.add('on'); put(S.findX, phone ? 'CLOSE' : 'ESC'); S.findIn.focus(); S.findIn.select(); findApply(); }
function findShut() { S.findIn.value = ''; S.find.classList.remove('on'); S.findIn.blur(); findApply(); }
function findApply() {
  if (!root) return;
  const q = S.find.classList.contains('on') ? S.findIn.value.trim().toLowerCase() : '';
  root.querySelectorAll('.hit').forEach(n => n.classList.remove('hit'));
  root.classList.toggle('finding', !!q);
  findFirst = null;
  if (!q) { put(S.findN, ''); return; }
  let n = 0, firstStrip = null;
  const names = {}, inMod = new Set(), inStrip = new Set();
  cat.forEach(c => { names[c.key] = (names[c.key] || '') + ' ' + c.label; });
  each((b, k) => {
    if (b._close) return;
    if (!(nameText(k) + ' ' + (names[k] || '')).toLowerCase().includes(q)) return;
    b.classList.add('hit'); n++;
    const at = home[k];
    if (at) (at[0] === 'mod' ? inMod : inStrip).add(at[1]);
    if (at && at[0] === 'mod' && !findFirst) findFirst = [at[0], at[1], k];
    if (at && at[0] === 'strip' && !firstStrip) firstStrip = [at[0], at[1], k];
  });
  findFirst = findFirst || firstStrip;
  root.querySelectorAll('.bd-push, .bd-skey, .bd-pre, .bd-btn, .bd-sname, .bd-mod h4').forEach(b => {
    if (b.classList.contains('hit') || b.closest('.bd-focus') || !b.textContent.toLowerCase().includes(q)) return;
    b.classList.add('hit'); n++;
  });
  // On the phone the rows and tiles that hold a match stay lit.
  (S.hrow || []).forEach((r, i) => { if (r) r.classList.toggle('hit', inMod.has(i) || r.textContent.toLowerCase().includes(q)); });
  (S.tile || []).forEach((l, i) => l.closest('.bd-tile').classList.toggle('hit', inStrip.has(i)));
  put(S.findN, n ? (phone ? inMod.size + inStrip.size + ' places' : n + ' lit') + (findFirst ? ' \u00b7 Enter: a closer look' : '') : 'nothing by that name');
}

// ---- help ----
let helpOn = false;
function helpShow(on) {
  if (!root || on === helpOn) return;
  if (on) { focusShut(); tipAt = null; tipDraw(); }
  helpOn = on;
  if (on) sheetShut();
  S.help.classList.toggle('on', on); S.help.scrollTop = 0;
  shade();
}

// The largest knobs with which every module still fits its part of the
// desk: the rows of a module and the size of a cell are tried in turn.
function fit(region) {
  if (!region.querySelector('.bd-mod')) return;
  const set = (rows, cw) => { region.style.setProperty('--kf', 0.5); region.style.setProperty('--rows', rows); region.style.setProperty('--cw', cw + 'px'); };
  const ok = (rows, cw) => { set(rows, cw); return region.scrollHeight <= region.clientHeight + 1 && region.scrollWidth <= region.clientWidth + 1; };
  let best = [4, 26];
  for (let rows = 1; rows <= 7; rows++) {
    let lo = 26, hi = 96;
    if (!ok(rows, lo)) continue;
    while (hi - lo > 1) { const mid = (lo + hi) >> 1; if (ok(rows, mid)) lo = mid; else hi = mid; }
    if (lo > best[1]) best = [rows, lo];
  }
  set(best[0], best[1]);
  // Then the knobs alone grow into whatever height is left over.
  let kf = 0.5;
  region.style.setProperty('--kf', kf);
  while (kf < 0.84) {
    region.style.setProperty('--kf', kf + 0.02);
    if (region.scrollHeight > region.clientHeight + 1) { region.style.setProperty('--kf', kf); break; }
    kf += 0.02;
  }
}
function fitAll() { if (!phone) { fit(S.dials); fit(S.rack); } fitPresets(); }
function fitPresets() {
  const p = S.presets;
  if (phone) { p.style.removeProperty('--pf'); return; }
  for (let f = 12; f >= 6; f -= 0.5) { p.style.setProperty('--pf', f + 'px'); if (p.scrollHeight <= p.clientHeight + 1 && p.scrollWidth <= p.clientWidth + 1) break; }
}
function drawAll() { quiet = true; [M, F].forEach(c => c.binds.forEach(([, f]) => { try { f(); } catch (e) {} })); quiet = false; drawMeters(); tick(); }

// ---- what moves by itself: the meters, the screens, the lamps ----
const dbText = d => d <= -100 ? '\u2212\u221e' : d.toFixed(1) + ' dB';
function drawMeters() {
  if (!meterV) return;
  const [spk, ph, sub, gain, gate] = meterV;
  [spk, ph, sub].forEach((x, i) => { S.vu[i].set(db(x)); put(S.vu[i].num, dbText(db(x))); });
  const gr = Math.max(0, -db(gain));
  S.gr.set(Math.round(Math.min(8, gr / 1.5))); put(S.grNum, gr.toFixed(1));
  S.gate.className = 'bd-led ' + (gate > 0.99 ? 'on go' : gate < 0.01 ? 'on red' : 'on');
  put(S.gateTxt, gate > 0.99 ? 'open' : gate < 0.01 ? 'SHUT' : 'moving');
  // After the six, a peak for each strip: up at once, down slowly.
  const lv = (i, was) => Math.max(clamp((db(meterV[6 + i] || 0) + 54) / 54), was - 0.07);
  for (let i = 0; i < S.lv.length && 6 + i < meterV.length; i++) {
    const x = lv(i, S.lvHold[i]);
    if (Math.abs(x - S.lvHold[i]) > 0.004) S.lv[i].style.height = (x * 100).toFixed(1) + '%';
    S.lvHold[i] = x;
    if (phone && S.tile && S.tile[i]) S.tile[i].style.width = (x * 100).toFixed(0) + '%';
  }
  if (F.lv && 6 + F.lv.i < meterV.length) { F.lv.hold = lv(F.lv.i, F.lv.hold); F.lv.el.style.height = (F.lv.hold * 100).toFixed(1) + '%'; }
}
let presetSig = '';
function drawPresets() {
  const pr = st.preset || {}, list = presetList(), stn = st.station || {};
  // The plate's own keys: the page's, pressed from here.
  const ab = $('abBtn'), sv = $('pSave');
  S.pAB.classList.toggle('off', !ab || ab.disabled);
  S.pSave.classList.toggle('off', !sv || sv.disabled || !pr.dirty);
  S.pStation.firstChild.className = 'bd-led' + (stn.on ? ' on go' : '');
  if (S.hpre) put(S.hpre._note, txt('pNow').replace(/^Preset: /, ''));
  const sig = JSON.stringify([pr.name, pr.dirty, list, stn.on]);
  if (sig === presetSig) return;
  presetSig = sig;
  const cols = S.pcols; cols.textContent = '';
  presetGroups(list).forEach(([title, names]) => {
    const grp = el('div', 'bd-pgrp');
    grp.appendChild(el('h5', '', title));
    names.forEach(name => {
      const b = el('div', 'bd-pre' + (name === pr.name && !stn.on ? ' on' : ''));
      b.appendChild(el('i')); b.appendChild(el('span', '', name + (name === pr.name && pr.dirty ? ' *' : '')));
      b.onclick = () => { loadPreset(name); root.classList.remove('bd-presets-up'); };
      grp.appendChild(b);
    });
    cols.appendChild(grp);
  });
  fitPresets();
  findApply();
}
function presetPlate() {
  const p = S.presets;
  const head = el('div', 'bd-phead');
  head.appendChild(el('h4', '', 'PRESETS'));
  S.pAB = flat('A/B', press('abBtn'), () => txt('abBtn') + '. Flips between this preset and the one before it.');
  S.pRandom = flat('RANDOM', press('pRandom'), 'Deals every dial at random, as a preset called "random".');
  S.pSave = flat('SAVE', press('pSave'), () => txt('pSave') + '. Lit when a dial has moved since the preset was loaded. It asks first.');
  S.pStation = flat('STATION', press('stBtn'), () => txt('stTxt') || 'Two presets mixed by the clock: one by day, one by night. They are chosen on the panel.', true);
  [S.pAB, S.pRandom, S.pSave, S.pStation].forEach(b => head.appendChild(b));
  const shut = flat('CLOSE', () => root.classList.remove('bd-presets-up')); shut.classList.add('bd-pshut'); head.appendChild(shut);
  p.appendChild(head);
  S.pcols = el('div', 'bd-pcols'); p.appendChild(S.pcols);
}
// The first screen's facts: the lines of the page's "Now playing", each
// split at its first colon into what it is about and what it says.
let factSig = '', titleSig = '';
// The name on one line: where it is too long for the screen its type comes
// down, to no less than six tenths, and only when the name or the screen's
// width changes, so that nothing moves while a riddim plays.
function fitTitle() {
  const t = S.title, sig = t.textContent + '|' + t.parentNode.clientWidth + '|' + S.bpmBig.textContent.length;
  if (sig === titleSig) return;
  titleSig = sig; t.style.fontSize = '';
  const full = parseFloat(getComputedStyle(t).fontSize) || 0;
  for (let f = full; f > full * .6 && t.scrollWidth > t.clientWidth; ) { f -= .5; t.style.fontSize = f + 'px'; }
}
function drawNow(env) {
  const { b, playing, alive } = env, pr = st.preset || {}, stn = st.station || {};
  put(S.title, txt('nowShort')); S.title.classList.toggle('live', playing);
  put(S.bpmBig, playing && b.bpm && typeof heardBpm === 'function' ? heardBpm(b) + ' BPM' : '');
  fitTitle();
  const lines = txt('nowMore').split('\n').filter(Boolean);
  let rows;
  if (playing && lines.length) {
    const first = lines.shift().split(' \u00b7 ');   // "2:41 in, 0:41 to go · bar 7 of this eight · steppers in E minor"
    const preset = stn.on ? 'station' : pr.name ? (typeof presetLabel === 'function' ? presetLabel(pr.name) : pr.name) + (pr.dirty ? ' *' : '') : '';
    put(S.sub, [preset, 'bar ' + (b.bar + 1) + ' of ' + b.bars, first[0], b.held ? 'held on a loop' : '', b.seed && b.seed !== '0' ? 'seed ' + b.seed : ''].filter(Boolean).join(' \u00b7 '));
    rows = lines.map(l => { const i = l.indexOf(': '); return i > 0 && i < 18 ? [l.slice(0, i), l.slice(i + 2)] : ['', l]; });
  } else {
    put(S.sub, txt('nowSub'));
    rows = [txt('nowTxt'), alive ? txt('showTxt') : txt('dubOut') || txt('audioTxt')].filter(Boolean).map(l => ['', l]);
  }
  const sig = JSON.stringify(rows);
  if (sig !== factSig) {
    factSig = sig; S.facts.textContent = '';
    rows.forEach(([k, v]) => { const r = el('div', k ? '' : 'plain'); if (k) r.appendChild(el('span', '', k)); r.appendChild(el('b', '', v)); S.facts.appendChild(r); });
  }
  S.prog.style.width = playing && b.bars ? clamp((b.bar + 1) / b.bars) * 100 + '%' : '0';
  S.bar.one(playing ? ((b.bar % 8) + 8) % 8 : -1);
}
function tick() {
  if (!open) return;
  const b = st.band || {}, c = st.cond || {}, alive = !!st.engine_alive, playing = !!b.playing;
  // The kinds of the dials can arrive after the dials, and a tape after
  // both: laid out again then.
  if (root && S.kindN !== undefined && (S.kindN !== Object.keys(st.kinds || {}).length || S.tapeHas !== ((st.tape || {}).files > 0))) { try { layout(); } catch (e) { console.error('board', e); } }
  const strips = st.strips || [], doing = playing ? String(c.gestures || '') : '';
  const sh = $('show'), on = typeof showOn === 'function' && !!showOn();
  const env = { b, c, alive, playing, doing, on,
    sounding: (n, re) => { const i = strips.indexOf(n), lv = meterV && i >= 0 ? meterV[6 + i] || 0 : 0; return alive && (lv > 0.0003 || re.test(doing)); } };
  drawNow(env);
  put(S.preset, txt('pNow'));
  const t = st.tape || {};
  put(S.hands, (recent.length ? recent.map(r => r.txt || (nameText(r.key) + '  \u2192  ' + valText(r.key))).join('\n') : 'Nothing has moved yet.')
    + (t.files > 0 ? '\n' + txt('tapeTxt') : ''));
  S.engine.querySelector('.bd-led').className = 'bd-led on ' + (alive ? 'go' : 'red');
  const pw = $('power'), pb = $('powerBox'), canPw = !!pw && !!pb && !pb.classList.contains('hidden') && !pw.disabled;
  const busy = (st.power || {}).busy;
  put(S.engineTxt, busy === 'starting' ? 'TURNING ON\u2026' : busy === 'stopping' ? 'TURNING OFF\u2026' : txt('pEngine').toUpperCase());
  S.engine.classList.toggle('can', canPw);
  S.engine.title = canPw ? (alive ? 'Turn the engine off' : 'Turn the engine on') : '';
  // The outputs the page offers now, and the one that is lit there.
  const outs = OUTS.filter(o => { const e = $(o[0]); return e && !e.classList.contains('hidden'); });
  S.outBox.style.display = outs.length ? '' : 'none';
  const sig = outs.map(o => o[0] + ($(o[0]).disabled ? '-' : '')).join();
  if (S.out._sig !== sig) {
    S.out._sig = sig; S.out.textContent = '';
    const none = el('option', '', '\u2014'); none.value = ''; none.disabled = true; none.hidden = true; S.out.appendChild(none);
    outs.forEach(o => { const e = el('option', '', o[1]); e.value = o[0]; e.disabled = $(o[0]).disabled; S.out.appendChild(e); });
  }
  if (document.activeElement !== S.out && !(Date.now() < S.out._hold)) { const lit = outs.find(o => $(o[0]).classList.contains('on')); S.out.value = lit ? lit[0] : ''; }
  // The OUT meter is after the output switch: with the speakers off it
  // reads nothing, and says why.
  const spkOff = alive && typeof eng === 'object' && !!eng && eng.speakers === 0;
  S.vu[0].box.classList.toggle('off', spkOff); put(S.vu[0].name, spkOff ? 'SPEAKERS OFF' : 'OUT');
  S.tips.firstChild.className = 'bd-led' + (tipsOn ? ' on go' : '');
  // The buttons say what the page's own say.
  put(S.start.querySelector('span'), sh ? sh.textContent : 'START');
  S.start.classList.toggle('on', on); S.start.classList.toggle('off', !sh || sh.disabled);
  S.hold.classList.toggle('on', !!b.held); S.hold.classList.toggle('off', !$('bHold') || $('bHold').disabled);
  S.skip.classList.toggle('off', !$('bSkip') || $('bSkip').disabled);
  S.cond.classList.toggle('on', !!dk.cond_auto);
  S.give.classList.toggle('on', !!c.overrides); S.give.classList.toggle('off', !$('cGive') || $('cGive').disabled);
  put(S.give.querySelector('span'), c.overrides ? 'GIVE BACK ' + c.overrides : 'GIVE BACK');
  S.drop.classList.toggle('off', !(st.spec || {}).build_now || !playing);
  ['density', 'wetness', 'tension'].forEach(k => {
    const v = playing && dk.cond_auto ? clamp(c[k] || 0) : 0;
    S.c[k].fill.style.width = (v * 100).toFixed(0) + '%'; S.c[k].fill.style.background = v > 0.85 ? '#ff5a4a' : v > 0.65 ? '#ffb640' : '#5dfc9a'; put(S.c[k].num, playing && dk.cond_auto ? Math.round(v * 100) + '%' : '\u2014');
  });
  const ver = playing && dk.cond_auto ? (c.version || 0) : -1;
  [...S.ver.children].forEach((e, i) => e.classList.toggle('on', i === ver));
  // The keys that light by themselves: a visitor's while the conductor
  // says it is playing, a voice's while it sounds, the tempo, the reels.
  [M, F].forEach(x => x.ticks.forEach(f => { try { f(env); } catch (e) {} }));
  ['news', 'mic'].forEach(n => { if (S.sname && S.sname[n]) S.sname[n].classList.toggle('on', env.sounding(n, n === 'news' ? /\b(headline|mc)\b/ : /\brecording\b|\bmic to\b/)); });
  if (/\bbuild/.test(doing)) S.drop.classList.add('on'); else if (!S.drop._pressed) S.drop.classList.remove('on');
  if (phone && !(++S.rowN % 5)) mods.forEach((mod, i) => {
    const all = mod.node.querySelectorAll('.bd-k:not(.bd-push):not(.bd-skey):not(.bd-reels):not(.bd-bpm):not(.bd-read)'), up = [...all].filter(b => !b.classList.contains('nil')).length;
    if (S.hrow[i] && all.length) put(S.hrow[i]._note, up + ' of ' + all.length + ' up');
  });
  tipDraw();
  drawPresets();
}
setInterval(tick, 200);

// The step of the bar, counted on the page: the engines say when a bar
// starts and how fast it goes, and the sixteen steps are counted from
// there. Beside the speakers that is near enough; the phone's stream is
// seconds behind it.
let barWas = null, barAt = 0, barSeen = false, framing = false;
function frameTick() {
  // Only while the board is up; show() starts it again.
  if (!open || !root) { framing = false; return; }
  requestAnimationFrame(frameTick);
  const b = st.band || {}, now = performance.now();
  // No step is lit until a bar has been seen to start with the board up.
  if (b.bar !== barWas) { if (barWas !== null) { barAt = now; barSeen = true; } barWas = b.bar; }
  S.step.one(b.playing && b.bpm && barSeen ? Math.min(15, Math.floor((now - barAt) / (240000 / b.bpm) * 16)) : -1);
  drawPic();
}
// The picture of the sound. In the browser version it is the spectrum of
// the output, with the bottom octaves given more of the width than their
// share, since the sub is what matters here. The panel's page has no
// sound of its own to look at, so there it is the output's level and the
// sub's over the last half minute, from the meters.
let picBins = null, picN = 0;
function drawPic() {
  const cv = S.pic, an = typeof SD !== 'undefined' && SD.analyser ? SD.analyser() : null;
  if ((++picN & 1) || !cv.clientWidth) return;   // thirty a second is plenty
  const W = cv.clientWidth * 2, H = cv.clientHeight * 2;
  if (cv.width !== W || cv.height !== H) { cv.width = W; cv.height = H; }
  const g = cv.getContext('2d');
  g.clearRect(0, 0, W, H);
  if (an) {
    put(S.picCap, 'SPECTRUM  25 Hz \u2013 16 kHz');
    if (!picBins || picBins.length !== an.frequencyBinCount) picBins = new Uint8Array(an.frequencyBinCount);
    an.getByteFrequencyData(picBins);
    const N = 64, hz = an.context.sampleRate / an.fftSize, f = p => 25 * Math.pow(640, Math.pow(p, 1.3));
    const bw = W / N;
    for (let i = 0; i < N; i++) {
      const a = Math.max(1, Math.round(f(i / N) / hz)), z = Math.max(a + 1, Math.round(f((i + 1) / N) / hz));
      let m = 0;
      for (let k = a; k < z && k < picBins.length; k++) if (picBins[k] > m) m = picBins[k];
      const h = Math.max(2, m / 255 * H);
      g.fillStyle = f(i / N) < 160 ? '#ffd27a' : '#86f7b0';
      g.fillRect(i * bw + 1, H - h, bw - 2, h);
    }
  } else {
    put(S.picCap, 'OUTPUT AND SUB, LAST 30 s');
    const y = v => H - clamp((db(v) + 60) / 60) * (H - 2) - 1, dx = W / 299, x0 = W - (hist.length - 1) * dx;
    [[0, '#86f7b0', true], [1, '#ffd27a', false]].forEach(([k, col, fill]) => {
      if (hist.length < 2) return;
      g.beginPath();
      hist.forEach((v, i) => { const x = x0 + i * dx; if (i) g.lineTo(x, y(v[k])); else g.moveTo(x, y(v[k])); });
      if (fill) { g.lineTo(W, H); g.lineTo(x0, H); g.closePath(); g.fillStyle = '#86f7b033'; g.fill(); }
      g.strokeStyle = col; g.lineWidth = 2; g.stroke();
    });
  }
}

// ---- open and shut, and the size ----
// The desk is drawn 1080 high and as wide as the window's shape asks,
// then scaled as one piece to fit the window.
function size() {
  if (!root) return;
  const w = innerWidth, h = innerHeight;
  // A narrow window, or an upright one, gets the list.
  const ph = w < 900 || w < h * 1.15;
  if (ph !== phone) { phone = ph; root.classList.toggle('phone', ph); root.classList.remove('bd-presets-up'); tipAt = null; if (foc) { const f = foc; focusOpen(f.kind, f.i); } }
  if (phone) { S.stage.style.width = ''; S.stage.style.transform = ''; S.W = 0; tipDraw(); return; }
  const W = Math.max(1500, Math.min(2900, Math.round(1080 * w / h)));
  const k = Math.min(w / W, h / 1080);
  S.stage.style.width = W + 'px';
  S.stage.style.transform = 'translate(' + ((w - W * k) / 2).toFixed(1) + 'px,' + ((h - 1080 * k) / 2).toFixed(1) + 'px) scale(' + k.toFixed(4) + ')';
  if (W !== S.W) { S.W = W; if (open) { lowCols(); fitAll(); } }
  tipDraw();
}
const AT = /board(\.html)?\/?$/;
function show(on) {
  if (on && !root) { frame(); presetPlate(); S.W = 0; open = true; root.classList.add('open'); size(); layout(); }
  if (!root) return;
  if (!on) { focusShut(); helpShow(false); sheetShut(); root.classList.remove('bd-presets-up'); if (S.find.classList.contains('on')) findShut(); }
  open = on;
  if (on && document.activeElement && document.activeElement !== document.body) { try { document.activeElement.blur(); } catch (e) {} }
  if (on) { barWas = null; barSeen = false; if (!framing) { framing = true; requestAnimationFrame(frameTick); } }
  root.classList.toggle('open', on);
  document.documentElement.classList.toggle('bd-open', on);
  if (on) { size(); drawAll(); fitAll(); }
  // Shut at /board, the address goes back to the page's own.
  else if (AT.test(location.pathname)) { try { history.replaceState(null, '', location.pathname.replace(AT, '') + location.hash); } catch (e) {} }
}
addEventListener('resize', size);
// The keys. Esc shuts what is open on the desk. The
// transport has a letter each and Space is Start and Stop, as on any
// player. The arrows walk a closer look along, or with none open move the
// control under the pointer. ? lists them all (the help's last column).
const KEYS = {
  ' ': () => S.start.click(), h: () => S.hold.click(), n: () => S.skip.click(), m: () => S.mark.click(),
  c: () => S.cond.click(), g: () => S.give.click(), b: () => S.drop.click(),
  a: () => S.pAB.click(), t: () => S.tips.click(),
};
addEventListener('keydown', e => {
  if (!open || $('askBox')) return;
  const typing = /^(INPUT|TEXTAREA|SELECT)$/.test((e.target || {}).tagName || '');
  if (e.key === 'Escape') {
    if (helpOn) helpShow(false);
    else if (foc) focusShut();
    else if (sheet) sheetShut();
    else if (S.find.classList.contains('on')) findShut();
    return;
  }
  if (typing || sheet || e.altKey || e.metaKey) return;
  if (e.key === '/' || (e.ctrlKey && e.key === 'f')) { e.preventDefault(); findOpen(); return; }
  if (e.ctrlKey) return;
  const k = e.key.length === 1 ? e.key.toLowerCase() : e.key;
  // The control under the pointer, if it is one that turns.
  const at = tipAt && tipAt.node && tipAt.node.isConnected && tipAt.node._step ? tipAt.node : null;
  if (k === '?') { e.preventDefault(); helpShow(!helpOn); }
  else if (foc && (k === 'ArrowLeft' || k === 'ArrowRight')) { e.preventDefault(); focusStep(k === 'ArrowLeft' ? -1 : 1); }
  else if (at && (k === 'ArrowUp' || k === 'ArrowDown')) { e.preventDefault(); at._step(k === 'ArrowUp' ? 1 : -1, e.shiftKey); }
  else if (at && (k === 'Backspace' || k === 'Delete') && at._back) { e.preventDefault(); at._back(); }
  else if (k === 'Enter' && tipAt && tipAt.key && home[tipAt.key] && !foc) { e.preventDefault(); const w = home[tipAt.key]; focusOpen(w[0], w[1], tipAt.key); }
  else if (KEYS[k] && !e.repeat && !helpOn) { e.preventDefault(); KEYS[k](); tick(); }
});

const CSS = `
html.bd-open { overflow: hidden; }
#board { display: none; position: fixed; inset: 0; z-index: 40; background: #070808; overflow: hidden; user-select: none; -webkit-user-select: none;
  font: 10px/1.15 "Helvetica Neue", Arial, sans-serif; color: #d9d3c1; }
#board.open { display: block; }
#board * { box-sizing: border-box; }
.bd-stage { position: absolute; left: 0; top: 0; height: 1080px; transform-origin: 0 0; padding: 10px 10px 6px; display: grid; grid-template-rows: 198px minmax(0, 1fr) 382px 12px; gap: 8px;
  background: repeating-linear-gradient(90deg, #0000 0 2px, #ffffff05 2px 3px), linear-gradient(#2b2d2c, #1c1e1d 40%, #161817);
  border-radius: 6px; box-shadow: inset 0 0 0 2px #050505, inset 0 2px 0 3px #ffffff12; }
.bd-plate { position: relative; border-radius: 4px; background: linear-gradient(#262928, #1d201f); box-shadow: inset 0 1px 0 #ffffff17, inset 0 -1px 0 #000a, 0 0 0 1px #0b0c0c; }
/* a screw in each corner of a plate */
.bd-plate::before, .bd-plate::after { content: ""; position: absolute; top: 4px; width: 5px; height: 5px; border-radius: 50%; background: radial-gradient(circle at 35% 35%, #8a8a84, #2b2b29 70%); box-shadow: 0 0 0 .5px #000; pointer-events: none; }
.bd-plate::before { left: 3px; } .bd-plate::after { right: 3px; }

.bd-top { display: grid; grid-template-columns: 176px 316px minmax(0, 1.5fr) minmax(0, 1fr) 624px; gap: 8px; min-height: 0; }
.bd-brand { padding: 16px 13px 8px; display: flex; flex-direction: column; gap: 5px; }
.bd-logo { font: 800 22px/1 "Helvetica Neue", Arial, sans-serif; letter-spacing: .14em; color: #e9e2cd; text-shadow: 0 -1px 0 #000, 0 1px 0 #ffffff22; }
.bd-brow { display: flex; align-items: center; align-content: flex-start; justify-content: space-between; gap: 6px 8px; flex-wrap: wrap; flex: none; }
.bd-viz { flex: 1 0 100%; font: 800 10px/1 "Helvetica Neue", Arial, sans-serif; letter-spacing: .2em; color: #f4efe2; cursor: pointer; height: 24px; padding: 0 9px; border: 0; border-radius: 4px;
  background: linear-gradient(100deg, #12705e 0%, #2c4fae 34%, #7a2f9a 64%, #c2582c 100%); box-shadow: inset 0 0 0 1px #0008, inset 0 1px 0 #ffffff3a, 0 1px 0 #ffffff14; text-shadow: 0 1px 0 #0009; }
.bd-viz:hover { filter: brightness(1.18) saturate(1.1); }
.bd-viz .n { display: none; }
.phone .bd-brow { margin-right: auto; gap: 10px; }
.phone .bd-brow .bd-logo { margin-right: 0; }
.phone .bd-brow { flex-wrap: nowrap; }
.phone .bd-viz { height: auto; min-height: 34px; padding: 6px 14px; font-size: 10px; flex: none; border-radius: 99px; }
.phone .bd-viz .w { display: none; }
.phone .bd-viz .n { display: inline; }
.bd-sub { font-size: 8.5px; letter-spacing: .22em; color: #f0a63a; }
.bd-eng { display: flex; align-items: center; gap: 7px; margin-top: auto; font-size: 9.5px; letter-spacing: .14em; color: #a9a392; }
.bd-back { display: flex; align-items: center; justify-content: center; gap: 5px; font-size: 9px; font-weight: 600; letter-spacing: .12em; color: #a9a392; cursor: pointer; padding: 6px 8px; border-radius: 3px; background: #131514; box-shadow: inset 0 0 0 1px #000, 0 1px 0 #ffffff14; text-align: center; white-space: pre; }
.bd-back:hover { color: #fff; }
.bd-back.off { opacity: .4; cursor: default; } .bd-back.off:hover { color: #a9a392; }
.bd-back .bd-led { width: 6px; height: 6px; }
.bd-eng.can { cursor: pointer; padding: 5px 8px; margin-left: -8px; margin-right: -8px; border-radius: 3px; background: #131514; box-shadow: inset 0 0 0 1px #000, 0 1px 0 #ffffff14; }
.bd-eng.can:hover { color: #fff; }
.bd-out { display: flex; align-items: center; gap: 6px; font-size: 8.5px; letter-spacing: .16em; color: #a9a392; margin: 0 -8px; }
.bd-out select { flex: 1; min-width: 0; width: auto; height: 22px; min-height: 0; margin: 0; font: 600 10px "Helvetica Neue", Arial, sans-serif; color: #e9e2cd; background: #131514; border: 0; border-radius: 3px; padding: 4px 3px; box-shadow: inset 0 0 0 1px #000, 0 1px 0 #ffffff14; cursor: pointer; }
.bd-foot { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 3px; margin: 0 -9px; }
.bd-foot .bd-back { padding: 5px 1px; font-size: 7.5px; letter-spacing: .06em; }

.bd-transport { padding: 16px 12px 12px; display: grid; grid-template-columns: 1.2fr 1fr 1fr 1fr; grid-template-rows: 1fr 1fr; gap: 8px; }
.bd-btn { position: relative; cursor: pointer; border-radius: 5px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 7px;
  background: linear-gradient(#3d403e, #262827); box-shadow: 0 3px 0 #0c0d0c, 0 4px 5px #000a, inset 0 1px 0 #ffffff26; --c: #e9e2cd; }
.bd-btn:hover { background: linear-gradient(#484b49, #2c2e2d); }
.bd-btn:active { transform: translateY(2px); box-shadow: 0 1px 0 #0c0d0c, inset 0 1px 0 #ffffff26; }
.bd-btn span { font-weight: 700; font-size: 9.5px; letter-spacing: .1em; color: #d9d3c1; text-align: center; }
.bd-btn i { width: 22px; height: 6px; border-radius: 2px; background: #151615; box-shadow: inset 0 1px 1px #000; }
.bd-btn.on i { background: var(--c); box-shadow: 0 0 8px var(--c), 0 0 2px #fff; }
.bd-btn.go { --c: #5dfc9a; } .bd-btn.amber { --c: #ffb640; } .bd-btn.red { --c: #ff5a4a; }
.bd-btn.big { grid-row: span 2; } .bd-btn.big span { font-size: 15px; } .bd-btn.big i { width: 44px; height: 9px; }
.bd-btn.off { opacity: .45; cursor: default; }

/* the two screens */
.bd-lcd { position: relative; border-radius: 5px; padding: 9px 16px 12px; overflow: hidden; min-width: 0; display: flex; flex-direction: column;
  font: 9px/1.27 ui-monospace, "SF Mono", Menlo, Consolas, monospace; color: #86f7b0; text-shadow: 0 0 6px #3cff8a66;
  background: radial-gradient(ellipse at 50% 0, #123322, #07160e 75%); box-shadow: inset 0 0 0 3px #0a0b0a, inset 0 0 0 4px #3a3d3b, inset 0 6px 22px #000; }
.bd-lcd::after { content: ""; position: absolute; inset: 0; pointer-events: none; background: repeating-linear-gradient(#0000 0 2px, #0000002e 2px 3px), linear-gradient(115deg, #ffffff0d, #0000 35%); }
/* One size of type, small enough for the longest text at the desk's usual shape, and it never changes: text that moved as it was resized was worse than small text. The first screen's lines wrap (its name does not), and on a narrow window what is over is cut at the bottom. */
.bd-lcd > * { flex: none; }
#board:not(.phone) .bd-facts, #board:not(.phone) .bd-lcd pre { flex: 1 1 0; min-height: 0; overflow: hidden; }
.bd-lcd b, .bd-lcd span, .bd-lcd pre, .bd-lcdline, .bd-lcdsub { overflow-wrap: anywhere; }
.bd-main { padding-bottom: 33px; }
.bd-lcdhead { display: flex; align-items: baseline; gap: 0 16px; }
/* The name is one line always (his word, 2026-12-30): smaller than it was, made smaller still where a long one would not fit (fitTitle), and ending in dots past that. So the facts under it keep their lines. */
.bd-lcdhead b { flex: 1 1 auto; min-width: 0; font-size: 1.28em; line-height: 1.2; letter-spacing: .03em; color: #5fae7e; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.bd-lcdhead b.live { color: #c4ffdb; }
.bd-lcdhead em { flex: none; font-style: normal; font-weight: 700; font-size: 1.28em; line-height: 1.2; color: #c4ffdb; white-space: nowrap; }
.bd-lcdsub { color: #5fae7e; font-size: .93em; margin-bottom: .4em; }
#board:not(.phone) .bd-facts { font-size: .93em; }
.bd-facts > div { display: grid; grid-template-columns: 7.6em minmax(0, 1fr); gap: 0 .7em; }
.bd-facts span { font-size: .72em; line-height: 1.76; letter-spacing: .14em; text-transform: uppercase; color: #3f8a5e; white-space: nowrap; text-align: right; }
.bd-facts b { font-weight: 400; color: #86f7b0; }
.bd-facts .plain { display: block; } .bd-facts .plain b { color: #6fd596; }
.bd-run { position: absolute; left: 16px; right: 16px; bottom: 17px; display: flex; align-items: center; gap: 6px; }
.bd-run span { font: 700 7px "Helvetica Neue", Arial, sans-serif; letter-spacing: .16em; color: #3f8a5e; text-shadow: none; }
.bd-run .bar { flex: 0 0 19%; margin-right: 10px; } .bd-run .step { flex: 1; }
.bd-run .bd-ladder i { flex: 1; width: auto; height: 6px; border-radius: 1px; background: #0f2a1b; box-shadow: none; --c: #c4ffdb; }
.bd-run .step i:nth-child(4n+1) { background: #1d4d32; }
.bd-run .bd-ladder i.on { background: var(--c); box-shadow: 0 0 6px #3cff8a; }
.bd-prog { position: absolute; left: 16px; right: 16px; bottom: 9px; height: 3px; background: #0f2a1b; }
.bd-prog i { display: block; height: 100%; width: 0; background: #86f7b0; box-shadow: 0 0 6px #3cff8a; transition: width .4s linear; }
.bd-lcdline { }
.bd-lcdcap { font-size: 8.5px; letter-spacing: .2em; color: #3f8a5e; margin-top: 3px; }
.bd-lcd pre { margin: 1px 0 0; font: inherit; white-space: pre-wrap; color: #6fd596; }
.bd-side .bd-lcdline { font-size: 1.15em; color: #c4ffdb; margin-bottom: 2px; }
.bd-side canvas { display: block; width: 100%; height: 34px; margin-top: 2px; }
/* The second screen's lines are one line each, so the four last moved and the tape's line always fit: a long one ends in dots. */
.bd-side pre, .bd-side .bd-lcdline { white-space: pre; overflow: hidden; text-overflow: ellipsis; }

/* the meters */
.bd-meters { padding: 14px 12px 8px; display: grid; grid-template-columns: 1fr 212px; gap: 12px; }
.bd-vus { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; align-items: center; }
.bd-vu { border-radius: 4px; padding: 3px 3px 0; background: #0b0c0b; box-shadow: inset 0 1px 2px #000, 0 1px 0 #ffffff1c; }
.bd-vu svg { display: block; width: 100%; border-radius: 2px; transition: opacity .3s; }
.bd-vu.off svg { opacity: .4; }
.bd-vuread { padding: 3px 0 3px; text-align: center; font: 600 10px ui-monospace, "SF Mono", Menlo, Consolas, monospace; font-variant-numeric: tabular-nums; color: #7dffb0; text-shadow: 0 0 6px #37e08666; }
.bd-vuface { fill: #efe3bd; } .bd-vulip { fill: #17130c; }
.bd-vuarc { fill: none; stroke: #2a2416; stroke-width: 1.2; } .bd-vuarc.red { stroke: #c23a26; stroke-width: 3; }
.bd-vutick { stroke: #2a2416; stroke-width: 1; } .bd-vutick.red { stroke: #c23a26; }
.bd-vunum { font: 6px Arial, sans-serif; fill: #2a2416; text-anchor: middle; } .bd-vunum.red { fill: #c23a26; }
.bd-vuname { font: 700 5.5px Arial, sans-serif; letter-spacing: .12em; fill: #6b5f43; text-anchor: middle; }
.bd-needle { stroke: #17130c; stroke-width: 1.1; transform-origin: 60px 80px; transform: rotate(-50deg); transition: transform .12s linear; }
.bd-mside { display: flex; gap: 11px; align-items: center; }
.bd-mcol { display: flex; flex-direction: column; align-items: center; gap: 4px; justify-content: center; }
.bd-mcol label, .bd-crow label { font-size: 7.5px; font-weight: 700; letter-spacing: .12em; color: #a9a392; }
.bd-meters .num { font: 600 9px ui-monospace, "SF Mono", Menlo, Consolas, monospace; font-variant-numeric: tabular-nums; letter-spacing: 0; color: #d9d3c1; }
.bd-crow .num { width: 27px; text-align: right; } .bd-crow .num.wide { width: auto; text-align: left; }
.bd-ladder { display: flex; gap: 2px; }
.bd-ladder i { width: 7px; height: 9px; border-radius: 1px; background: #101110; box-shadow: inset 0 1px 1px #000; --c: #5dfc9a; }
.bd-ladder i.on { background: var(--c); box-shadow: 0 0 5px var(--c); }
.bd-ladder.gr { flex-direction: column; } .bd-ladder.gr i { width: 14px; height: 8px; --c: #ffb640; } .bd-ladder.gr i:nth-child(n+5) { --c: #ff5a4a; }
.bd-cond { flex: 1; min-width: 0; display: flex; flex-direction: column; justify-content: center; gap: 8px; }
.bd-crow { display: flex; align-items: center; gap: 6px; } .bd-crow label { width: 45px; flex: none; }
.bd-bar { flex: 1; height: 7px; border-radius: 2px; background: #101110; box-shadow: inset 0 1px 1px #000, 0 1px 0 #ffffff12; overflow: hidden; }
.bd-bar i { display: block; height: 100%; width: 0; transition: width .35s ease-out, background .35s; background: #5dfc9a; }
.bd-vers { flex: 1; display: flex; gap: 3px; }
.bd-vers span { flex: 1; padding: 3px 0; border-radius: 2px; text-align: center; font-size: 7px; font-weight: 700; letter-spacing: .08em; background: #101110; color: #6c675b; box-shadow: inset 0 1px 1px #000; }
.bd-vers span.on { background: #5aa9f5; color: #06121f; box-shadow: 0 0 6px #5aa9f5; }

.bd-led { display: block; width: 9px; height: 9px; border-radius: 50%; background: radial-gradient(circle at 35% 30%, #3a3a36, #0d0d0c 70%); box-shadow: 0 0 0 1px #000, 0 1px 0 #ffffff1c; --c: #ffb640; flex: none; }
.bd-led.on { background: radial-gradient(circle at 35% 30%, #fff, var(--c) 45%); box-shadow: 0 0 0 1px #000, 0 0 7px var(--c); }
.bd-led.go { --c: #5dfc9a; } .bd-led.red { --c: #ff5a4a; }

/* the modules of knobs */
.bd-flow { display: flex; flex-wrap: wrap; gap: 6px; align-content: space-between; min-height: 0; min-width: 0; overflow: hidden; --rows: 3; --cw: 56px; --kf: .5; --ks: calc(var(--cw) * var(--kf)); }
.bd-mod { flex: 1 0 auto; padding: 6px 6px 4px; --c: #f0a63a; box-shadow: inset 0 2px 0 color-mix(in srgb, var(--c) 75%, #0000), inset 0 -1px 0 #000a, 0 0 0 1px #0b0c0c; }
.bd-mod h4, .bd-presets h4 { margin: 0 12px 3px; font: 700 8.5px/11px "Helvetica Neue", Arial, sans-serif; letter-spacing: .2em; text-transform: uppercase; color: var(--c, #e9e2cd); white-space: nowrap; }
.bd-mod h4 { cursor: zoom-in; }
.bd-mod h4::after { content: "  \\2922"; letter-spacing: 0; opacity: .35; }
.bd-mod h4:hover { color: #fff; } .bd-mod h4:hover::after { opacity: 1; }
.bd-grid { display: grid; grid-auto-flow: column; grid-template-rows: repeat(var(--rows), calc(var(--ks) + 27px)); grid-auto-columns: var(--cw); justify-content: space-evenly; }
.bd-k { display: flex; flex-direction: column; align-items: center; min-width: 0; --r: 0; --a: 0; --b: 0; }
.bd-k label { margin-top: 2px; width: 100%; padding: 0 1px; text-align: center; font-size: clamp(6.8px, calc(var(--cw) * .143), 10px); line-height: 1.12; color: #d5cfbd; overflow: hidden; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow-wrap: anywhere; transition: color .2s; }
.bd-ring { width: var(--ks); height: var(--ks); border-radius: 50%; display: grid; place-items: center; flex: none;
  background: conic-gradient(from 225deg, #0b0c0b 0 calc(var(--a) * 270deg), var(--c) 0 calc(var(--b) * 270deg), #0b0c0b 0 270deg, #0000 0); filter: drop-shadow(0 1px 0 #ffffff14); }
.bd-cap { width: 76%; height: 76%; border-radius: 50%; position: relative; transform: rotate(calc(-135deg + var(--r) * 270deg)); transition: transform .18s ease-out, filter .2s;
  background: radial-gradient(circle at 50% 28%, #5a5d5b, #2a2c2b 55%, #171817); box-shadow: 0 2px 3px #000c, inset 0 1px 0 #ffffff33, 0 0 0 1.5px #1c1e1d; }
.bd-cap i { position: absolute; left: 50%; top: 5%; width: 2px; height: 40%; margin-left: -1px; border-radius: 1px; background: #f5efe0; }
.bd-ring.bd-live:hover .bd-cap { filter: brightness(1.25); }
.bd-k.k1 > label { color: #d9b9ff; } .bd-k.k2 > label { color: #ff9f8c; }
.bd-k.k1 .bd-cap i { background: #c58af9; } .bd-k.k2 .bd-cap i { background: #f2674e; }
/* at nothing: dim, so that what the preset uses stands out */
.bd-k.nil > label { color: #8a8577; } .bd-k.nil.k1 > label { color: #8e7aa8; } .bd-k.nil.k2 > label { color: #a8705f; }
.bd-k.nil .bd-cap { filter: brightness(.7); } .bd-k.nil .bd-ring.bd-live:hover .bd-cap { filter: brightness(1); }
.bd-k.mini.nil .bd-cap { filter: brightness(.5); }
.bd-k:hover > label { color: #fff; }
.bd-bpm, .bd-read { justify-content: center; }
.bd-bpmnum, .bd-readnum { min-width: 86%; padding: 2px 3px; border-radius: 3px; text-align: center; background: #07160e; box-shadow: inset 0 1px 3px #000, 0 1px 0 #ffffff1c; color: #7dffb0; text-shadow: 0 0 6px #37e08666;
  font: 700 calc(var(--ks) * .52)/1.25 ui-monospace, "SF Mono", Menlo, Consolas, monospace; font-variant-numeric: tabular-nums; }
.bd-readnum { font-size: calc(var(--ks) * .4); }
.bd-sname.on { color: #fff; text-shadow: 0 0 6px #ffb640, 0 0 2px #ffb640; }
.bd-k.hot .bd-ring { filter: drop-shadow(0 0 5px var(--c)) brightness(1.35); }
.bd-k.hot > label { color: #fff; }
.bd-k.none { visibility: hidden; }
/* in your hands (white), and leaning on this track (amber) */
.bd-k.mine .bd-ring { box-shadow: 0 0 0 1.5px #fff, 0 0 7px #fffc; }
.bd-k.lean .bd-ring { box-shadow: 0 0 0 1.5px #ffb43c, 0 0 6px #ffb43caa; }
.bd-sw.mine .bd-led { outline: 1.5px solid #fff; outline-offset: 2px; } .bd-sw.lean .bd-led { outline: 1.5px solid #ffb43c; outline-offset: 2px; }
.bd-fader.mine .bd-fcap { box-shadow: 0 0 0 1.5px #fff, 0 0 8px #fff; } .bd-fader.lean .bd-fcap { box-shadow: 0 0 0 1.5px #ffb43c, 0 0 7px #ffb43c; }
.bd-skey.lit.mine { outline: 1.5px solid #fff; outline-offset: 1px; }
.bd-ring.bd-live, .bd-fader.bd-live { cursor: ns-resize; }
.bd-sw.bd-live, .bd-push { cursor: pointer; }
.grab .bd-cap, .grab .bd-fcap { transition: none; }
.bd-sw.held .bd-led { background: radial-gradient(circle at 35% 30%, #fff, var(--c) 45%); box-shadow: 0 0 0 1px #000, 0 0 7px var(--c); }
.bd-key { width: calc(var(--ks) * .8); height: calc(var(--ks) * .62); margin: calc(var(--ks) * .19) 0; border-radius: 3px; background: linear-gradient(#4a4d4b, #2a2c2b); box-shadow: 0 2px 0 #0c0d0c, 0 3px 4px #000a, inset 0 1px 0 #ffffff30, inset 0 -3px 0 var(--c); }
.bd-push:hover .bd-key { background: linear-gradient(#585b59, #303231); }
.bd-push:active .bd-key { transform: translateY(2px); box-shadow: 0 0 0 #0c0d0c, inset 0 1px 0 #ffffff30, inset 0 -3px 0 var(--c); }
.bd-push.hot .bd-key { filter: brightness(1.5); }
.bd-push.off { opacity: .45; cursor: default; }
.bd-push.lit .bd-key { box-shadow: 0 2px 0 #0c0d0c, 0 0 9px var(--c), inset 0 1px 0 #ffffff30, inset 0 -8px 0 var(--c); }
.bd-push.lit label { color: #fff; }
/* rows of small keys of which one is lit: the bass's styles and the echo's times, two to a knob's height */
.bd-styles { grid-template-rows: repeat(calc(var(--rows) * 2), calc((var(--ks) + 27px) / 2)); grid-auto-columns: calc(var(--cw) * 1.3); }
.bd-skey { justify-content: center; margin: 2px; border-radius: 3px; cursor: pointer; background: linear-gradient(#4a4d4b, #2a2c2b); box-shadow: 0 1px 0 #0c0d0c, 0 2px 3px #0008, inset 0 1px 0 #ffffff30, inset 0 -2px 0 var(--c); }
.bd-skey:hover { background: linear-gradient(#585b59, #303231); }
.bd-skey label { margin: 0; cursor: pointer; pointer-events: none; }
.bd-skey small { display: none; }
.bd-skey:active { transform: translateY(1px); }
.bd-skey.lit { background: var(--c); box-shadow: 0 1px 0 #0c0d0c, 0 0 9px var(--c), inset 0 1px 0 #ffffff60; }
.bd-skey.lit label { color: #101110; font-weight: 700; }
.bd-skey.hot { filter: brightness(1.35); }
.bd-sw .bd-led { margin: calc((var(--ks) - 11px) / 2) 0; width: 11px; height: 11px; --c: var(--mc, #5dfc9a); }
.bd-mod .bd-sw .bd-led { --c: #5dfc9a; }
.bd-sw:hover .bd-led:not(.on) { background: radial-gradient(circle at 35% 30%, #5a5a54, #151514 70%); }
.bd-reels { grid-column: span 2; }
.bd-reelbox { height: var(--ks); display: flex; gap: 6px; }
.bd-reels svg { height: 100%; aspect-ratio: 1; fill: #101110; stroke: #8c8676; stroke-width: 1.6; animation: bd-spin var(--spin, 2s) linear infinite; animation-play-state: paused; }
.bd-reels.run svg { animation-play-state: running; }
@keyframes bd-spin { to { transform: rotate(360deg); } }
.bd-wait { margin: auto; font: 700 14px ui-monospace, monospace; letter-spacing: .3em; color: #6c675b; }

/* the label by the hand */
.bd-tip { display: none; position: fixed; z-index: 6; max-width: 330px; padding: 7px 10px 8px; border-radius: 4px; pointer-events: none; background: #07160e; box-shadow: 0 0 0 1px #3a3d3b, 0 6px 18px #000c;
  font: 12px/1.35 ui-monospace, "SF Mono", Menlo, Consolas, monospace; color: #c4ffdb; }
.bd-tip.on { display: block; }
.bd-tip > * { display: block; font-style: normal; } .bd-tip > :empty { display: none; }
.bd-tip b { font-weight: 700; } .bd-tip.k1 b { color: #d9b9ff; } .bd-tip.k2 b { color: #ff9f8c; }
.bd-tip em { font-size: 15px; font-weight: 700; color: #7dffb0; text-shadow: 0 0 6px #37e08666; }
.bd-tip span { margin-top: 3px; color: #7fcf9f; font-size: 10.5px; }
.bd-tip small { margin-top: 3px; color: #ffd27a; font-size: 10.5px; }
.bd-tip i { margin-top: 4px; color: #3f8a5e; font-size: 9.5px; }

/* the strips */
.bd-low { display: grid; gap: 8px; min-height: 0; }
.bd-low > * { min-width: 0; min-height: 0; }
.bd-strips { display: flex; padding: 12px 10px 8px; overflow: hidden; }
.bd-gutter, .bd-strip { display: grid; grid-template-rows: 11px 22px 25px 25px 25px 25px 16px 13px 21px minmax(0, 1fr); justify-items: center; align-items: center; }
.bd-gutter { width: 58px; flex: none; justify-items: end; padding-right: 7px; }
.bd-gutter span { font-size: 7px; letter-spacing: .1em; color: #8f8a7b; white-space: nowrap; }
.bd-gutter > span:nth-child(3) { color: #f0a63a; } .bd-gutter > span:nth-child(4) { color: #8bd450; } .bd-gutter > span:nth-child(5) { color: #5aa9f5; }
.bd-scale { position: relative; width: 100%; height: 100%; }
.bd-scale span { position: absolute; right: -5px; bottom: calc(6.5px + var(--y) * (100% - 13px)); transform: translateY(50%); font-variant-numeric: tabular-nums; letter-spacing: 0; }
.bd-scale span::after { content: ""; display: inline-block; width: 5px; height: 1px; margin-left: 3px; vertical-align: middle; background: #8f8a7b; }
.bd-strip { flex: 1 1 0; min-width: 0; max-width: 60px; border-left: 1px solid #0c0d0c; --g: #d9d3c1; box-shadow: inset 1px 0 0 #ffffff0d, inset 0 2px 0 color-mix(in srgb, var(--g) 60%, #0000); transition: background .2s; }
.bd-strip.gap { margin-left: 7px; }
.bd-strip.vis { --g: #5aa9f5; background: #5aa9f508; } .bd-strip.fx { --g: #f0a63a; background: #f0a63a0b; } .bd-strip.out { --g: #ff8fb0; background: #ff8fb00a; } .bd-strip.tape { --g: #4fd1c5; background: #4fd1c50b; } .bd-strip.room { --g: #8f8a7b; background: #ffffff08; }
.bd-sgroup { justify-self: start; padding: 3px 0 0 4px; font-size: 6.5px; font-weight: 700; letter-spacing: .16em; white-space: nowrap; color: var(--g); }
.bd-sname { font-size: 8px; line-height: 1.05; text-align: center; color: #e9e2cd; padding: 0 1px; overflow: hidden; max-height: 22px; overflow-wrap: anywhere; font-weight: 600; cursor: zoom-in; }
.bd-sname:hover { color: #fff; text-decoration: underline; }
.bd-strip.muted { background: #ff4a3a12; }
.bd-strip.muted > :not(.bd-cut):not(.bd-sname):not(.bd-sgroup) { opacity: .38; }
.bd-strip.muted .bd-sname { color: #ff8a7a; }
.bd-k.mini { --ks: 20px; }
.bd-throws { display: flex; }
.bd-sw.tiny { padding: 3px 1.5px; } .bd-sw.cut { padding: 4px 2px; }
.bd-sw.tiny .bd-led { width: 8px; height: 8px; margin: 0; border-radius: 2px; --c: inherit; }
.bd-sw.tiny.pre .bd-led { width: 16px; height: 6px; }
.bd-sw.cut .bd-led { width: 24px; height: 11px; margin: 0; border-radius: 2px; --c: inherit; background: linear-gradient(#34201d, #1c1211); }
.bd-sw.cut .bd-led.on { background: linear-gradient(#ff8a7a, #ff3a2a); }
.bd-sw.hot .bd-led { outline: 1px solid #fff8; outline-offset: 1px; }
.bd-fader { position: relative; width: 100%; height: 100%; --x: 0; --z: .91; background: repeating-linear-gradient(#0000 0 9px, #ffffff12 9px 10px) center / 16px 100% no-repeat; }
/* where 0 dB is */
.bd-fader::before { content: ""; position: absolute; left: calc(50% - 10px); width: 20px; height: 1px; bottom: calc(6px + var(--z) * (100% - 13px)); background: #ffffff66; }
.bd-slot { position: absolute; left: 50%; top: 6px; bottom: 6px; width: 4px; margin-left: -2px; border-radius: 2px; background: #060606; box-shadow: inset 0 1px 2px #000, 0 0 0 1px #ffffff12; }
.bd-lv { position: absolute; left: calc(50% + 12px); top: 6px; bottom: 6px; width: 5px; border-radius: 1px; background: #060606; overflow: hidden; pointer-events: none; }
.bd-lv i { position: absolute; left: 0; right: 0; bottom: 0; height: 0; transition: height .1s linear; background: linear-gradient(to top, #2fbf71 0 70%, #ffb640 70% 88%, #ff5a4a 88%); background-size: 100% var(--fh, 190px); background-position: bottom; }
.bd-fcap { position: absolute; left: 50%; width: 22px; height: 13px; margin-left: -11px; bottom: calc(var(--x) * (100% - 13px)); border-radius: 2px; transition: bottom .18s ease-out;
  background: linear-gradient(#d9d3c1 0 2px, #56595a 2px 5px, #f5efe0 5px 7px, #3b3d3d 7px 11px, #1c1d1d 11px); box-shadow: 0 3px 4px #000d, 0 0 0 1px #0b0c0c; }
.bd-fader:hover .bd-fcap { filter: brightness(1.2); }
.bd-fader.hot .bd-fcap { box-shadow: 0 0 9px #f5e9c4, 0 0 0 1px #fff; }

/* the presets */
.bd-presets { padding: 7px 8px 6px; overflow: hidden; --pf: 9px; display: flex; flex-direction: column; }
.bd-phead { display: flex; align-items: center; gap: 4px; margin: 0 6px 5px 12px; }
.bd-phead h4 { margin: 0 auto 0 0; }
.bd-phead .bd-back { padding: 3px 6px; font-size: 7.5px; }
.bd-pcols { column-count: 3; column-gap: 8px; flex: 1; min-height: 0; column-fill: auto; font-size: var(--pf); }
.bd-pgrp { break-inside: avoid; margin-bottom: .5em; }
.bd-pgrp h5 { margin: 0 0 .15em; font: 700 .78em/1.2 "Helvetica Neue", Arial, sans-serif; letter-spacing: .12em; text-transform: uppercase; color: #8f8a7b; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.bd-pre { display: flex; align-items: center; gap: .45em; padding: .16em .4em; margin-bottom: .14em; border-radius: 2px; cursor: pointer; white-space: nowrap; overflow: hidden;
  background: linear-gradient(#353836, #262827); box-shadow: 0 1px 0 #0a0a0a, inset 0 1px 0 #ffffff1c; line-height: 1.25; }
.bd-pre:hover { background: linear-gradient(#454846, #303231); color: #fff; }
.bd-pre i { width: .55em; height: .55em; border-radius: 50%; background: #0d0d0c; flex: none; }
.bd-pre.on i { background: #5dfc9a; box-shadow: 0 0 5px #5dfc9a; }
.bd-pre.on { color: #fff; background: linear-gradient(#3f5347, #26342c); }
.bd-pre span { overflow: hidden; text-overflow: ellipsis; }

/* along the bottom: what the marks mean */
.bd-rail { display: flex; align-items: center; gap: 13px; padding: 0 6px; margin-top: -2px; min-width: 0; overflow: hidden; white-space: nowrap; font-size: 7.5px; font-weight: 700; letter-spacing: .14em; color: #8f8a7b; }
.bd-leg { flex: none; cursor: default; }
.bd-leg::before { content: ""; display: inline-block; width: 7px; height: 7px; margin-right: 5px; border-radius: 50%; vertical-align: -1px; background: currentColor; }
.bd-leg.bay { color: var(--c); } .bd-leg.bay::before { border-radius: 1px; height: 3px; width: 10px; vertical-align: 2px; }
/* a mark of the legend under the pointer: what it marks stays lit */
.bd-mod, .bd-strips { transition: opacity .12s; }
#board[data-leg="riddim"] .bd-mod:not([data-bay="riddim"]), #board[data-leg="show"] .bd-mod:not([data-bay="show"]), #board[data-leg="sound"] .bd-mod:not([data-bay="sound"]), #board[data-leg="outside"] .bd-mod:not([data-bay="outside"]), #board[data-leg="desk"] .bd-mod:not([data-bay="desk"]), #board[data-leg="riddim"] .bd-strips, #board[data-leg="show"] .bd-strips, #board[data-leg="sound"] .bd-strips, #board[data-leg="outside"] .bd-strips { opacity: .18; }
#board[data-leg="riddim"] .bd-mod[data-bay="riddim"], #board[data-leg="show"] .bd-mod[data-bay="show"], #board[data-leg="sound"] .bd-mod[data-bay="sound"], #board[data-leg="outside"] .bd-mod[data-bay="outside"], #board[data-leg="desk"] .bd-mod[data-bay="desk"], #board[data-leg="desk"] .bd-strips { box-shadow: inset 0 2px 0 var(--c, #b9d86a), 0 0 0 1px var(--c, #b9d86a), 0 0 14px color-mix(in srgb, var(--c, #b9d86a) 55%, #0000); }
#board[data-leg="k1"] :is(.bd-dials, .bd-strips, .bd-rack) :is(.bd-k, .bd-sw, .bd-fader, .bd-skey, .bd-push):not(.k1), #board[data-leg="k2"] :is(.bd-dials, .bd-strips, .bd-rack) :is(.bd-k, .bd-sw, .bd-fader, .bd-skey, .bd-push):not(.k2), #board[data-leg="mine"] :is(.bd-dials, .bd-strips, .bd-rack) :is(.bd-k, .bd-sw, .bd-fader, .bd-skey, .bd-push):not(.mine), #board[data-leg="lean"] :is(.bd-dials, .bd-strips, .bd-rack) :is(.bd-k, .bd-sw, .bd-fader, .bd-skey, .bd-push):not(.lean), #board[data-leg="hot"] :is(.bd-dials, .bd-strips, .bd-rack) :is(.bd-k, .bd-sw, .bd-fader, .bd-skey, .bd-push):not(.hot), #board[data-leg="nil"] :is(.bd-dials, .bd-strips, .bd-rack) :is(.bd-k, .bd-sw, .bd-fader, .bd-skey, .bd-push):not(.nil) { opacity: .16; }
.bd-leg.k1 { color: #c58af9; } .bd-leg.k2 { color: #f2674e; }
.bd-leg.mine, .bd-leg.lean, .bd-leg.hot { color: #c9c3b1; }
.bd-leg.mine::before { background: #0000; box-shadow: 0 0 0 1.5px #fff, 0 0 5px #fffa; }
.bd-leg.lean::before { background: #0000; box-shadow: 0 0 0 1.5px #ffb43c; }
.bd-leg.hot::before { background: #f5efe0; box-shadow: 0 0 6px 1px #fff; }
.bd-leg.nil { color: #6c675b; }
.bd-sep { flex: none; width: 1px; height: 9px; background: #3a3d3b; }
.bd-how { margin-left: auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; font-size: 9px; font-weight: 400; letter-spacing: .03em; color: #7f7a6d; }

/* over the desk: a closer look, the help, the search */
.bd-shade { display: none; position: absolute; inset: 0; z-index: 3; border-radius: 6px; background: #000000b8; }
.bd-shade.on { display: block; }
.bd-focus { display: none; position: absolute; z-index: 4; left: 50%; top: 50%; transform: translate(-50%, -50%); width: calc(var(--cols, 4) * 252px + 44px); max-width: calc(100% - 60px); max-height: 1030px; overflow: auto; padding: 16px 22px 20px;
  border-radius: 8px; --c: #e9e2cd; --ks: 46px; --cw: 96px; background: linear-gradient(#2c2f2e, #1d201f); box-shadow: inset 0 3px 0 var(--c), 0 0 0 1px #000, 0 30px 90px #000; }
.bd-focus.on { display: block; }
.bd-fhead { display: flex; align-items: center; gap: 12px; margin-bottom: 14px; }
.bd-chip { flex: none; padding: 3px 7px; border-radius: 2px; font: 700 9px "Helvetica Neue", Arial, sans-serif; letter-spacing: .18em; color: #101110; background: var(--c); }
.bd-fhead h3 { margin: 0; font: 800 20px/1 "Helvetica Neue", Arial, sans-serif; letter-spacing: .1em; text-transform: uppercase; color: #f5efe0; white-space: nowrap; }
.bd-fhead small { margin-right: auto; font-size: 11px; color: #8f8a7b; }
.bd-fnav { flex: none; min-width: 30px; padding: 4px 9px 6px; border-radius: 3px; cursor: pointer; text-align: center; font: 700 16px/1 "Helvetica Neue", Arial, sans-serif; color: #c9c3b1; background: #131514; box-shadow: inset 0 0 0 1px #000, 0 1px 0 #ffffff14; }
.bd-fnav:hover { color: #fff; }
.bd-fx { padding: 8px 9px 7px; font-size: 9.5px; letter-spacing: .12em; }
.bd-fgrid { display: grid; grid-template-columns: repeat(var(--cols, 4), minmax(0, 1fr)); gap: 8px; }
.bd-fc { display: flex; gap: 11px; min-height: 76px; padding: 9px 10px; border-radius: 5px; background: #15171699; box-shadow: inset 0 0 0 1px #ffffff0d; }
.bd-fc.sought { box-shadow: inset 0 0 0 1.5px var(--c), 0 0 16px color-mix(in srgb, var(--c) 45%, #0000); }
.bd-fc > .bd-k { flex: none; width: 46px; }
.bd-ft { min-width: 0; flex: 1; display: flex; flex-direction: column; gap: 1px; }
.bd-ft b { font: 700 12px/1.2 "Helvetica Neue", Arial, sans-serif; color: #f5efe0; }
.bd-fc.k1 .bd-ft b { color: #d9b9ff; } .bd-fc.k2 .bd-ft b { color: #ff9f8c; }
.bd-ft em { font: 600 13px/1.3 ui-monospace, "SF Mono", Menlo, Consolas, monospace; font-style: normal; color: #7dffb0; }
.bd-ft span { font-size: 10px; line-height: 1.3; color: #a9a392; display: -webkit-box; -webkit-line-clamp: 4; -webkit-box-orient: vertical; overflow: hidden; }
.bd-fc.nil .bd-ft em { color: #5f9f7c; } .bd-fc.nil .bd-ft b { opacity: .72; }
.bd-sw.big .bd-led { width: 20px; height: 20px; margin: 13px 0 6px; }
.bd-fkeys { display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 12px; }
.bd-fkeys:last-child { margin-bottom: 0; }
.bd-fkeys > .bd-k { width: 96px; }
.bd-fkeys .bd-k label { font-size: 10px; -webkit-line-clamp: 3; }
.bd-fkeys > .bd-skey { margin: 0; }
.bd-fkeys > .bd-div { width: 90px; height: 34px; }
.bd-fkeys > .bd-style { width: 246px; align-items: flex-start; padding: 7px 10px 8px; }
.bd-fkeys > .bd-style label { text-align: left; font-size: 11.5px; font-weight: 700; }
.bd-fkeys > .bd-style small { display: block; margin-top: 2px; font-size: 9.5px; line-height: 1.3; color: #a9a392; pointer-events: none; }
.bd-fkeys > .bd-style.lit small { color: #101110d0; }
.bd-fstrip { display: flex; gap: 16px; }
.bd-ffader { flex: none; width: 92px; display: flex; flex-direction: column; align-items: center; gap: 6px; padding: 9px 0 10px; border-radius: 5px; background: #15171699; box-shadow: inset 0 0 0 1px #ffffff0d; }
.bd-ffader b { font: 700 12px "Helvetica Neue", Arial, sans-serif; color: #f5efe0; }
.bd-ffader .bd-fader { width: 64px; height: 300px; --fh: 288px; }
.bd-ffader em { font: 600 13px ui-monospace, "SF Mono", Menlo, Consolas, monospace; font-style: normal; color: #7dffb0; }
.bd-fright { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 12px; }
.bd-help { --cols: 4.6; --c: #f5efe0; }
.bd-hcols { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 28px; }
.bd-help p.keys { line-height: 2; }
.bd-help h5 { margin: 0 0 9px; font: 700 10px "Helvetica Neue", Arial, sans-serif; letter-spacing: .2em; text-transform: uppercase; color: #f0a63a; }
.bd-help p + h5 { margin-top: 18px; }
.bd-help p { margin: 0 0 9px; font-size: 12.5px; line-height: 1.45; color: #c9c3b1; }
.bd-help p b { color: #fff; } .bd-help b.a { color: #ffb43c; } .bd-help b.k1 { color: #d9b9ff; } .bd-help b.k2 { color: #ff9f8c; }
.bd-help kbd { display: inline-block; min-width: 22px; padding: 2px 6px; border-radius: 3px; text-align: center; font: 600 11px ui-monospace, "SF Mono", Menlo, Consolas, monospace; color: #e9e2cd; background: #131514; box-shadow: inset 0 0 0 1px #000, 0 1px 0 #ffffff22; }
.bd-find { display: none; position: absolute; z-index: 5; left: 50%; top: 14px; transform: translateX(-50%); align-items: center; gap: 12px; padding: 10px 16px; border-radius: 6px; background: #07160e; box-shadow: inset 0 0 0 1px #3a3d3b, 0 0 0 3px #0a0b0a, 0 14px 40px #000;
  font: 11px ui-monospace, "SF Mono", Menlo, Consolas, monospace; color: #5fae7e; }
.bd-find.on { display: flex; }
.bd-find span { font-size: 9px; letter-spacing: .2em; }
.bd-find input { width: 250px; height: auto; min-height: 0; margin: 0; padding: 0; border: 0; border-radius: 0; outline: 0; background: #0000; box-shadow: none; color: #c4ffdb; caret-color: #7dffb0; font: 16px ui-monospace, "SF Mono", Menlo, Consolas, monospace; user-select: text; -webkit-user-select: text; }
.bd-find input::placeholder { color: #2f6a48; }
.bd-find em { font-style: normal; white-space: nowrap; }
#board.finding .bd-k:not(.hit), #board.finding .bd-fader:not(.hit), #board.finding .bd-pre:not(.hit), #board.finding .bd-btn:not(.hit), #board.finding .bd-sname:not(.hit), #board.finding .bd-mod h4:not(.hit), #board.finding .bd-pgrp h5 { opacity: .16; }
#board.finding .bd-k.hit > label, #board.finding .bd-sname.hit, #board.finding .bd-pre.hit { color: #fff; }

/* a sheet: a part of the page itself, in the page's own dress */
.bd-sheet { --cols: 2.3; }
.bd-sheetbody { font: 16px/1.4 system-ui, sans-serif; letter-spacing: normal; color: var(--text, #dfe8e2); user-select: text; -webkit-user-select: text; }
.bd-sheetbody > * { display: block !important; }
.bd-home, .bd-pshut { display: none; }

/* the phone: the same screens and buttons over a list, and everything else full screen */
#board.phone { overflow-y: auto; -webkit-overflow-scrolling: touch; overscroll-behavior: contain; }
.phone .bd-stage { position: static; height: auto; display: block; border-radius: 0; box-shadow: none; padding: calc(env(safe-area-inset-top) + 8px) 8px calc(env(safe-area-inset-bottom) + 28px); }
.phone .bd-dials, .phone .bd-strips, .phone .bd-rack, .phone .bd-rail, .phone .bd-side, .phone .bd-tips, .phone .bd-foot, .phone .bd-sub { display: none; }
.phone .bd-top { display: flex; flex-direction: column; gap: 8px; }
.phone .bd-brand { flex-direction: row; align-items: center; gap: 10px; padding: 12px 14px; }
.phone .bd-logo { font-size: 17px; margin-right: auto; }
.phone .bd-eng { margin: 0; font-size: 10px; } .phone .bd-eng.can { margin: 0; padding: 8px 10px; }
.phone .bd-out { margin: 0; } .phone .bd-out span { display: none; } .phone .bd-out select { height: 32px; font-size: 13px; padding: 4px 6px; }
.phone .bd-lcd { font-size: 13px; padding: 11px 14px 14px; }
.phone .bd-brand { order: -2; }
/* (One height whatever the lines say, his ask of 2026-12-30: the screen was growing and shrinking under the thumb as the text changed. And every line shown, his ask of 2026-12-31, "just make the font tiny and give it enough vertical space": at 216 px and the other screens' 13 px the last lines were cut. So 10 px type and 300 px, which holds the seven kinds of line at two or three lines each on a phone 390 px wide; the name and the tempo keep their size.) */
.phone .bd-main { order: -1; height: 300px; padding-bottom: 36px; font-size: 10px; }
.phone .bd-main .bd-facts { flex: 1 1 0; min-height: 0; overflow: hidden; }
.phone .bd-lcdhead b, .phone .bd-lcdhead em { font-size: 1.22em; }
.phone .bd-main .bd-lcdhead b, .phone .bd-main .bd-lcdhead em { font-size: 16px; }
.phone .bd-run { left: 14px; right: 14px; } .phone .bd-prog { left: 14px; right: 14px; }
.phone .bd-transport { height: 168px; padding: 14px 10px 12px; }
.phone .bd-btn span { font-size: 11px; } .phone .bd-btn.big span { font-size: 18px; }
.phone .bd-meters { grid-template-columns: 1fr; padding: 14px 10px 10px; }
.phone .bd-crow label { width: 58px; font-size: 9px; } .phone .bd-meters .num { font-size: 11px; width: 36px; }
.phone .bd-vers span { font-size: 9px; padding: 5px 0; } .phone .bd-bar { height: 9px; }
.phone .bd-mcol label { font-size: 9px; }
.phone .bd-home { display: block; margin-top: 10px; }
.bd-home h5 { margin: 18px 4px 6px; font: 700 10px "Helvetica Neue", Arial, sans-serif; letter-spacing: .2em; text-transform: uppercase; color: var(--c, #a9a392); }
.bd-home h5 small { margin-left: 10px; font-weight: 400; font-size: 11px; letter-spacing: .02em; text-transform: none; color: #7f7a6d; }
.bd-hrow { display: flex; align-items: center; gap: 10px; min-height: 50px; margin-bottom: 5px; padding: 8px 14px; border-radius: 5px; cursor: pointer; --c: #8f8a7b;
  background: linear-gradient(#2a2d2c, #1f2221); box-shadow: inset 3px 0 0 var(--c), inset 0 1px 0 #ffffff14, 0 0 0 1px #0b0c0c; }
.bd-hrow:active { background: #333635; }
.bd-hrow b { font: 700 15px "Helvetica Neue", Arial, sans-serif; letter-spacing: .04em; color: #f5efe0; }
.bd-hrow small { margin-left: auto; text-align: right; font-size: 11.5px; color: #a9a392; }
.bd-hrow i { font: 400 22px/1 "Helvetica Neue", Arial, sans-serif; color: var(--c); }
.bd-tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(78px, 1fr)); gap: 5px; }
.bd-tile { padding: 10px 8px 8px; border-radius: 5px; cursor: pointer; --g: #d9d3c1; background: linear-gradient(#2a2d2c, #1f2221); box-shadow: inset 0 2px 0 color-mix(in srgb, var(--g) 60%, #0000), 0 0 0 1px #0b0c0c; }
.bd-tile.vis { --g: #5aa9f5; } .bd-tile.fx { --g: #f0a63a; } .bd-tile.out { --g: #ff8fb0; } .bd-tile.tape { --g: #4fd1c5; } .bd-tile.room { --g: #8f8a7b; }
.bd-tile b { display: block; font: 600 12px "Helvetica Neue", Arial, sans-serif; color: #f5efe0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.bd-tile span { display: block; height: 4px; margin-top: 8px; border-radius: 1px; background: #060606; overflow: hidden; }
.bd-tile span i { display: block; height: 100%; width: 0; background: #2fbf71; transition: width .1s linear; }
.bd-tile.muted b { color: #ff8a7a; } .bd-tile.muted { background: #3a2220; }
#board.finding .bd-hrow:not(.hit):not(.find), #board.finding .bd-tile:not(.hit) { opacity: .25; }
.phone .bd-wait { padding: 60px 0; text-align: center; }
/* the presets: a row in the list, the plate full screen when it is asked for */
.phone .bd-low { display: block; }
.phone .bd-presets { display: none; }
.phone.bd-presets-up .bd-presets { display: block; position: fixed; inset: 0; z-index: 4; overflow-y: auto; border-radius: 0; padding: calc(env(safe-area-inset-top) + 14px) 12px 40px; }
.phone .bd-phead { flex-wrap: wrap; gap: 6px; margin: 0 0 12px; } .phone .bd-phead h4 { font-size: 13px; width: 100%; margin-bottom: 4px; }
.phone .bd-phead .bd-back { padding: 10px 12px; font-size: 10px; flex: 1; } .phone .bd-pshut { display: flex; }
.phone .bd-pcols { column-count: 2; column-gap: 10px; column-fill: balance; font-size: 15px; }
.phone .bd-pre { padding: .6em .6em; margin-bottom: .3em; }
/* a closer look, a sheet and the help fill the phone */
.phone .bd-shade { display: none; }
.phone .bd-focus { position: fixed; inset: 0; transform: none; width: auto; max-width: none; max-height: none; border-radius: 0; padding: calc(env(safe-area-inset-top) + 14px) 12px 40px; --cols: 1 !important; --ks: 54px; overscroll-behavior: contain; }
.phone .bd-fhead { flex-wrap: wrap; gap: 8px; position: sticky; top: calc(-1 * env(safe-area-inset-top) - 14px); z-index: 2; margin: -14px -12px 12px; padding: calc(env(safe-area-inset-top) + 14px) 12px 10px; background: #2c2f2e; box-shadow: 0 1px 0 #000, 0 6px 12px #0008; }
.phone .bd-fhead h3 { font-size: 17px; white-space: normal; } .phone .bd-fhead small { display: none; }
.phone .bd-fhead h3 { margin-right: auto; }
.phone .bd-fnav { min-width: 44px; padding: 9px 12px 11px; } .phone .bd-fx { padding: 13px 12px 12px; }
.phone .bd-fc { padding: 12px; gap: 14px; } .phone .bd-fc > .bd-k { width: 54px; }
.phone .bd-ft b { font-size: 15px; } .phone .bd-ft em { font-size: 15px; } .phone .bd-ft span { font-size: 12.5px; -webkit-line-clamp: 8; }
.phone .bd-fkeys > .bd-k { width: calc(33.3% - 6px); } .phone .bd-fkeys .bd-k label { font-size: 12px; }
.phone .bd-fkeys > .bd-style { width: 100%; padding: 11px 12px; } .phone .bd-fkeys > .bd-style label { font-size: 14px; } .phone .bd-fkeys > .bd-style small { font-size: 12px; }
.phone .bd-fkeys > .bd-div { width: calc(33.3% - 6px); height: 46px; }
.phone .bd-key { width: 56px; height: 36px; margin: 6px 0; }
.phone .bd-sw.big .bd-led { width: 28px; height: 28px; }
.phone .bd-ffader { width: 96px; } .phone .bd-ffader .bd-fader { height: 340px; width: 80px; --fh: 328px; } .phone .bd-fcap { width: 34px; height: 17px; margin-left: -17px; }
.phone .bd-hcols { grid-template-columns: 1fr; } .phone .bd-help p { font-size: 14px; }
.phone .bd-find { position: fixed; left: 8px; right: 8px; top: calc(env(safe-area-inset-top) + 8px); transform: none; } .phone .bd-find input { flex: 1; width: auto; min-width: 0; }
.phone .bd-find em { font-size: 10px; } .phone .bd-find { gap: 8px; padding: 6px 6px 6px 14px; } .phone .bd-find em:empty { display: none; }
`;

// ---- the way in ----
// The board is the view: it is up as soon as the page has loaded. With
// ?panel in the address the page is left as it was, with a BOARD button
// in its header.
const hdr = document.querySelector('header');
if (hdr) {
  const b = el('span', '', 'BOARD'); b.id = 'bdOpen'; b.onclick = () => show(true);
  const css = el('style'); css.textContent = '#bdOpen{display:inline-block;font:600 12px system-ui,sans-serif;letter-spacing:.08em;padding:3px 10px;border-radius:99px;border:1px solid var(--line);color:var(--dim);cursor:pointer}';
  document.head.appendChild(css);
  hdr.appendChild(b);
}
// The page may have built its controls before this file ran: once more.
if (builtFor) { builtFor = ''; try { build(); renderDesk(); } catch (e) {} }
if (!/[?&]panel\b/.test(location.search)) show(true);
window.spacedubBoard = show;
})();
