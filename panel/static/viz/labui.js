// The Lab's drawer: every dial of viz/lab.js on the picture, live
// (VISUALIZER_OPTICAL_DESK_V3_SPEC.md, section 5). It is imported only
// when it is first opened; closed, it is one hidden element and no timer.
//
//   const lab = createLab(root, engine, { store, fromUrl })
//   lab.open(), lab.close(), lab.toggle(), lab.isOpen, lab.dispose()
//
// A dial moved is in the engine's knobs.lab at once (engine.setLab: one
// number into one object, so the next frame has it and nothing is made),
// and what differs from the resting values is kept in localStorage.
//   A/B        his values, then the resting ones, then his again
//   Copy JSON  what differs from rest, as one line to paste
//   Reset      everything to rest
//   Re-Bake    the same track painted over again
//   Next flow  the next of the five topologies
// The readout under the buttons is filled twelve times a second, and only
// while the drawer is open.
import { LAB, LAB_GROUPS, LAB_FOLDED, labChanged, FLOW_TOPOS, FLOW_NAMES, HAT_NAMES } from './lab.js';

const CSS = `
#vizLab { position: absolute; top: 0; right: 0; bottom: 0; width: 290px; max-width: 92vw; z-index: 3; display: none; flex-direction: column;
  background: #07090acc; -webkit-backdrop-filter: blur(14px); backdrop-filter: blur(14px); border-left: 1px solid #ffffff22; color: #dfe6e0;
  font: 500 11px/1.25 system-ui, sans-serif; touch-action: pan-y; }
#vizLab.on { display: flex; }
#vizLab .lh { display: flex; flex-wrap: wrap; gap: 5px; align-items: center; padding: calc(8px + env(safe-area-inset-top)) 10px 8px; border-bottom: 1px solid #ffffff1c; }
#vizLab .lh b { font: 700 11px/1 system-ui, sans-serif; letter-spacing: .16em; margin-right: auto; }
#vizLab button { font: 600 10px/1 system-ui, sans-serif; letter-spacing: .06em; color: #dfe6e0; background: #ffffff14; border: 1px solid #ffffff2e; border-radius: 99px; padding: 6px 9px; min-height: 26px; cursor: pointer; }
#vizLab button:hover { background: #ffffff26; }
#vizLab button[aria-pressed=true] { background: #9fc9b455; border-color: #9fc9b4; }
#vizLab .lb { flex: 1; overflow-y: auto; overscroll-behavior: contain; padding: 4px 10px calc(14px + env(safe-area-inset-bottom)); -webkit-overflow-scrolling: touch; }
#vizLab details { border-bottom: 1px solid #ffffff14; padding: 2px 0 6px; }
#vizLab summary { font: 700 10px/1 system-ui, sans-serif; letter-spacing: .12em; text-transform: uppercase; color: #9fc9b4; padding: 9px 0 7px; cursor: pointer; }
#vizLab .row { display: grid; grid-template-columns: 1fr 44px; gap: 1px 6px; align-items: center; padding: 3px 0; }
#vizLab .row.ch { grid-template-columns: 1fr 34px 24px 24px; }
#vizLab .row label { grid-column: 1 / -1; color: #dfe6e0cc; font-size: 10.5px; display: flex; justify-content: space-between; }
#vizLab .row.ch label { grid-column: 1 / -1; }
#vizLab .row input[type=range] { width: 100%; min-width: 0; margin: 0; accent-color: #9fc9b4; height: 20px; }
#vizLab .row output { font: 500 10px/1 ui-monospace, monospace; color: #dfe6e0aa; text-align: right; }
#vizLab .row.mod label { color: #ffd9a0; }
#vizLab .row select { grid-column: 1 / -1; font: 500 11px/1 system-ui, sans-serif; color: #dfe6e0; background: #ffffff14; border: 1px solid #ffffff2e; border-radius: 8px; padding: 6px 8px; }
#vizLab .row select option { background: #0b0d0c; color: #dfe6e0; }
#vizLab .sm { padding: 0; min-height: 22px; width: 24px; border-radius: 6px; font-size: 9.5px; }
#vizLab .sm.s[aria-pressed=true] { background: #e8c65a66; border-color: #e8c65a; }
#vizLab .sm.m[aria-pressed=true] { background: #e0685a66; border-color: #e0685a; }
#vizLab .hud { padding: 7px 10px 8px; border-bottom: 1px solid #ffffff1c; font: 500 9.5px/1.3 ui-monospace, monospace; color: #cfdad3; }
#vizLab .mt { display: grid; grid-template-columns: repeat(6, 1fr); gap: 3px 5px; margin-bottom: 5px; }
#vizLab .mt i { display: block; font-style: normal; position: relative; height: 15px; background: #ffffff10; border-radius: 3px; overflow: hidden; }
#vizLab .mt i u { position: absolute; inset: 0; transform-origin: left; transform: scaleX(0); background: #9fc9b477; text-decoration: none; }
#vizLab .mt.chn i u { background: #e8c65a66; }
#vizLab .mt i s { position: absolute; inset: 0; text-decoration: none; text-align: center; line-height: 15px; font-size: 8.5px; letter-spacing: .03em; }
#vizLab .st { white-space: pre-wrap; color: #dfe6e0b0; }
#vizLab textarea { width: 100%; box-sizing: border-box; height: 64px; margin-top: 6px; background: #000a; color: #dfe6e0; border: 1px solid #ffffff2e; border-radius: 6px; font: 10px/1.3 ui-monospace, monospace; }
@media (max-width: 640px) {
  #vizLab { top: auto; left: 0; right: 0; width: auto; max-width: none; height: 52%; border-left: 0; border-top: 1px solid #ffffff22; border-radius: 14px 14px 0 0; }
  #vizLab.small { height: auto; }
  #vizLab.small .lb, #vizLab.small .hud { display: none; }
  #vizLab .lh { padding-top: 8px; }
}
`;
const BANDS = [['sub', 'SUB'], ['low', 'LOW'], ['mid', 'MID'], ['pres', 'PRES'], ['air', 'AIR'], ['cent', 'CENT']];
const CHANS = [['bass', 'BASS'], ['kick', 'KICK'], ['snare', 'SNARE'], ['hat', 'HAT'], ['stab', 'STAB'], ['skank', 'SKANK'], ['organ', 'ORG'], ['mel', 'MEL'], ['horn', 'HORN'], ['siren', 'SIREN'], ['sigh', 'SIGH'], ['growl', 'GROWL']];

export function createLab(root, engine, opts) {
  opts = opts || {};
  const store = opts.store || 'sd_viz_lab_v3';
  const el = (tag, cls, txt) => { const e = document.createElement(tag); if (cls) e.className = cls; if (txt !== undefined) e.textContent = txt; return e; };
  if (!document.getElementById('vizLabCss')) { const c = el('style'); c.id = 'vizLabCss'; c.textContent = CSS; document.head.appendChild(c); }
  const lab = engine.getLab();
  // What was kept: his values from the last time (the engine may have them already; setting them again changes nothing).
  if (!opts.fromUrl) { try { const o = JSON.parse(localStorage.getItem(store) || 'null'); if (o && typeof o === 'object') engine.setLabAll(o); } catch (e) {} }

  const box = el('div'); box.id = 'vizLab'; box.setAttribute('role', 'region'); box.setAttribute('aria-label', 'Lab: the Optical Desk\'s tuning dials');
  const head = el('div', 'lh'), hud = el('div', 'hud'), body = el('div', 'lb');
  let isOpen = false, timer = 0, saveT = 0, mine = null, copyBox = null;
  const rows = {};   // k -> { row, input, out, s, m, def }

  // (Kept a fifth of a second after the last move, and at once when the drawer is let go of. In the B of A/B what is kept is still his.)
  const keep = () => { clearTimeout(saveT); saveT = 0; try { localStorage.setItem(store, JSON.stringify(mine || labChanged(lab))); } catch (e) {} };
  const save = () => { clearTimeout(saveT); saveT = setTimeout(keep, 200); };
  const fmt = v => Math.abs(v) >= 10 ? v.toFixed(1) : v.toFixed(v % 1 === 0 ? 0 : Math.abs(v) < 0.1 && v !== 0 ? 3 : 2);
  function show(k) {
    const r = rows[k], d = r.def;
    if (d.opts) { r.input.value = lab[k]; r.row.classList.toggle('mod', lab[k] !== d.def); }
    else { r.input.value = String(lab[k]); r.out.textContent = fmt(lab[k]); r.row.classList.toggle('mod', Math.abs(lab[k] - d.def) > 1e-6 || !!(d.ch && (lab[k + '_s'] || lab[k + '_m']))); }
    if (d.ch) { r.s.setAttribute('aria-pressed', String(!!lab[k + '_s'])); r.m.setAttribute('aria-pressed', String(!!lab[k + '_m'])); }
  }
  const sync = () => { for (const k in rows) show(k); };
  // A dial moved by hand: his values are the ones on the picture from here (the B of A/B is left).
  function set(k, v) { if (mine) { mine = null; ab.setAttribute('aria-pressed', 'false'); ab.textContent = 'A/B'; } engine.setLab(k, v); if (rows[k]) show(k); else show(k.slice(0, -2)); save(); }

  // ---- the buttons ----
  const btn = (txt, tip, fn) => { const b = el('button', '', txt); b.title = tip; b.onclick = fn; head.appendChild(b); return b; };
  head.appendChild(el('b', '', 'LAB'));
  const ab = btn('A/B', 'Your values, then the resting ones, then yours again', () => {
    if (mine) { engine.setLabAll(mine); mine = null; ab.setAttribute('aria-pressed', 'false'); ab.textContent = 'A/B'; }
    else { mine = labChanged(lab); engine.resetLab(); ab.setAttribute('aria-pressed', 'true'); ab.textContent = 'B: stock'; }
    sync();
  });
  ab.setAttribute('aria-pressed', 'false');
  const copy = btn('Copy JSON', 'What differs from the resting values, to paste into a message (shift: every value)', async ev => {
    const o = ev.shiftKey ? Object.assign({}, lab) : labChanged(mine ? Object.assign({}, lab, mine) : lab);
    // (The three dials of the bar go with it: they are part of the look.)
    o._bar = { soft: engine.knobs.soft, motion: engine.knobs.motion, detail: engine.knobs.detail, spark: engine.knobs.spark };
    const text = JSON.stringify(o);
    let ok = false;
    try { await navigator.clipboard.writeText(text); ok = true; } catch (e) {}
    copy.textContent = ok ? 'Copied' : 'Copy below';
    setTimeout(() => { copy.textContent = 'Copy JSON'; }, 1400);
    // (Where the page may not write to the clipboard: the line itself, selected.)
    if (!ok) { if (!copyBox) { copyBox = el('textarea'); copyBox.readOnly = true; copyBox.setAttribute('aria-label', 'The Lab\'s values as JSON'); hud.appendChild(copyBox); } copyBox.value = text; copyBox.focus(); copyBox.select(); }
  });
  btn('Reset', 'Every dial to rest, and no sound soloed or cut', () => { mine = null; ab.setAttribute('aria-pressed', 'false'); ab.textContent = 'A/B'; engine.resetLab(); sync(); save(); });
  btn('Re-Bake', 'Paint this track\'s plate over again', () => engine.rebake());
  btn('Next flow', 'The next of the seven topologies', () => {
    const t = engine.telemetry(), now = lab.flowTopo !== 'auto' ? lab.flowTopo : t ? t.topo : 'drift';
    set('flowTopo', FLOW_TOPOS[(FLOW_TOPOS.indexOf(now) + 1) % FLOW_TOPOS.length]);
  });
  // A picture of one's own as the plate (a photograph, a painting): the Desk finds its currents, its depth
  // and its seams from it and plays over it. It never leaves this browser. Pressed again, the track's own plate.
  const pick = el('input'); pick.type = 'file'; pick.accept = 'image/*'; pick.style.display = 'none';
  const img = btn('Image', 'Play the Desk over a picture of your own (a photograph, a painting). Again: the track\'s own plate', () => {
    if (img.getAttribute('aria-pressed') === 'true') { engine.setPlateImage(null); img.setAttribute('aria-pressed', 'false'); return; }
    pick.value = ''; pick.click();
  });
  img.setAttribute('aria-pressed', 'false');
  pick.onchange = async () => {
    const f = pick.files && pick.files[0];
    if (!f) return;
    try {
      // (No larger than a plate is painted: a phone's photograph is twelve million pixels.)
      // (And the plate's own shape, sixteen by nine, filled: the middle of a tall picture, not the whole of it squeezed.)
      const bmp = await createImageBitmap(f), c = document.createElement('canvas'), k = Math.max(1536 / bmp.width, 864 / bmp.height);
      c.width = 1536; c.height = 864;
      c.getContext('2d').drawImage(bmp, (1536 - bmp.width * k) / 2, (864 - bmp.height * k) / 2, bmp.width * k, bmp.height * k); if (bmp.close) bmp.close();
      if (engine.setPlateImage(c)) img.setAttribute('aria-pressed', 'true');
    } catch (e) { img.textContent = 'Not a picture'; setTimeout(() => { img.textContent = 'Image'; }, 1400); }
  };
  head.appendChild(pick);
  const fold = btn('\u2013', 'Fold the drawer away, or open it', () => { box.classList.toggle('small'); });
  fold.setAttribute('aria-label', 'Fold the drawer');
  const shut = btn('\u00D7', 'Close the Lab', () => api.close());
  shut.setAttribute('aria-label', 'Close the Lab');

  // ---- the readout ----
  const meter = (into, list) => list.map(([k, name]) => { const i = el('i'), u = el('u'), s = el('s', '', name); i.appendChild(u); i.appendChild(s); into.appendChild(i); return [k, u, s]; });
  const mtA = el('div', 'mt'), mtB = el('div', 'mt chn'), stat = el('div', 'st');
  const bands = meter(mtA, BANDS), chans = meter(mtB, CHANS);
  hud.appendChild(mtA); hud.appendChild(mtB); hud.appendChild(stat);
  let n = 0;
  function readout() {
    const t = engine.telemetry();
    if (!t) { stat.textContent = 'The Lab\'s dials are the Optical Desk\'s: choose it in the bar.'; return; }
    for (const [k, u] of bands) u.style.transform = 'scaleX(' + Math.max(0, Math.min(1, t[k])).toFixed(3) + ')';
    for (const [k, u] of chans) u.style.transform = 'scaleX(' + Math.max(0, Math.min(1, t[k])).toFixed(3) + ')';
    // (The words four times a second: they are for reading.)
    if (n++ % 3) return;
    const s = engine.stats(), g = s.gpuFrame;
    stat.textContent = (t.has ? 'heard' : 'no analyser (from the score)') + (t.note ? '  note ' + t.note + ' ' + Math.round(100 * t.conf) + '%' : '')
      + '\n' + t.school + ' \u00B7 ' + t.mood + ' (act ' + (1 + Math.round(t.act)) + ')' + (t.family ? '\n' + t.family : '')
      + '\nsection ' + t.section + ' \u00B7 ' + (FLOW_NAMES[t.topo] || t.topo) + (t.kaleido > 0.02 ? ' \u00B7 fold ' + Math.round(100 * t.kaleido) + '%' : '')
      + '\nhats: ' + (HAT_NAMES[t.hatMode] || t.hatMode) + (t.cuts ? ' (' + t.cuts + ' in flight)' : '') + ' \u00B7 plates ' + t.bakes
      + (t.follow ? '\nfollowing the desk: ' + t.follow : '')
      + '\n' + (g === null || g === undefined ? 'no GPU clock' : 'GPU ' + g.toFixed(2) + ' ms') + ' \u00B7 ' + Math.round(100 * s.scale) + '% a side \u00B7 ' + s.tier + ' \u00B7 ' + (100 * s.missedShare).toFixed(1) + '% late'
      + '\nframe ' + s.p50.toFixed(1) + ' / ' + s.p95.toFixed(1) + ' / ' + s.p99.toFixed(1) + ' ms against ' + s.cadence.toFixed(1) + ' \u00B7 page ' + s.cpuMs.toFixed(1) + ' ms \u00B7 worst run ' + s.worstStreak;
  }

  // ---- the dials ----
  for (const [gid, gname] of LAB_GROUPS) {
    const det = el('details'), sum = el('summary', '', gname);
    // (The archive is folded away until it is asked for; on a phone, so is everything but the newest.)
    det.open = !LAB_FOLDED[gid] && (gid === 'new' || innerWidth > 640);
    det.appendChild(sum);
    for (const d of LAB) {
      if (d.g !== gid) continue;
      const row = el('div', 'row' + (d.ch ? ' ch' : '')), lb = el('label', '', d.label), id = 'vizLab_' + d.k;
      lb.htmlFor = id; if (d.tip) row.title = d.tip;
      row.appendChild(lb);
      const r = { row, def: d };
      if (d.opts) {
        const sel = el('select'); sel.id = id;
        for (const o of d.opts) sel.appendChild(new Option(d.names && d.names[o] || o, o));
        sel.onchange = () => set(d.k, sel.value);
        row.appendChild(sel); r.input = sel;
      } else {
        const inp = el('input'); inp.id = id; inp.type = 'range'; inp.min = String(d.min); inp.max = String(d.max); inp.step = String(d.max - d.min <= 0.6 ? 0.005 : 0.01);
        inp.oninput = () => set(d.k, +inp.value);
        // (A double click, or a double tap, puts a dial back to rest.)
        inp.ondblclick = () => set(d.k, d.def);
        const out = el('output'); out.htmlFor = id;
        row.appendChild(inp); row.appendChild(out); r.input = inp; r.out = out;
        if (d.ch) {
          const s = el('button', 'sm s', 'S'), m = el('button', 'sm m', 'M');
          s.title = 'Solo: only this (and any other soloed) moves the picture'; m.title = 'Mute: this does nothing to the picture';
          s.setAttribute('aria-label', 'Solo ' + d.label); m.setAttribute('aria-label', 'Mute ' + d.label);
          s.onclick = () => set(d.k + '_s', lab[d.k + '_s'] ? 0 : 1); m.onclick = () => set(d.k + '_m', lab[d.k + '_m'] ? 0 : 1);
          row.appendChild(s); row.appendChild(m); r.s = s; r.m = m;
        }
      }
      rows[d.k] = r;
      det.appendChild(row);
    }
    body.appendChild(det);
  }
  box.appendChild(head); box.appendChild(hud); box.appendChild(body);
  root.appendChild(box);
  // (Nothing done in the drawer is a touch on the picture under it.)
  for (const ev of ['pointerdown', 'pointerup', 'pointermove', 'click', 'wheel']) box.addEventListener(ev, e => e.stopPropagation());
  sync();

  const api = {
    el: box, get isOpen() { return isOpen; },
    open() { if (isOpen) return; isOpen = true; sync(); box.classList.add('on'); readout(); timer = setInterval(readout, 83); if (opts.onToggle) opts.onToggle(true); },
    close() { if (!isOpen) return; isOpen = false; box.classList.remove('on'); clearInterval(timer); timer = 0; if (opts.onToggle) opts.onToggle(false); },
    toggle() { if (isOpen) api.close(); else api.open(); },
    sync,
    dispose() { api.close(); if (saveT) keep(); box.remove(); },
  };
  return api;
}
