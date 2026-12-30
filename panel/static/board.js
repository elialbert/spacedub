// The board: the whole machine on one desktop screen, as a desk with
// knobs, faders, lamps, meters and two small screens. It covers the page
// (the same page, so the same engine), opens from the BOARD button in the
// header or at /board, and closes with Esc.
//
// One file for both pages: panel/static/index.html loads it from the
// panel, and web/build-web.sh copies it beside web/app/index.html.
//
// It shows and it plays. Every knob, fader and switch follows the engine,
// and every one answers a hand: drag a knob or a fader up and down (Shift
// for a fine hand), press a lamp, hold a throw. A hand sets the parameter
// through the page's own P(), and the big buttons press the page's own.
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
  else if (root) { try { layout(); } catch (e) { console.error('board', e); } }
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

// The page's groups, as modules. A group this list does not know goes
// into "More", so nothing the page has is left off the board.
const DIALS = [
  ['Tone', ['dTone']], ['Tempo & form', ['dForm', 'dFormSw']], ['Bass', ['dBass', 'dBassSw']], ['Bass style', []],
  ['Chords & melody', ['dChords', 'dChordsSw']], ['Drums & groove', ['dDrums']], ['The break', ['dBreak', 'dBreakSw']],
  ['Visitors', ['dVisit']], ['Space', ['dSpace', 'dSpaceSw']], ['Phaser', ['dPhase']],
  ['Conductor', ['cBias', 'dCond', 'dCondSw']], ['Builds & drops', ['dBuild']], ['Story', ['dStory']],
  ['Your voice', ['oMicSw', 'oMicCtl']], ['Headlines', ['oNewsSw', 'oNewsCtl']],
];
// Groups of the page that are left off the board: the day's lean on the
// keys (Eli, 2026-12-29: it does not need to be here).
const LEFT_OFF = ['oLeanSw'];
const RACK = [
  ['Tape echo', ['kEcho']], ['Spring', ['kSpring']], ['Chamber', ['kChamber']],
  ['Bus', ['kBus', 'dRide', 'dMix', 'dMixSw']], ['Room tone', ['kRoom']],
];
const HUES = ['#f0a63a', '#4fd1c5', '#f2674e', '#8bd450', '#5aa9f5', '#c58af9', '#f5d76e', '#ff8fb0'];
const SEND = { echo: '#f0a63a', spring: '#8bd450', chamber: '#5aa9f5' };
const SHORT = { 'echo.head2': 'Head 2 level', 'echo.head2_ratio': 'Head 2 time', 'echo.smear': 'Time smear', 'echo.run_fb': 'Runaway feedback', 'bus_sweep': 'Sweep' };
const VIS = { perc: /hand drums|\bperc\b/ };
const STRIP_KEY = /^(fader|hpf|mute|pre|send_\w+|throw_\w+)$/;

const el = (tag, cls, txt) => { const e = document.createElement(tag); if (cls) e.className = cls; if (txt !== undefined) e.textContent = txt; return e; };
const clamp = x => Math.max(0, Math.min(1, x));
const shortName = c => SHORT[c.key] || c.label.split(':')[0].replace(/\s*\(.*$/, '').trim() || c.key;

// ---- redraws ----
let root = null, open = false, quiet = false, binds = [], recent = [], batch = [], batchT = 0;
function bind(key, fn) {
  binds.push(fn);
  reg(key, () => { if (open) fn(); });
}
function touched(node, key) {
  if (quiet) return;
  node.classList.add('hot');
  clearTimeout(node._hot);
  node._hot = setTimeout(() => node.classList.remove('hot'), 900);
  batch.push(key);
  if (!batchT) batchT = setTimeout(() => {
    batchT = 0;
    const b = batch; batch = [];
    if (b.length > 8) recent.unshift({ txt: b.length + ' controls moved at once' });
    else b.forEach(k => { recent = recent.filter(r => r.key !== k); recent.unshift({ key: k }); });
    recent.length = Math.min(recent.length, 3);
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
// pointer, and of the one being held, as it moves.
let tip = null, tipAt = null, tipsOn = true;
try { tipsOn = localStorage.getItem('sd_board_tips') !== '0'; } catch (e) {}
const OUTS = [['oSpeakers', 'Speakers'], ['oPhone', 'Phone only'], ['oBoth', 'Both'], ['oKitchen', 'Kitchen only'], ['oOff', 'Silence']];
function tipShow(node, key, more, note) { tipAt = { node, key, more, note }; tipDraw(); }
function tipHide(node) { if (tipAt && (!node || tipAt.node === node) && !tipAt.stay) { tipAt = null; tipDraw(); } }
function tipDraw() {
  if (!tip) return;
  tip.classList.toggle('on', !!tipAt && open && tipsOn);
  if (!tipAt || !open || !tipsOn) return;
  const { node, key, more, note } = tipAt;
  if (!node.isConnected) { tipAt = null; tip.classList.remove('on'); return; }
  const val = note || valText(key);
  put(tip.firstChild, nameText(key).replace(/:\s*$/, '') + (val ? '   ' + val : ''));
  put(tip.lastChild, [more, mine.has(key) ? 'In your hands: the conductor leaves it alone until Give back.' : '',
    leans.has(key) && !mine.has(key) ? 'Leaning on this track (Between tracks): the preset has it elsewhere, and it goes back when the next track starts.' : ''].filter(Boolean).join(' '));
  const r = node.getBoundingClientRect(), w = tip.offsetWidth, h = tip.offsetHeight;
  tip.style.left = Math.max(4, Math.min(innerWidth - w - 4, r.left + r.width / 2 - w / 2)) + 'px';
  tip.style.top = (r.top - h - 8 < 4 ? r.bottom + 8 : r.top - h - 8) + 'px';
}
function hover(node, key, more) {
  node.addEventListener('mouseenter', () => { if (!tipAt || !tipAt.stay) tipShow(node, key, more); });
  node.addEventListener('mouseleave', () => tipHide(node));
}
// In your hands: a control the conductor was playing, taken by a hand,
// here or on the phone. The engines name them in `cond.hands`. An engine
// from before that only says how many there are, and then this is a best
// guess: when the number goes up, the controls touched last are the ones
// marked, and every mark goes when the number is back to nought.
const mine = new Set(), boxes = {};
let cands = [], ovWas = 0, handsWas = null;
function markMine() { for (const k in boxes) boxes[k].forEach(b => b.classList.toggle('mine', mine.has(k))); }
// Leaning on this track: a dial that Between tracks (`x_between`) has moved
// a little away from the preset for the riddim in play. The engines name
// them in `cond.lean`. Marked in amber where a hand's is white: it goes
// back, or leans another way, when the next track starts.
const leans = new Set();
let leanWas = '';
function markLean() { for (const k in boxes) boxes[k].forEach(b => b.classList.toggle('lean', leans.has(k) && !mine.has(k))); }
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
    tipShow(node, key, '', note); tipAt.stay = true;
    setTimeout(() => { if (n === backN && tipAt && tipAt.node === node) { tipAt = null; tipDraw(); } }, 1400);
  }
  return changes0.apply(this, arguments);
};
function reset(node, key) {
  node.addEventListener('dblclick', e => {
    e.preventDefault();
    // Two short pulls on a control are not a double click.
    if (Date.now() - movedAt < 600) return;
    back = { node, key };
    send({ cmd: 'preset_changes' });
    setTimeout(() => { if (back && back.node === node) back = null; }, 2000);
  });
}

// A hand on a control. Dragged up and down (Shift for a fine hand), it
// sets the parameter through the page's own P(), so the engine, the
// page's slider and this control all move together. While it is held the
// engine's word for it is not drawn, as with the page's sliders.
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
    tipShow(box, key); tipAt.stay = true;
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
      if (tipAt && tipAt.node === box) { tipAt.stay = false; if (!box.matches(':hover')) tipHide(box); }
      box._free = setTimeout(() => { box._held = false; redraw(); }, 400);
    };
    box.addEventListener('pointermove', move);
    ['pointerup', 'pointercancel', 'lostpointercapture'].forEach(n => box.addEventListener(n, end));
  });
}
// What kind of dial a parameter is, as the engine says: 2 moves the
// timetable (the music jumps to another riddim), 1 writes the riddim (the
// pattern changes as it plays), 0 is sound. The first two are marked.
const kindOf = key => (st.kinds || {})[key] || 0;
const KIND_TIP = ['', 'Writes the riddim: the pattern changes as it plays. ', 'Moves the timetable: the music jumps to another riddim. '];
function kindMark(box, key) {
  const k = kindOf(key);
  if (k) box.classList.add('k' + k);
  return box;
}
// A knob for one parameter: a pointer and a lit arc. A parameter that
// goes both ways from nought is lit from the middle.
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
  const toV = x => { const v = log ? lo * Math.pow(hi / lo, x) : lo + (hi - lo) * x; return c.step ? Math.round(v) : v; };
  const zero = !log && lo < 0 && hi > 0 ? toX(0) : 0;
  let last = null;
  const redraw = mine => {
    const v = dk[c.key];
    if (v === undefined || (ring._held && !mine)) return;
    const x = Math.round(toX(v) * 500) / 500;
    if (x === last) return;
    box.style.setProperty('--r', x);
    box.style.setProperty('--a', Math.min(x, zero));
    box.style.setProperty('--b', Math.max(x, zero));
    if (last !== null) touched(box, c.key);
    last = x;
  };
  bind(c.key, redraw);
  grab(ring, c.key, toX, toV, redraw);
  reset(ring, c.key);
  hover(ring, c.key, KIND_TIP[kindOf(c.key)] + (c.label && c.label.includes(': ') ? c.label.slice(c.label.indexOf(': ') + 2) + '. ' : '') + 'Drag up or down, Shift for a fine hand. Double click: back to the preset.');
  (boxes[c.key] = boxes[c.key] || []).push(box);
  return box;
}
// A lamp for a switch: a press turns it over. A held one (a throw, the
// runaway) is on for as long as it is held.
function lamp(key, label, cls, colour, held) {
  const box = el('div', 'bd-k bd-sw bd-live ' + (cls || ''));
  const l = el('div', 'bd-led');
  if (colour) l.style.setProperty('--c', colour);
  box.appendChild(l);
  if (label) box.appendChild(el('label', '', label));
  let last = null;
  bind(key, () => {
    const on = dk[key] > 0.5;
    if (on === last) return;
    l.classList.toggle('on', on);
    if (last !== null) touched(box, key);
    last = on;
  });
  if (held) hold(box, () => { P(key, 1); draw(key); }, () => { P(key, 0); draw(key); });
  else box.onclick = () => { P(key, dk[key] > 0.5 ? 0 : 1); draw(key); took(key); tick(); };
  hover(box, key, KIND_TIP[kindOf(key)] + (held ? 'Hold it down.' : 'Press to turn it over.'));
  (boxes[key] = boxes[key] || []).push(box);
  return box;
}
// A button that does one thing when it is pressed.
function push(label, fn) {
  const box = el('div', 'bd-k bd-push bd-live');
  box.appendChild(el('div', 'bd-key'));
  box.appendChild(el('label', '', label));
  box.addEventListener('pointerdown', e => { if (e.button) return; e.preventDefault(); fn(); box.classList.add('hot'); setTimeout(() => box.classList.remove('hot'), 300); });
  return box;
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
  hover(box, key, 'Drag up or down, Shift for a fine hand. Double click: back to the preset.');
  (boxes[key] = boxes[key] || []).push(box);
  return box;
}

// ---- the frame: built once ----
const S = {};   // the parts that are redrawn
function vu(name) {
  // -40 to +3 dB across 100 degrees.
  const ang = d => -50 + (Math.max(-40, Math.min(3, d)) + 40) / 43 * 100;
  const pt = (d, r) => { const a = ang(d) * Math.PI / 180; return [(60 + r * Math.sin(a)).toFixed(1), (80 - r * Math.cos(a)).toFixed(1)]; };
  let s = '<svg viewBox="0 0 120 66"><rect width="120" height="66" rx="3" class="bd-vuface"/>';
  const [ax, ay] = pt(-40, 60), [bx, by] = pt(0, 60), [cx, cy] = pt(3, 60);
  s += `<path d="M${ax} ${ay} A60 60 0 0 1 ${bx} ${by}" class="bd-vuarc"/><path d="M${bx} ${by} A60 60 0 0 1 ${cx} ${cy}" class="bd-vuarc red"/>`;
  for (const d of [-40, -30, -20, -10, -6, -3, 0, 3]) {
    const [x1, y1] = pt(d, 56), [x2, y2] = pt(d, 64), [tx, ty] = pt(d, 49);
    s += `<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" class="bd-vutick${d >= 0 ? ' red' : ''}"/><text x="${tx}" y="${ty}" class="bd-vunum${d >= 0 ? ' red' : ''}">${d > 0 ? '+' + d : Math.abs(d)}</text>`;
  }
  s += `<text x="60" y="58" class="bd-vuname">${name}</text><line x1="60" y1="80" x2="60" y2="18" class="bd-needle"/><rect y="62" width="120" height="4" class="bd-vulip"/></svg>`;
  const box = el('div', 'bd-vu'); box.innerHTML = s;
  const n = box.querySelector('.bd-needle');
  return { box, set: d => { n.style.transform = 'rotate(' + ang(d).toFixed(1) + 'deg)'; } };
}
function ladder(n, cls) {
  const box = el('div', 'bd-ladder ' + (cls || '')), leds = [];
  for (let i = 0; i < n; i++) { const l = el('i'); leds.push(l); box.appendChild(l); }
  return { box, set: k => leds.forEach((l, i) => l.classList.toggle('on', i < k)), one: k => leds.forEach((l, i) => l.classList.toggle('on', i === k)) };
}
function button(label, cls, press) {
  const b = el('div', 'bd-btn ' + (cls || ''));
  b.appendChild(el('i')); b.appendChild(el('span', '', label));
  b.onclick = () => { if (!b.classList.contains('off')) press(); };
  return b;
}
const press = id => () => { const b = $(id); if (b && !b.disabled) b.click(); };

function frame() {
  const css = el('style'); css.textContent = CSS; document.head.appendChild(css);
  root = el('div'); root.id = 'board';
  const stage = S.stage = el('div', 'bd-stage');
  root.appendChild(stage);

  // The top: name, buttons, two screens, meters.
  const top = el('div', 'bd-top');
  const brand = el('div', 'bd-plate bd-brand');
  brand.innerHTML = '<div class="bd-logo">SPACEDUB</div><div class="bd-sub">DUB MACHINE &middot; MODEL 1</div>';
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
  // What the two colours on the dials' names mean.
  const legend = el('div', 'bd-legend');
  [['k2', 'TIMETABLE', 'Moves the timetable: the music jumps to another riddim.'], ['k1', 'RIDDIM', 'Writes the riddim: the pattern changes as it plays.']].forEach(([c, t, more]) => {
    const e = el('span', c, t); e.title = more + ' Every other dial is sound, and the conductor may play it.'; legend.appendChild(e);
  });
  brand.appendChild(legend);
  const foot = el('div', 'bd-foot');
  S.tips = el('div', 'bd-back bd-tips'); S.tips.appendChild(el('i', 'bd-led')); S.tips.appendChild(el('span', '', 'TIPS'));
  S.tips.onclick = () => { tipsOn = !tipsOn; try { localStorage.setItem('sd_board_tips', tipsOn ? '1' : '0'); } catch (e) {} tipDraw(); };
  foot.appendChild(S.tips);
  const back = el('div', 'bd-back', '\u2190 ESC'); back.title = 'Back to the panel'; back.onclick = () => show(false);
  foot.appendChild(back);
  brand.appendChild(foot);
  top.appendChild(brand);

  const tr = el('div', 'bd-plate bd-transport');
  S.start = button('START', 'big go', press('show'));
  S.hold = button('HOLD', 'amber', press('bHold'));
  S.skip = button('SKIP', '', press('bSkip'));
  S.cond = button('CONDUCTOR', 'amber', press('cAuto'));
  S.mark = button('MARK', 'red', () => { press('mMark')(); S.mark.classList.add('on'); setTimeout(() => S.mark.classList.remove('on'), 500); });
  S.give = button('GIVE BACK', '', press('cGive'));
  S.drop = button('BUILD & DROP', 'red', () => { send({ cmd: 'p', k: 'build_now', v: 1 }); S.drop._pressed = true; S.drop.classList.add('on'); setTimeout(() => { S.drop._pressed = false; }, 500); });
  [S.start, S.hold, S.skip, S.mark, S.cond, S.give, S.drop].forEach(b => tr.appendChild(b));
  top.appendChild(tr);

  const a = el('div', 'bd-lcd bd-main');
  a.innerHTML = '<div class="bd-lcdhead"><b></b><span></span></div><div class="bd-lcdline"></div><pre></pre><div class="bd-prog"><i></i></div>';
  S.title = a.querySelector('b'); S.sub = a.querySelector('span'); S.line = a.querySelector('.bd-lcdline'); S.more = a.querySelector('pre'); S.prog = a.querySelector('.bd-prog i');
  top.appendChild(a);
  const b = el('div', 'bd-lcd bd-side');
  b.innerHTML = '<div class="bd-lcdcap">PRESET</div><div class="bd-lcdline"></div><div class="bd-lcdcap">HANDS ON THE DESK</div><pre></pre><div class="bd-lcdcap bd-piccap"></div><canvas></canvas>';
  S.preset = b.querySelector('.bd-lcdline'); S.hands = b.querySelector('pre'); S.pic = b.querySelector('canvas'); S.picCap = b.querySelector('.bd-piccap');
  top.appendChild(b);

  const m = el('div', 'bd-plate bd-meters');
  S.vu = [vu('OUT'), vu('AFTER LIMITER'), vu('SUB')];
  const vus = el('div', 'bd-vus'); S.vu.forEach(v => vus.appendChild(v.box)); m.appendChild(vus);
  const side = el('div', 'bd-mside');
  S.gr = ladder(8, 'gr'); S.gate = el('i', 'bd-led');
  const grBox = el('div', 'bd-mcol'); grBox.appendChild(S.gr.box); grBox.appendChild(el('label', '', 'GR')); side.appendChild(grBox);
  const cBox = el('div', 'bd-cond');
  S.c = {};
  ['density', 'wetness', 'tension'].forEach(k => { S.c[k] = ladder(12); const r = el('div', 'bd-crow'); r.appendChild(el('label', '', k.toUpperCase())); r.appendChild(S.c[k].box); cBox.appendChild(r); });
  S.bar = ladder(8, 'bar'); S.ver = ladder(3, 'ver');
  const r2 = el('div', 'bd-crow'); r2.appendChild(el('label', '', 'BAR')); r2.appendChild(S.bar.box); cBox.appendChild(r2);
  S.step = ladder(16, 'step');
  const r4 = el('div', 'bd-crow'); r4.appendChild(el('label', '', 'STEP')); r4.appendChild(S.step.box); cBox.appendChild(r4);
  const r3 = el('div', 'bd-crow'); r3.appendChild(el('label', '', 'VERSION')); r3.appendChild(S.ver.box);
  const g = el('span', 'bd-gate'); g.appendChild(el('label', '', 'GATE')); g.appendChild(S.gate); r3.appendChild(g); cBox.appendChild(r3);
  side.appendChild(cBox); m.appendChild(side);
  top.appendChild(m);
  stage.appendChild(top);

  S.dials = el('div', 'bd-flow bd-dials'); stage.appendChild(S.dials);
  const low = S.low = el('div', 'bd-low');
  S.strips = el('div', 'bd-plate bd-strips'); S.rack = el('div', 'bd-flow bd-rack'); S.presets = el('div', 'bd-plate bd-presets');
  low.appendChild(S.strips); low.appendChild(S.rack); low.appendChild(S.presets);
  stage.appendChild(low);
  tip = el('div', 'bd-tip'); tip.appendChild(el('b')); tip.appendChild(el('span')); root.appendChild(tip);
  document.body.appendChild(root);
}

// ---- the controls: built again whenever the page builds its own ----
function module(title, hue) {
  const m = el('div', 'bd-plate bd-mod');
  m.style.setProperty('--c', hue);
  m.appendChild(el('h4', '', title));
  const g = el('div', 'bd-grid'); m.appendChild(g);
  return { m, g };
}
function layout() {
  binds = []; tipAt = null; tipDraw();
  for (const k in boxes) delete boxes[k];
  const strips = st.strips || [], spec = st.spec || {};
  [S.dials, S.rack, S.strips].forEach(e => e.textContent = '');
  S.reels = null; presetSig = ''; S.lv = []; S.lvHold = []; S.vis = {}; S.say = null; S.rec = null; S.bpm = null; S.pin = null; S.sname = {};
  S.kindN = Object.keys(st.kinds || {}).length;
  if (!strips.length) { S.dials.appendChild(el('div', 'bd-wait', (st.power || {}).off ? 'THE ENGINE IS OFF' : 'WAITING FOR THE ENGINE')); return; }

  // Each parameter once: the desk's own units first, then the music dials.
  const seen = new Set(), where = {};
  [...RACK, ...DIALS].forEach(([, ids]) => ids.forEach(id => where[id] = true));
  const take = ids => cat.filter(c => {
    const i = c.key.indexOf('.');
    if (i > 0 && strips.includes(c.key.slice(0, i)) && STRIP_KEY.test(c.key.slice(i + 1))) return false;  // on a strip
    if (!ids.includes(c.parent) || seen.has(c.key)) return false;
    seen.add(c.key); return true;
  });
  const fill = (into, list, hue0) => list.forEach(([title, ids, extra], n) => {
    const items = take(ids);
    if (!items.length && !extra) return;
    const { m, g } = module(title, HUES[(n + hue0) % HUES.length]);
    if (extra) extra(g);
    // The timetable's dials first, then the riddim's, then sound (`kinds`).
    const byKind = l => l.map((c, i) => [c, i]).sort((a, b) => (kindOf(b[0].key) - kindOf(a[0].key)) || (a[1] - b[1])).map(x => x[0]);
    byKind(items.filter(c => !c.sw)).forEach(c => g.appendChild(kindMark(knob(c), c.key)));
    byKind(items.filter(c => c.sw)).forEach(c => g.appendChild(kindMark(lamp(c.key, shortName(c)), c.key)));
    if (g.children.length) into.appendChild(m);
  });
  const rack = RACK.map(r => r.slice());
  rack[0][2] = g => {   // the tape that the echo is: it turns at the echo's time
    const r = el('div', 'bd-k bd-reels');
    r.innerHTML = '<div class="bd-reelbox"><svg viewBox="0 0 40 40"><circle cx="20" cy="20" r="18"/><path d="M20 4v10M20 26v10M6.1 12l8.7 5M25.2 23l8.7 5M6.1 28l8.7-5M25.2 17l8.7-5"/><circle cx="20" cy="20" r="5"/></svg><svg viewBox="0 0 40 40"><circle cx="20" cy="20" r="18"/><path d="M20 4v10M20 26v10M6.1 12l8.7 5M25.2 23l8.7 5M6.1 28l8.7-5M25.2 17l8.7-5"/><circle cx="20" cy="20" r="5"/></svg></div><label>Tape loop</label>';
    S.reels = r; g.appendChild(r);
    if (dk['echo.runaway'] !== undefined || spec['echo.runaway']) g.appendChild(lamp('echo.runaway', 'Runaway', '', '#ff5a4a', true));
  };
  rack[1][2] = g => g.appendChild(push('Strike the spring', () => send({ cmd: 'strike' })));
  rack[4][2] = g => { if (dk.room_on !== undefined || spec.room_on) g.appendChild(lamp('room_on', 'Room tone')); };
  fill(S.rack, rack, 0);
  const dials = DIALS.map(r => r.slice()), mod = title => dials.find(r => r[0] === title);
  // The bass's style, a module of its own beside the bass's dials: a key
  // for each style, as the page's Bass buttons are, and the one that is
  // playing lit. The names and what each one is are the page's own
  // (`BASS_STYLES`), so a style added there turns up here.
  mod('Bass style')[2] = g => {
    const list = window.BASS_STYLES || [];
    if (!spec.feel_bass || !list.length) return;
    g.classList.add('bd-styles');
    const keys = list.map(([name, what], i) => {
      const b = kindMark(el('div', 'bd-k bd-style bd-live'), 'feel_bass');
      b.appendChild(el('label', '', name));
      b.onclick = () => { P('feel_bass', i); draw('feel_bass'); took('feel_bass'); tick(); };
      b.addEventListener('mouseenter', () => { if (!tipAt || !tipAt.stay) tipShow(b, 'feel_bass', what, name); });
      b.addEventListener('mouseleave', () => tipHide(b));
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
  };
  // The tempo as heard, and the Tempo pin by steps of one BPM: the page's
  // own row (Tempo & form). The pin's key is lit while it is on.
  mod('Tempo & form')[2] = g => {
    if (!spec.x_tempo_pin || typeof bpmStep !== 'function') return;
    const d = el('div', 'bd-k bd-bpm k2');
    d.appendChild(S.bpm = el('div', 'bd-bpmnum', '')); d.appendChild(el('label', '', 'BPM'));
    g.appendChild(d);
    const more = 'Deals the day again at that tempo: the music jumps to another riddim.';
    [['BPM \u2212', -1], ['BPM +', 1], ['Pin tempo', 0]].forEach(([name, step]) => {
      const b = push(name, () => { bpmStep(step); took('x_tempo_pin'); tick(); });
      b.classList.add('k2');
      b.addEventListener('mouseenter', () => { if (!tipAt || !tipAt.stay) tipShow(b, 'x_tempo_pin', more); });
      b.addEventListener('mouseleave', () => tipHide(b));
      g.appendChild(b);
      if (!step) S.pin = b;
    });
  };
  mod('Visitors')[2] = g => [['melodica', 'Melodica'], ['horn', 'Hook & answer'], ['perc', 'Hand drums'], ['sigh', 'Sigh'], ['siren', 'Siren'], ['drone', 'Drone']].forEach(([v, name]) => {
    if (spec['x_' + v]) g.appendChild(S.vis[v] = push(name + ' now', () => send({ cmd: 'p', k: 'visit_' + v, v: 1 })));
  });
  mod('Conductor')[2] = g => { if (dk.cond_auto !== undefined || spec.cond_auto) g.appendChild(lamp('cond_auto', 'Conductor on')); };
  // The page's own "Say one now" (From outside): a headline through the vocoder at once.
  // And its "Play one now" (Your voice): one of the recordings into the echo at once.
  mod('Your voice')[2] = g => { if ($('recPlay')) g.appendChild(S.rec = push('Say one now', press('recPlay'))); };
  mod('Headlines')[2] = g => { if ($('newsPlay')) g.appendChild(S.say = push('Say one now', press('newsPlay'))); };
  const rest = [...new Set(cat.map(c => c.parent).filter(p => !where[p] && !LEFT_OFF.includes(p) && !/^ks[rb]_|^dMutes$|^dVisitLv$/.test(p)))];
  if (rest.length) dials.push(['More', rest]);
  fill(S.dials, dials, 2);

  // The strips.
  const gut = el('div', 'bd-gutter');
  ['', 'ECHO', 'SPRING', 'CHAMBER', 'HIGH-PASS', 'THROWN', 'PRE-FADER', 'CUT'].forEach(t => gut.appendChild(el('span', '', t)));
  const sc = el('div', 'bd-scale'); ['+', '0', '', '', '\u2212\u221e'].forEach(t => sc.appendChild(el('span', '', t))); gut.appendChild(sc);
  S.strips.appendChild(gut);
  const kind = n => FX.includes(n) ? 'fx' : n === 'room' ? 'room' : TAPE.includes(n) ? 'tape' : OUTSIDE[n] ? 'out' : 'band';
  strips.forEach((n, i) => {
    const s = el('div', 'bd-strip ' + kind(n) + (i && kind(strips[i - 1]) !== kind(n) ? ' gap' : ''));
    s.appendChild(S.sname[n] = el('div', 'bd-sname', stripName(n).replace(' return', ' rtn').replace('Room tone', 'Room').replace('Your voice', 'Voice').replace('Headlines', 'News')));
    FX.forEach(f => { const k = knob({ key: n + '.send_' + f }, 'mini'); k.style.setProperty('--c', SEND[f]); s.appendChild(k); });
    const h = knob({ key: n + '.hpf', log: true }, 'mini'); h.style.setProperty('--c', '#d8d2c0'); s.appendChild(h);
    const th = el('div', 'bd-throws');
    FX.forEach(f => { if (dk[n + '.throw_' + f] !== undefined || spec[n + '.send_' + f]) th.appendChild(lamp(n + '.throw_' + f, '', 'tiny', SEND[f], true)); });
    s.appendChild(th);
    const pre = el('div', 'bd-throws'); if (dk[n + '.pre'] !== undefined || spec[n + '.pre']) pre.appendChild(lamp(n + '.pre', '', 'tiny', '#f0a63a')); s.appendChild(pre);
    const cut = el('div', 'bd-cut'); if (dk[n + '.mute'] !== undefined || spec[n + '.mute']) cut.appendChild(lamp(n + '.mute', '', 'cut', '#ff4a3a')); s.appendChild(cut);
    const fd = fader(n + '.fader'); S.lv[i] = fd._lv; S.lvHold[i] = 0;
    s.appendChild(fd);
    S.strips.appendChild(s);
  });
  S.low.style.gridTemplateColumns = Math.min(strips.length * 46 + 78, Math.round(S.W * 0.55)) + 'px 1fr ' + Math.round(S.W * 0.17) + 'px';
  markMine();
  if (open) { drawAll(); fitAll(); }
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
function fitAll() { fit(S.dials); fit(S.rack); fitPresets(); }
function fitPresets() {
  const p = S.presets;
  for (let f = 12; f >= 6; f -= 0.5) { p.style.setProperty('--pf', f + 'px'); if (p.scrollHeight <= p.clientHeight + 1 && p.scrollWidth <= p.clientWidth + 1) break; }
}
function drawAll() { quiet = true; binds.forEach(f => { try { f(); } catch (e) {} }); quiet = false; drawMeters(); tick(); }

// ---- what moves by itself: the meters, the screens, the lamps ----
function drawMeters() {
  if (!meterV) return;
  const [spk, ph, sub, gain, gate] = meterV;
  S.vu[0].set(db(spk)); S.vu[1].set(db(ph)); S.vu[2].set(db(sub));
  S.gr.set(Math.round(Math.min(8, -db(gain) / 1.5)));
  S.gate.className = 'bd-led ' + (gate > 0.99 ? 'on go' : gate < 0.01 ? 'on red' : 'on');
  // After the six, a peak for each strip: up at once, down slowly.
  for (let i = 0; i < S.lv.length && 6 + i < meterV.length; i++) {
    const x = Math.max(clamp((db(meterV[6 + i]) + 54) / 54), S.lvHold[i] - 0.07);
    if (Math.abs(x - S.lvHold[i]) > 0.004) S.lv[i].style.height = (x * 100).toFixed(1) + '%';
    S.lvHold[i] = x;
  }
}
let presetSig = '';
function drawPresets() {
  const pr = st.preset || {}, list = presetList(), stn = st.station || {};
  const sig = JSON.stringify([pr.name, pr.dirty, list, stn.on]);
  if (sig === presetSig) return;
  presetSig = sig;
  const p = S.presets; p.textContent = '';
  p.appendChild(el('h4', '', 'PRESETS'));
  const cols = el('div', 'bd-pcols');
  presetGroups(list).forEach(([title, names]) => {
    const grp = el('div', 'bd-pgrp');
    grp.appendChild(el('h5', '', title));
    names.forEach(name => {
      const b = el('div', 'bd-pre' + (name === pr.name && !stn.on ? ' on' : ''));
      b.appendChild(el('i')); b.appendChild(el('span', '', name + (name === pr.name && pr.dirty ? ' *' : '')));
      b.onclick = () => loadPreset(name);
      grp.appendChild(b);
    });
    cols.appendChild(grp);
  });
  p.appendChild(cols);
  fitPresets();
}
// The largest type, from 11.5px down, at which all of a screen's text is inside it. Done again only when the text or the box changes.
function fitLcd(n) {
  const key = n.textContent + '|' + n.clientWidth + 'x' + n.clientHeight;
  if (n._fit === key) return;
  n._fit = key;
  let f = 11.5;
  n.style.fontSize = f + 'px';
  // Measured by where the last line ends: scrollHeight does not count the padding under it.
  const over = () => {
    const r = n.getBoundingClientRect(), k = r.height / (n.offsetHeight || 1);
    const floor = r.bottom - parseFloat(getComputedStyle(n).paddingBottom) * k;
    return [...n.children].some(c => !c.classList.contains('bd-prog') && c.getBoundingClientRect().bottom > floor + 0.5);
  };
  while (f > 6 && over()) { f -= 0.5; n.style.fontSize = f + 'px'; }
}
const txt = id => { const e = $(id); return e ? e.textContent : ''; };
const put = (node, t) => { if (node.textContent !== t) node.textContent = t; };
function tick() {
  if (!open) return;
  const b = st.band || {}, c = st.cond || {}, alive = !!st.engine_alive, playing = !!b.playing;
  // The kinds of the dials can arrive after the dials: laid out again then.
  if (root && S.kindN !== undefined && S.kindN !== Object.keys(st.kinds || {}).length) { try { layout(); } catch (e) { console.error('board', e); } }
  put(S.title, txt('nowShort')); put(S.sub, txt('nowSub'));
  S.title.classList.toggle('live', playing);
  put(S.line, txt('nowTxt'));
  put(S.more, txt('nowMore') || (alive ? txt('showTxt') : txt('dubOut') || txt('audioTxt')));
  S.prog.style.width = playing && b.bars ? clamp((b.bar + 1) / b.bars) * 100 + '%' : '0';
  put(S.preset, txt('pNow'));
  const t = st.tape || {};
  put(S.hands, (recent.length ? recent.map(r => r.txt || (nameText(r.key) + '  \u2192  ' + valText(r.key))).join('\n') : 'Nothing has moved yet.')
    + (t.files > 0 ? '\n' + txt('tapeTxt') : ''));
  fitLcd(S.title.closest('.bd-lcd')); fitLcd(S.preset.closest('.bd-lcd'));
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
  S.tips.firstChild.className = 'bd-led' + (tipsOn ? ' on go' : '');
  // The buttons say what the page's own say.
  const sh = $('show'), on = typeof showOn === 'function' && showOn();
  put(S.start.querySelector('span'), sh ? sh.textContent : 'START');
  S.start.classList.toggle('on', !!on); S.start.classList.toggle('off', !sh || sh.disabled);
  S.hold.classList.toggle('on', !!b.held); S.hold.classList.toggle('off', !$('bHold') || $('bHold').disabled);
  S.skip.classList.toggle('off', !$('bSkip') || $('bSkip').disabled);
  S.cond.classList.toggle('on', !!dk.cond_auto);
  S.give.classList.toggle('on', !!c.overrides); S.give.classList.toggle('off', !$('cGive') || $('cGive').disabled);
  S.drop.classList.toggle('off', !(st.spec || {}).build_now || !playing);
  ['density', 'wetness', 'tension'].forEach(k => S.c[k].set(playing ? Math.round((c[k] || 0) * 12) : 0));
  S.bar.one(playing ? ((b.bar % 8) + 8) % 8 : -1);
  S.ver.one(playing && dk.cond_auto ? (c.version || 0) : -1);
  // A visitor's button is lit while the conductor says it is playing.
  const doing = playing ? String(c.gestures || '') : '';
  for (const v in S.vis) S.vis[v].classList.toggle('lit', (VIS[v] || new RegExp('\\b' + v + '\\b')).test(doing));
  if (S.say) S.say.classList.toggle('off', $('newsPlay').disabled);
  if (S.rec) S.rec.classList.toggle('off', $('recPlay').disabled);
  // A headline or a recording that is sounding: its key and its strip's
  // name are lit while the conductor names one or its strip's meter moves
  // (over -70 dB: the recordings sit low, most of them in their sends), which is how one asked for by hand is seen too.
  const strips = st.strips || [];
  [['news', S.say, /\b(headline|mc)\b/], ['mic', S.rec, /\brecording\b|\bmic to\b/]].forEach(([n, key, re]) => {
    const i = strips.indexOf(n), lv = meterV && i >= 0 ? meterV[6 + i] || 0 : 0;
    const on = alive && (lv > 0.0003 || re.test(doing));
    if (key) key.classList.toggle('lit', on);
    if (S.sname[n]) S.sname[n].classList.toggle('on', on);
  });
  if (S.bpm) put(S.bpm, playing && b.bpm && typeof heardBpm === 'function' ? String(heardBpm(b)) : dk.x_tempo_pin >= 60 ? String(Math.round(dk.x_tempo_pin)) : '\u2014');
  if (S.pin) S.pin.classList.toggle('lit', dk.x_tempo_pin >= 60);
  if (/\bbuild/.test(doing)) S.drop.classList.add('on'); else if (!S.drop._pressed) S.drop.classList.remove('on');
  if (S.reels) {
    S.reels.classList.toggle('run', !!on);
    S.reels.style.setProperty('--spin', Math.max(0.4, (dk['echo.time'] || 0.4) * 6).toFixed(2) + 's');
  }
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
  const W = Math.max(1500, Math.min(2900, Math.round(1080 * w / h)));
  const k = Math.min(w / W, h / 1080);
  S.stage.style.width = W + 'px';
  S.stage.style.transform = 'translate(' + ((w - W * k) / 2).toFixed(1) + 'px,' + ((h - 1080 * k) / 2).toFixed(1) + 'px) scale(' + k.toFixed(4) + ')';
  if (W !== S.W) { S.W = W; if (open) { if (st.strips && st.strips.length) S.low.style.gridTemplateColumns = Math.min(st.strips.length * 46 + 78, Math.round(W * 0.55)) + 'px 1fr ' + Math.round(W * 0.17) + 'px'; fitAll(); } }
}
const AT = /board(\.html)?\/?$/;
function show(on) {
  if (on && !root) { frame(); S.W = 0; open = true; root.classList.add('open'); size(); layout(); }
  if (!root) return;
  open = on;
  if (on) { barWas = null; barSeen = false; if (!framing) { framing = true; requestAnimationFrame(frameTick); } }
  root.classList.toggle('open', on);
  document.documentElement.classList.toggle('bd-open', on);
  if (on) { size(); drawAll(); fitAll(); }
  // Shut at /board, the address goes back to the page's own.
  else if (AT.test(location.pathname)) { try { history.replaceState(null, '', location.pathname.replace(AT, '') + location.hash); } catch (e) {} }
}
addEventListener('resize', size);
addEventListener('keydown', e => { if (e.key === 'Escape' && open && !$('askBox')) show(false); });

const CSS = `
html.bd-open { overflow: hidden; }
#board { display: none; position: fixed; inset: 0; z-index: 40; background: #070808; overflow: hidden; user-select: none; -webkit-user-select: none;
  font: 10px/1.15 "Helvetica Neue", Arial, sans-serif; color: #d9d3c1; }
#board.open { display: block; }
#board * { box-sizing: border-box; }
.bd-stage { position: absolute; left: 0; top: 0; height: 1080px; transform-origin: 0 0; padding: 10px; display: grid; grid-template-rows: 172px minmax(0, 1fr) 388px; gap: 8px;
  background: repeating-linear-gradient(90deg, #0000 0 2px, #ffffff05 2px 3px), linear-gradient(#2b2d2c, #1c1e1d 40%, #161817);
  border-radius: 6px; box-shadow: inset 0 0 0 2px #050505, inset 0 2px 0 3px #ffffff12; }
.bd-plate { position: relative; border-radius: 4px; background: linear-gradient(#262928, #1d201f); box-shadow: inset 0 1px 0 #ffffff17, inset 0 -1px 0 #000a, 0 0 0 1px #0b0c0c; }
/* a screw in each corner of a plate */
.bd-plate::before, .bd-plate::after { content: ""; position: absolute; top: 3px; width: 5px; height: 5px; border-radius: 50%; background: radial-gradient(circle at 35% 35%, #8a8a84, #2b2b29 70%); box-shadow: 0 0 0 .5px #000; }
.bd-plate::before { left: 3px; } .bd-plate::after { right: 3px; }

.bd-top { display: grid; grid-template-columns: 172px 316px minmax(0, 1.4fr) minmax(0, 1fr) 610px; gap: 8px; min-height: 0; }
.bd-brand { padding: 20px 13px 10px; display: flex; flex-direction: column; gap: 6px; }
.bd-logo { font: 800 22px/1 "Helvetica Neue", Arial, sans-serif; letter-spacing: .14em; color: #e9e2cd; text-shadow: 0 -1px 0 #000, 0 1px 0 #ffffff22; }
.bd-sub { font-size: 8.5px; letter-spacing: .22em; color: #f0a63a; }
.bd-eng { display: flex; align-items: center; gap: 7px; margin-top: auto; font-size: 9.5px; letter-spacing: .14em; color: #a9a392; }
.bd-back { font-size: 9.5px; letter-spacing: .12em; color: #a9a392; cursor: pointer; padding: 6px 8px; border-radius: 3px; background: #131514; box-shadow: inset 0 0 0 1px #000, 0 1px 0 #ffffff14; text-align: center; }
.bd-back:hover { color: #fff; }
.bd-eng.can { cursor: pointer; padding: 5px 8px; margin-left: -8px; margin-right: -8px; border-radius: 3px; background: #131514; box-shadow: inset 0 0 0 1px #000, 0 1px 0 #ffffff14; }
.bd-eng.can:hover { color: #fff; }
.bd-out { display: flex; align-items: center; gap: 6px; font-size: 8.5px; letter-spacing: .16em; color: #a9a392; margin: 0 -8px; }
.bd-out select { flex: 1; min-width: 0; width: auto; height: 22px; min-height: 0; margin: 0; font: 600 10px "Helvetica Neue", Arial, sans-serif; color: #e9e2cd; background: #131514; border: 0; border-radius: 3px; padding: 4px 3px; box-shadow: inset 0 0 0 1px #000, 0 1px 0 #ffffff14; cursor: pointer; }
.bd-foot { display: flex; gap: 5px; margin: 0 -8px; }
.bd-foot .bd-back { flex: 1; padding: 5px 4px; white-space: nowrap; }
.bd-tips { display: flex; align-items: center; justify-content: center; gap: 6px; }

.bd-transport { padding: 16px 12px 12px; display: grid; grid-template-columns: 1.2fr 1fr 1fr 1fr; grid-template-rows: 1fr 1fr; gap: 8px; }
.bd-btn { position: relative; cursor: pointer; border-radius: 5px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 7px;
  background: linear-gradient(#3d403e, #262827); box-shadow: 0 3px 0 #0c0d0c, 0 4px 5px #000a, inset 0 1px 0 #ffffff26; --c: #e9e2cd; }
.bd-btn:active { transform: translateY(2px); box-shadow: 0 1px 0 #0c0d0c, inset 0 1px 0 #ffffff26; }
.bd-btn span { font-weight: 700; font-size: 9.5px; letter-spacing: .1em; color: #d9d3c1; text-align: center; }
.bd-btn i { width: 22px; height: 6px; border-radius: 2px; background: #151615; box-shadow: inset 0 1px 1px #000; }
.bd-btn.on i { background: var(--c); box-shadow: 0 0 8px var(--c), 0 0 2px #fff; }
.bd-btn.go { --c: #5dfc9a; } .bd-btn.amber { --c: #ffb640; } .bd-btn.red { --c: #ff5a4a; }
.bd-btn.big { grid-row: span 2; } .bd-btn.big span { font-size: 15px; } .bd-btn.big i { width: 44px; height: 9px; }
.bd-btn.off { opacity: .45; cursor: default; }

.bd-lcd { position: relative; border-radius: 5px; padding: 12px 16px; overflow: hidden; min-width: 0;
  font: 12.5px/1.42 ui-monospace, "SF Mono", Menlo, Consolas, monospace; color: #86f7b0; text-shadow: 0 0 6px #3cff8a66;
  background: radial-gradient(ellipse at 50% 0, #123322, #07160e 75%); box-shadow: inset 0 0 0 3px #0a0b0a, inset 0 0 0 4px #3a3d3b, inset 0 6px 22px #000; }
.bd-lcd::after { content: ""; position: absolute; inset: 0; pointer-events: none; background: repeating-linear-gradient(#0000 0 2px, #0000002e 2px 3px), linear-gradient(115deg, #ffffff0d, #0000 35%); }
.bd-lcdhead { display: flex; align-items: baseline; gap: 14px; white-space: nowrap; }
.bd-lcdhead b { font-size: 20px; letter-spacing: .04em; color: #5fae7e; overflow: hidden; text-overflow: ellipsis; }
.bd-lcdhead b.live { color: #b6ffd2; }
.bd-lcdhead b { flex: 0 1 auto; max-width: 62%; }
.bd-lcdhead span { margin-left: auto; color: #5fae7e; flex: 1 1 0; min-width: 0; text-align: right; overflow: hidden; text-overflow: ellipsis; }
.bd-lcdline { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.bd-lcdcap { font-size: 8.5px; letter-spacing: .2em; color: #3f8a5e; margin-top: 2px; }
.bd-lcd pre { margin: 3px 0 0; font: inherit; white-space: pre-wrap; color: #6fd596; overflow: hidden; }
/* Nothing on a screen is cut: every line wraps, and fitLcd() shrinks the type until the whole text is in the glass. */
.bd-main, .bd-side { font-size: 11.5px; line-height: 1.25; padding-top: 9px; }
.bd-main { padding-bottom: 17px; }
.bd-lcd .bd-lcdhead { white-space: normal; flex-wrap: wrap; gap: 0 14px; }
.bd-lcd .bd-lcdhead b { font-size: 1.45em; line-height: 1.2; max-width: 100%; }
.bd-lcd .bd-lcdhead b, .bd-lcd .bd-lcdhead span, .bd-lcd .bd-lcdline, .bd-lcd pre { white-space: pre-wrap; overflow: visible; text-overflow: clip; overflow-wrap: anywhere; }
.bd-lcd .bd-lcdhead span { flex: 1 1 auto; }
.bd-side .bd-lcdline { font-size: 1.15em; color: #b6ffd2; margin-bottom: 2px; }
.bd-side pre { margin-top: 1px; }
.bd-side canvas { display: block; width: 100%; height: 40px; margin-top: 2px; }
.bd-prog { position: absolute; left: 16px; right: 16px; bottom: 9px; height: 3px; background: #0f2a1b; }
.bd-prog i { display: block; height: 100%; width: 0; background: #86f7b0; box-shadow: 0 0 6px #3cff8a; transition: width .4s linear; }

.bd-meters { padding: 14px 12px 8px; display: grid; grid-template-columns: 1fr 168px; gap: 10px; }
.bd-vus { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; align-items: center; }
.bd-vu { border-radius: 4px; padding: 3px; background: #0b0c0b; box-shadow: inset 0 1px 2px #000, 0 1px 0 #ffffff1c; }
.bd-vu svg { display: block; width: 100%; border-radius: 2px; }
.bd-vuface { fill: #efe3bd; } .bd-vulip { fill: #17130c; }
.bd-vuarc { fill: none; stroke: #2a2416; stroke-width: 1.2; } .bd-vuarc.red { stroke: #c23a26; stroke-width: 3; }
.bd-vutick { stroke: #2a2416; stroke-width: 1; } .bd-vutick.red { stroke: #c23a26; }
.bd-vunum { font: 6px Arial, sans-serif; fill: #2a2416; text-anchor: middle; } .bd-vunum.red { fill: #c23a26; }
.bd-vuname { font: 700 5.5px Arial, sans-serif; letter-spacing: .12em; fill: #6b5f43; text-anchor: middle; }
.bd-needle { stroke: #17130c; stroke-width: 1.1; transform-origin: 60px 80px; transform: rotate(-50deg); transition: transform .12s linear; }
.bd-mside { display: flex; gap: 8px; align-items: stretch; }
.bd-mcol { display: flex; flex-direction: column; align-items: center; gap: 4px; justify-content: center; }
.bd-mcol label, .bd-crow label, .bd-gate label { font-size: 7.5px; letter-spacing: .12em; color: #a9a392; }
.bd-ladder { display: flex; gap: 2px; }
.bd-ladder i { width: 7px; height: 9px; border-radius: 1px; background: #101110; box-shadow: inset 0 1px 1px #000; --c: #5dfc9a; }
.bd-ladder i.on { background: var(--c); box-shadow: 0 0 5px var(--c); }
.bd-ladder i:nth-child(n+9) { --c: #ffb640; } .bd-ladder i:nth-child(n+11) { --c: #ff5a4a; }
.bd-ladder.gr { flex-direction: column; } .bd-ladder.gr i { width: 12px; height: 8px; --c: #ffb640; }
.bd-ladder.bar i { --c: #f5e9c4; width: 9px; }
.bd-ladder.step { gap: 1px; } .bd-ladder.step i { --c: #f5e9c4; width: 5.6px; height: 7px; } .bd-ladder.step i:nth-child(4n+1) { --c: #ffb640; background: #2a2114; } .bd-ladder.step i.on { background: var(--c); } .bd-ladder.ver i { --c: #5aa9f5; width: 14px; }
.bd-cond { flex: 1; display: flex; flex-direction: column; justify-content: center; gap: 5px; }
.bd-crow { display: flex; align-items: center; gap: 5px; } .bd-crow label { width: 44px; }
.bd-gate { margin-left: auto; display: flex; align-items: center; gap: 4px; }

.bd-led { display: block; width: 9px; height: 9px; border-radius: 50%; background: radial-gradient(circle at 35% 30%, #3a3a36, #0d0d0c 70%); box-shadow: 0 0 0 1px #000, 0 1px 0 #ffffff1c; --c: #ffb640; flex: none; }
.bd-led.on { background: radial-gradient(circle at 35% 30%, #fff, var(--c) 45%); box-shadow: 0 0 0 1px #000, 0 0 7px var(--c); }
.bd-led.go { --c: #5dfc9a; } .bd-led.red { --c: #ff5a4a; }

/* the modules of knobs */
.bd-flow { display: flex; flex-wrap: wrap; gap: 6px; align-content: space-between; min-height: 0; min-width: 0; overflow: hidden; --rows: 3; --cw: 56px; --kf: .5; --ks: calc(var(--cw) * var(--kf)); }
.bd-mod { flex: 1 0 auto; padding: 5px 6px 4px; --c: #f0a63a; }
.bd-mod h4, .bd-presets h4 { margin: 0 12px 3px; font: 700 8.5px/11px "Helvetica Neue", Arial, sans-serif; letter-spacing: .2em; text-transform: uppercase; color: var(--c, #e9e2cd); white-space: nowrap; }
.bd-grid { display: grid; grid-auto-flow: column; grid-template-rows: repeat(var(--rows), calc(var(--ks) + 27px)); grid-auto-columns: var(--cw); justify-content: space-evenly; }
.bd-k { display: flex; flex-direction: column; align-items: center; min-width: 0; --r: 0; --a: 0; --b: 0; }
.bd-k label { margin-top: 2px; width: 100%; padding: 0 1px; text-align: center; font-size: clamp(6.6px, calc(var(--cw) * .135), 9.5px); line-height: 1.12; color: #c9c3b1; overflow: hidden; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow-wrap: anywhere; }
.bd-ring { width: var(--ks); height: var(--ks); border-radius: 50%; display: grid; place-items: center; flex: none;
  background: conic-gradient(from 225deg, #0b0c0b 0 calc(var(--a) * 270deg), var(--c) 0 calc(var(--b) * 270deg), #0b0c0b 0 270deg, #0000 0); filter: drop-shadow(0 1px 0 #ffffff14); }
.bd-cap { width: 76%; height: 76%; border-radius: 50%; position: relative; transform: rotate(calc(-135deg + var(--r) * 270deg)); transition: transform .18s ease-out;
  background: radial-gradient(circle at 50% 28%, #5a5d5b, #2a2c2b 55%, #171817); box-shadow: 0 2px 3px #000c, inset 0 1px 0 #ffffff33, 0 0 0 1.5px #1c1e1d; }
.bd-cap i { position: absolute; left: 50%; top: 5%; width: 2px; height: 40%; margin-left: -1px; border-radius: 1px; background: #f5efe0; }
.bd-k.k1 > label { color: #d9b9ff; } .bd-k.k2 > label { color: #ff9f8c; }
.bd-k.k1 .bd-cap i { background: #c58af9; } .bd-k.k2 .bd-cap i { background: #f2674e; }
.bd-legend { display: flex; gap: 9px; margin: 0 0 4px 6px; font: 700 7px/10px "Helvetica Neue", Arial, sans-serif; letter-spacing: .14em; }
.bd-legend span::before { content: ''; display: inline-block; width: 6px; height: 6px; margin-right: 3px; border-radius: 50%; background: currentColor; }
.bd-legend .k1 { color: #c58af9; } .bd-legend .k2 { color: #f2674e; }
.bd-bpm { justify-content: center; }
.bd-bpmnum { min-width: 86%; padding: 2px 3px; border-radius: 3px; text-align: center; background: #07160e; box-shadow: inset 0 1px 3px #000, 0 1px 0 #ffffff1c; color: #7dffb0; text-shadow: 0 0 6px #37e08666;
  font: 700 calc(var(--ks) * .52)/1.25 ui-monospace, "SF Mono", Menlo, Consolas, monospace; font-variant-numeric: tabular-nums; }
.bd-sname.on { color: #fff; text-shadow: 0 0 6px #ffb640, 0 0 2px #ffb640; }
.bd-k.hot .bd-ring { filter: drop-shadow(0 0 5px var(--c)) brightness(1.35); }
.bd-k.hot label { color: #fff; }
.bd-k.none { visibility: hidden; }
.bd-tip { display: none; position: fixed; z-index: 2; max-width: 300px; padding: 6px 9px; border-radius: 4px; pointer-events: none; background: #07160e; box-shadow: 0 0 0 1px #3a3d3b, 0 6px 18px #000c;
  font: 12px/1.35 ui-monospace, "SF Mono", Menlo, Consolas, monospace; color: #b6ffd2; }
.bd-tip.on { display: block; }
.bd-tip b { display: block; white-space: pre; }
.bd-tip span { display: block; color: #5fae7e; font-size: 10.5px; } .bd-tip span:empty { display: none; }
/* in your hands */
.bd-k.mine, .bd-fader.mine { position: relative; }
.bd-k.mine::after, .bd-fader.mine::after { content: ""; position: absolute; top: 0; right: calc(50% - var(--ks, 20px) / 2 - 3px); width: 5px; height: 5px; border-radius: 50%; background: #fff; box-shadow: 0 0 5px #fff, 0 0 0 1px #000; pointer-events: none; }
.bd-fader.mine::after { top: auto; right: calc(50% - 16px); bottom: calc(var(--x) * (100% - 13px) + 4px); }
.bd-sw.tiny.mine::after, .bd-sw.cut.mine::after { right: 0; width: 4px; height: 4px; }
/* leaning on this track (Between tracks) */
.bd-k.lean, .bd-fader.lean { position: relative; }
.bd-k.lean::after, .bd-fader.lean::after { content: ""; position: absolute; top: 0; right: calc(50% - var(--ks, 20px) / 2 - 3px); width: 5px; height: 5px; border-radius: 50%; background: #ffb43c; box-shadow: 0 0 5px #ffb43c, 0 0 0 1px #000; pointer-events: none; }
.bd-fader.lean::after { top: auto; right: calc(50% - 16px); bottom: calc(var(--x) * (100% - 13px) + 4px); }
.bd-ring.bd-live, .bd-fader.bd-live { cursor: ns-resize; }
.bd-sw.bd-live, .bd-push { cursor: pointer; }
.grab .bd-cap, .grab .bd-fcap { transition: none; }
.bd-sw.held .bd-led { background: radial-gradient(circle at 35% 30%, #fff, var(--c) 45%); box-shadow: 0 0 0 1px #000, 0 0 7px var(--c); }
.bd-key { width: calc(var(--ks) * .8); height: calc(var(--ks) * .62); margin: calc(var(--ks) * .19) 0; border-radius: 3px; background: linear-gradient(#4a4d4b, #2a2c2b); box-shadow: 0 2px 0 #0c0d0c, 0 3px 4px #000a, inset 0 1px 0 #ffffff30, inset 0 -3px 0 var(--c); }
.bd-push:active .bd-key { transform: translateY(2px); box-shadow: 0 0 0 #0c0d0c, inset 0 1px 0 #ffffff30, inset 0 -3px 0 var(--c); }
.bd-push.hot .bd-key { filter: brightness(1.5); }
.bd-push.off { opacity: .45; cursor: default; }
.bd-push.lit .bd-key { box-shadow: 0 2px 0 #0c0d0c, 0 0 9px var(--c), inset 0 1px 0 #ffffff30, inset 0 -8px 0 var(--c); }
.bd-push.lit label { color: #fff; }
.bd-sel label { color: var(--c); font-weight: 700; }
/* the bass's styles: two keys to a knob's height, the one playing lit */
.bd-styles { grid-template-rows: repeat(calc(var(--rows) * 2), calc((var(--ks) + 27px) / 2)); grid-auto-columns: calc(var(--cw) * 1.3); }
.bd-style { justify-content: center; margin: 2px; border-radius: 3px; cursor: pointer; background: linear-gradient(#4a4d4b, #2a2c2b); box-shadow: 0 1px 0 #0c0d0c, 0 2px 3px #0008, inset 0 1px 0 #ffffff30, inset 0 -2px 0 var(--c); }
.bd-style label { margin: 0; cursor: pointer; pointer-events: none; }
.bd-style:active { transform: translateY(1px); }
.bd-style.lit { background: var(--c); box-shadow: 0 1px 0 #0c0d0c, 0 0 9px var(--c), inset 0 1px 0 #ffffff60; }
.bd-style.lit label { color: #101110; font-weight: 700; }
.bd-style.hot { filter: brightness(1.35); }
.bd-sw .bd-led { margin: calc((var(--ks) - 11px) / 2) 0; width: 11px; height: 11px; --c: var(--mc, #5dfc9a); }
.bd-mod .bd-sw .bd-led { --c: #5dfc9a; }
.bd-reels { grid-column: span 2; }
.bd-reelbox { height: var(--ks); display: flex; gap: 6px; }
.bd-reels svg { height: 100%; aspect-ratio: 1; fill: #101110; stroke: #8c8676; stroke-width: 1.6; animation: bd-spin var(--spin, 2s) linear infinite; animation-play-state: paused; }
.bd-reels.run svg { animation-play-state: running; }
@keyframes bd-spin { to { transform: rotate(360deg); } }
.bd-wait { margin: auto; font: 700 14px ui-monospace, monospace; letter-spacing: .3em; color: #6c675b; }

/* the strips */
.bd-low { display: grid; gap: 8px; min-height: 0; }
.bd-low > * { min-width: 0; min-height: 0; }
.bd-strips { display: flex; padding: 12px 10px 8px; overflow: hidden; }
.bd-gutter, .bd-strip { display: grid; grid-template-rows: 24px 25px 25px 25px 25px 14px 12px 20px minmax(0, 1fr); justify-items: center; align-items: center; }
.bd-gutter { width: 58px; flex: none; justify-items: end; padding-right: 7px; }
.bd-gutter span { font-size: 7px; letter-spacing: .1em; color: #8f8a7b; white-space: nowrap; }
.bd-gutter span:nth-child(2) { color: #f0a63a; } .bd-gutter span:nth-child(3) { color: #8bd450; } .bd-gutter span:nth-child(4) { color: #5aa9f5; }
.bd-scale { height: 100%; display: flex; flex-direction: column; justify-content: space-between; padding: 8px 0; align-items: flex-end; }
.bd-strip { flex: 1 1 0; min-width: 0; max-width: 60px; border-left: 1px solid #0c0d0c; box-shadow: inset 1px 0 0 #ffffff0d; }
.bd-strip.gap { margin-left: 7px; }
.bd-strip.fx { background: #f0a63a0b; } .bd-strip.out { background: #c58af90b; } .bd-strip.tape { background: #4fd1c50b; } .bd-strip.room { background: #ffffff08; }
.bd-sname { font-size: 7.6px; line-height: 1.05; text-align: center; color: #e9e2cd; padding: 0 1px; overflow: hidden; max-height: 24px; overflow-wrap: anywhere; font-weight: 600; }
.bd-k.mini { --ks: 20px; }
.bd-throws { display: flex; }
.bd-sw.tiny { padding: 3px 2px; } .bd-sw.cut { padding: 4px 2px; }
.bd-sw.tiny .bd-led { width: 6px; height: 6px; margin: 0; --c: inherit; }
.bd-sw.cut .bd-led { width: 22px; height: 10px; margin: 0; border-radius: 2px; --c: inherit; background: linear-gradient(#34201d, #1c1211); }
.bd-sw.cut .bd-led.on { background: linear-gradient(#ff8a7a, #ff3a2a); }
.bd-sw.hot .bd-led { outline: 1px solid #fff8; outline-offset: 1px; }
.bd-fader { position: relative; width: 100%; height: 100%; --x: 0; background: repeating-linear-gradient(#0000 0 9px, #ffffff12 9px 10px) center / 16px 100% no-repeat; }
.bd-slot { position: absolute; left: 50%; top: 6px; bottom: 6px; width: 4px; margin-left: -2px; border-radius: 2px; background: #060606; box-shadow: inset 0 1px 2px #000, 0 0 0 1px #ffffff12; }
.bd-lv { position: absolute; left: calc(50% + 12px); top: 6px; bottom: 6px; width: 4px; border-radius: 1px; background: #060606; overflow: hidden; pointer-events: none; }
.bd-lv i { position: absolute; left: 0; right: 0; bottom: 0; height: 0; transition: height .1s linear; background: linear-gradient(to top, #2fbf71 0 70%, #ffb640 70% 88%, #ff5a4a 88%); background-size: 100% var(--fh, 190px); background-position: bottom; }
.bd-fcap { position: absolute; left: 50%; width: 22px; height: 13px; margin-left: -11px; bottom: calc(var(--x) * (100% - 13px)); border-radius: 2px; transition: bottom .18s ease-out;
  background: linear-gradient(#d9d3c1 0 2px, #56595a 2px 5px, #f5efe0 5px 7px, #3b3d3d 7px 11px, #1c1d1d 11px); box-shadow: 0 3px 4px #000d, 0 0 0 1px #0b0c0c; }
.bd-fader.hot .bd-fcap { box-shadow: 0 0 9px #f5e9c4, 0 0 0 1px #fff; }

/* the presets */
.bd-presets { padding: 6px 8px; overflow: hidden; --pf: 9px; display: flex; flex-direction: column; }
.bd-pcols { column-count: 3; column-gap: 8px; flex: 1; min-height: 0; column-fill: auto; font-size: var(--pf); }
.bd-pgrp { break-inside: avoid; margin-bottom: .5em; }
.bd-pgrp h5 { margin: 0 0 .15em; font: 700 .78em/1.2 "Helvetica Neue", Arial, sans-serif; letter-spacing: .12em; text-transform: uppercase; color: #8f8a7b; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.bd-pre { display: flex; align-items: center; gap: .45em; padding: .16em .4em; margin-bottom: .14em; border-radius: 2px; cursor: pointer; white-space: nowrap; overflow: hidden;
  background: linear-gradient(#353836, #262827); box-shadow: 0 1px 0 #0a0a0a, inset 0 1px 0 #ffffff1c; line-height: 1.25; }
.bd-pre:hover { background: linear-gradient(#454846, #303231); }
.bd-pre i { width: .55em; height: .55em; border-radius: 50%; background: #0d0d0c; flex: none; }
.bd-pre.on i { background: #5dfc9a; box-shadow: 0 0 5px #5dfc9a; }
.bd-pre.on { color: #fff; }
.bd-pre span { overflow: hidden; text-overflow: ellipsis; }
`;

// ---- the way in ----
// A button in the page's header, on a screen wide enough for the desk,
// and the address /board (or ?board), which opens with the desk up.
const hdr = document.querySelector('header');
if (hdr) {
  const b = el('span', '', 'BOARD'); b.id = 'bdOpen'; b.onclick = () => show(true);
  const css = el('style'); css.textContent = '#bdOpen{display:none;font:600 12px system-ui,sans-serif;letter-spacing:.08em;padding:3px 10px;border-radius:99px;border:1px solid var(--line);color:var(--dim);cursor:pointer}@media (min-width:900px) and (min-height:500px){#bdOpen{display:inline-block}}';
  document.head.appendChild(css);
  hdr.appendChild(b);
}
// The page may have built its controls before this file ran: once more.
if (builtFor) { builtFor = ''; try { build(); renderDesk(); } catch (e) {} }
if (AT.test(location.pathname) || /[?&]board\b/.test(location.search)) show(true);
window.spacedubBoard = show;
})();
