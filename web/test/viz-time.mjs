// The visualizer's time, without a browser: the director alone, played
// through the fixture score at several rates of frames.
//
//   node web/test/viz-time.mjs
//
// What it holds the director to (CRITIQUE.md, "Make the rhythm survive
// rendering"): an attack is the same attack at any frame rate, with the
// same id, seen on the first frame after it sounds, and what it lays down
// over a stretch of time is the same within a twentieth; a seek replays
// nothing; the return is found from the score's position, whether or not
// a frame was drawn on the way to it.
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const viz = path.join(path.dirname(fileURLToPath(import.meta.url)), '../../panel/static/viz');
const { createDirector, tail, KICK, CHORD } = await import(pathToFileURL(path.join(viz, 'director.js')));
const { FIXTURE } = await import(pathToFileURL(path.join(viz, 'fixture.js')));

let failed = 0;
const check = (ok, what, detail = '') => { console.log((ok ? 'ok    ' : 'FAIL  ') + what + (detail ? ': ' + detail : '')); if (!ok) failed++; };
const stepSec = 15 / FIXTURE.bpm, bar = n => n * 16 * stepSec;
const fresh = score => { const d = createDirector(); d.setScore(score || FIXTURE); d.fs.standby = 0; return d; };
const TAU = 0.25;

// Play from `from` to `to` seconds at the times `times` gives, and add up
// what the kicks at or after `from` lay down in their first `win` seconds.
function run(times, from, win, score, until = 1e9) {
  const d = fresh(score), ids = new Set(), firstAge = new Map();
  let sum = 0, last = null;
  for (const t of times) {
    const f = d.frame(t, true, last === null ? 1 / 60 : Math.min(0.05, t - last), {});
    last = t;
    for (const e of f.events) {
      if (!e.live || e.at < from - 1e-9 || e.at >= until) continue;
      if (!ids.has(e.id)) { ids.add(e.id); firstAge.set(e.id, e.age); }
      if (e.voice === KICK) sum += tail(e.v, TAU, Math.min(e.a0, win), Math.min(e.age, win));
    }
  }
  return { sum, ids, firstAge, d };
}
const even = (hz, offset, from, to) => { const out = []; for (let i = Math.round(-hz); (i + offset) / hz < to - from; i++) out.push(from + (i + offset) / hz); return out; };

// ---- one kick, at three rates, on the frame and nearly a frame late ----
{
  const at = bar(16), rows = [];
  let lo = 1e9, hi = 0;
  for (const hz of [30, 60, 120]) for (const off of [0, 0.95]) {
    // (Time enough for the last frame to pass the window at any rate.)
    const r = run(even(hz, off, at, at + 0.4 + 0.2), at, 0.4, null, at + 0.1);
    rows.push(`${hz} Hz ${off ? 'late' : 'on it'} ${r.sum.toFixed(4)}`);
    lo = Math.min(lo, r.sum); hi = Math.max(hi, r.sum);
  }
  check(hi / lo < 1.05, 'a kick lays down the same at 30, 60 and 120 frames a second, on time or a frame late', `${lo.toFixed(4)} to ${hi.toFixed(4)} (${rows.join(', ')})`);
}

// ---- four bars with everything in them: the same attacks, seen at once ----
{
  const from = bar(16), to = bar(20), runs = {};
  for (const hz of [30, 60, 120]) runs[hz] = run(even(hz, 0.37, from, to + 0.5), from, 0.4, null, to);
  // Uneven frames, and one gap of a tenth of a second.
  let seed = 7; const rnd = () => (seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff;
  const jit = []; for (let t = from - 1; t < to + 0.5; t += (0.5 + rnd()) / 60) jit.push(t);
  runs.jitter = run(jit, from, 0.4, null, to);
  const gap = even(60, 0.2, from, to + 0.5).filter(t => t < bar(17) - 0.03 || t > bar(17) + 0.07);
  runs.gap = run(gap, from, 0.4, null, to);
  const ref = runs[60];
  const inside = r => [...r.ids].sort().join(',');
  const sameIds = Object.values(runs).every(r => inside(r) === inside(ref));
  check(sameIds && ref.ids.size > 40, 'the same attacks, by id, at every rate, with uneven frames and across a gap', `${ref.ids.size} of them`);
  const sums = Object.entries(runs).map(([k, r]) => `${k} ${r.sum.toFixed(3)}`);
  const all = Object.values(runs).map(r => r.sum);
  check(Math.max(...all) / Math.min(...all) < 1.05, 'and the kicks of four bars lay down the same', sums.join(', '));
  const worst = Math.max(...[...runs[60].firstAge.values()]);
  check(worst <= 1 / 60 + 1e-6, 'an attack is seen on the first frame after it sounds', `at most ${(worst * 1000).toFixed(1)} ms old at 60 Hz`);
  const worstGap = Math.max(...[...runs.gap.firstAge.values()]);
  check(worstGap <= 0.1 + 1 / 60 && worstGap > 1 / 60, 'after a gap it is as old as it is, and whole', `${(worstGap * 1000).toFixed(0)} ms old, its past laid down with it`);
}

// ---- the return, with the frame on it skipped ----
{
  const d = fresh(), at = bar(32);
  let f = null;
  for (let t = at - 1; t < at - 0.06; t += 1 / 60) f = d.frame(t, true, 1 / 60, {});
  check(f.future.returnIn > 0.05 && f.future.returnIn < 0.1, 'before the return, the seconds to it are known', f.future.returnIn.toFixed(3));
  f = d.frame(at + 0.09, true, 0.05, {});
  check(Math.abs(f.future.dropSecs - 0.09) < 1e-6 && f.future.dropW === 1 && f.jump === 0, 'a frame skipped over the return: it is 90 ms old and whole', `dropSecs ${f.future.dropSecs.toFixed(3)}, weight ${f.future.dropW}`);
  // Joined sixteen seconds after it, never having seen it.
  const late = fresh().frame(at + 16, true, 1 / 60, {});
  check(Math.abs(late.future.dropSecs - 16) < 1e-6 && late.future.dropW === 1, 'joined later, the return is where the score says', `dropSecs ${late.future.dropSecs.toFixed(2)}`);
}

// ---- the fakeout at 44 is not the return at 44.5 ----
{
  const a = fresh().frame(bar(44) + 0.2, true, 1 / 60, {}).future, b = fresh().frame(bar(44.5) + 0.2, true, 1 / 60, {}).future;
  check(a.fakeHold === 1 && Math.abs(a.fakeSecs - 0.2) < 1e-6 && a.returnIn > 0.5 && b.fakeHold === 0 && Math.abs(b.dropSecs - 0.2) < 1e-6 && b.fakeSecs > 1e8,
    'at 44 the band is held out (a fake), at 44.5 it is back', `fake ${a.fakeSecs.toFixed(2)} s in and ${a.returnIn.toFixed(2)} s to go; then ${b.dropSecs.toFixed(2)} s after`);
}

// ---- a map of time with a bend in it ----
{
  const sc = JSON.parse(JSON.stringify(FIXTURE));
  // Half speed from bar 30 to the end: the return at 32 comes later.
  const s30 = 30 * 16, all = sc.bars * 16;
  sc.warp = [[0, 0], [s30, s30 * stepSec], [all, s30 * stepSec + (all - s30) * stepSec * 1.04]];
  const d = fresh(sc), ret = d.relAt(32 * 16);
  check(Math.abs(d.stepAt(ret) - 512) < 1e-6 && ret > bar(32), 'seconds to steps and back agree on a bent map', `the return at ${ret.toFixed(3)} s, not ${bar(32).toFixed(3)}`);
  let prev = null, worst = 0;
  for (let t = ret + 0.01; t < ret + 3; t += 1 / 60) { const f = d.frame(t, true, 1 / 60, {}); if (prev !== null) worst = Math.max(worst, Math.abs(f.future.dropSecs - prev - 1 / 60)); prev = f.future.dropSecs; }
  check(worst < 1e-6, 'and the seconds since a return run at one second a second across it');
}

// ---- a seek back, and a first frame in the middle ----
{
  const d = fresh();
  for (let t = bar(20); t < bar(21); t += 1 / 60) d.frame(t, true, 1 / 60, {});
  const f = d.frame(bar(12) + 0.3, true, 1 / 60, {});
  const live = f.events.filter(e => e.live);
  const laid = live.reduce((a, e) => a + tail(e.v, TAU, e.a0, e.age), 0);
  check(f.jump === 1 && live.length > 5 && laid === 0 && live.every(e => e.age >= 0 && e.age <= 3), 'a seek back: the attacks of that place at their own ages, and nothing laid down for them', `${live.length} attacks`);
  const g = d.frame(bar(12) + 0.3 + 1 / 60, true, 1 / 60, {});
  check(g.jump === 0 && g.events.filter(e => e.live).every(e => Math.abs(e.age - e.a0 - 1 / 60) < 1e-9 || e.a0 === 0), 'and the next frame follows it');
  const j = fresh().frame(bar(34), true, 1 / 60, {});
  check(j.jump === 1 && j.events.some(e => e.live && e.voice === KICK && e.age > 0.4) && j.events.every(e => !e.live || e.a0 === e.age), 'a first frame in the middle of a track has its recent attacks, already old');
  // Held: nothing ages and nothing is laid down.
  const h1 = d.frame(bar(12) + 0.5, false, 1 / 60, {}), ages = h1.events.map(e => e.age);
  const h2 = d.frame(bar(12) + 0.5, false, 1 / 60, {});
  check(h2.events.every((e, i) => !e.live || (e.age === ages[i] && e.a0 === e.age)), 'a held moment stays held');
}

// ---- a voice the plan has out is out, and the rest go on ----
{
  // Bars 0 to 8 of the fixture have the stab off.
  const f = fresh().frame(bar(4) + 0.1, true, 1 / 60, {});
  const stabs = f.events.filter(e => e.live && e.voice === CHORD && (e.id >> 22) === 3), kicks = f.events.filter(e => e.live && e.voice === KICK);
  check(stabs.length > 0 && stabs.every(e => e.v === 0) && kicks.some(e => e.v > 0.5), 'a voice the plan leaves out makes no mark, and the kick beside it does');
  // A strip that says nothing for a while: its attacks lose their strength.
  const d = fresh(), strips = ['kick', 'snare', 'hat', 'bass'];
  let m = null, g = null;
  for (let t = bar(16); t < bar(19); t += 1 / 60) { if (!m || Math.round(t * 10) !== Math.round((t - 1 / 60) * 10)) m = [1, 1, 0.5, 1, 0, 0, 0, 0.5, 0.5, 0.5]; g = d.frame(t, true, 1 / 60, { meters: m, strips }); }
  const k = g.events.filter(e => e.live && e.voice === KICK && e.age < 1), sn = g.events.filter(e => e.live && e.voice === 1 && e.age < 1);
  check(k.length > 0 && k.every(e => e.v < 0.1) && sn.some(e => e.v > 0.5), 'a strip gone quiet on the desk takes its attacks with it');
}

// ---- the three chord instruments are told apart ----
{
  const f = fresh().frame(bar(16) + 0.45, true, 1 / 60, {});
  const subs = new Set(f.events.filter(e => e.live && e.voice === CHORD && e.v > 0).map(e => e.sub));
  check(subs.has(0) && subs.has(1) && subs.has(2) && f.events.every(e => !e.live || e.voice === CHORD || e.sub === 0), 'a chord says which instrument played it: the stab, the skank or the organ');
}

// ---- what the Optical Desk's second pass asked of the director ----
{
  const { STRIPS } = await import(pathToFileURL(path.join(viz, 'director.js')));
  // Every strip of the desk, by the engine's own order of names (any order).
  const names = ['room', ...STRIPS].reverse(), m = new Array(6 + names.length).fill(0);
  m[0] = 1; m[3] = 1; m[6 + names.indexOf('melodica')] = 0.5; m[6 + names.indexOf('tvocals')] = 0.5;
  let d = fresh(), f = null;
  for (let t = bar(16); t < bar(16) + 0.5; t += 1 / 60) f = d.frame(t, true, 1 / 60, { meters: m, strips: names });
  check(STRIPS.length === 25 && f.live.strip.melodica > 0.5 && f.live.strip.tvocals > 0.5 && f.live.strip.horn < 0.01, 'all twenty-five strips are read, each by its name', `melodica ${f.live.strip.melodica.toFixed(2)}`);
  // The desk's fader and cut, at once and without a meter.
  d = fresh();
  for (let t = bar(16); t < bar(16) + 0.45; t += 1 / 60) f = d.frame(t, true, 1 / 60, { desk: { 'kick.mute': 1, 'stab.fader': -60, 'hat.fader': 0, 'snare.fader': -12 } });
  const kk = f.events.filter(e => e.live && e.voice === KICK);
  check(f.live.gate.kick < 0.01 && f.live.gate.stab < 0.01 && Math.abs(f.live.gate.hat - 1) < 0.01 && f.live.gate.snare > 0.4 && f.live.gate.snare < 0.7 && f.live.gate.bass === 1 && kk.length > 0 && kk.every(e => e.v < 0.05 && e.p > 0.5),
    'a cut or a fader pulled down is known at once from the desk, and a cut kick makes no mark', `snare at -12 dB ${f.live.gate.snare.toFixed(2)}`);
  // A sparse hit is whole at its onset, meters or no: the strip silent for
  // three seconds, then one kick, and the meter a tenth of a second late.
  d = fresh();
  const strips = ['kick', 'snare', 'hat', 'bass'], quiet = [1, 1, 0.5, 1, 0, 0, 0, 0, 0, 0], loud = [1, 1, 0.5, 1, 0, 0, 0.5, 0.5, 0.5, 0.5];
  const sparse = Object.assign({}, FIXTURE, { pat: Object.assign({}, FIXTURE.pat, { kick: [[], [[0, 1]]] }) });
  d = fresh(sparse);
  let first = null;
  for (let t = bar(16) + 0.2; t < bar(17) + 0.3; t += 1 / 60) {
    f = d.frame(t, true, 1 / 60, { meters: (t > bar(17) + 0.1 ? loud : quiet).slice(), strips });
    const e = f.events.find(e => e.live && e.voice === KICK && e.at >= bar(17) - 1e-6);
    if (e && first === null) first = e.v;
  }
  check(first !== null && first > 0.9, 'a kick after three seconds of silence is whole on its first frame, before any meter has moved', `${first}`);
  // And it still goes when the plan has had two of them and the strip said nothing.
  d = fresh();
  for (let t = bar(16); t < bar(18); t += 1 / 60) f = d.frame(t, true, 1 / 60, { meters: quiet.slice(), strips });
  const late = f.events.filter(e => e.live && e.voice === KICK && e.age < 0.6);
  check(late.length > 0 && late.every(e => e.v < 0.1), 'a kick the plan has and nobody hears loses its mark within two hits');
  // The drums as played (`drums`): where the score has them they are the
  // kick, the snare and the hats, and the written patterns are not. Bar
  // 16 a break's bar, bar 17 a beatless one, every other as written.
  {
    const W = [FIXTURE.pat.kick[0], FIXTURE.pat.snare[0], FIXTURE.pat.hat[0]];
    const at = Array.from({ length: FIXTURE.bars }, (_, b) => b === 16 ? 1 : b === 17 ? 2 : 0);
    const played = Object.assign({}, FIXTURE, { drums: { at, bars: [W, [[[0, 1], [10.5, 0.85]], [[4, 1, 0.85]], []], [[], [], []]] } });
    const kicksIn = (score, b) => { const got = new Set(), dd = fresh(score); for (let t = bar(b) - 0.5; t < bar(b + 1) - 0.01; t += 1 / 60) for (const e of dd.frame(t, true, 1 / 60, {}).events) if (e.live && e.voice === KICK && e.step >= b * 16 && e.step < (b + 1) * 16) got.add(e.step - b * 16); return [...got].sort((x, y) => x - y).join(' '); };
    check(kicksIn(played, 16) === '0 10.5' && kicksIn(played, 17) === '' && kicksIn(played, 18) === '0 4 8 12' && kicksIn(FIXTURE, 16) === '0 4 8 12',
      'the kick is the kick as played where the score has it, and as written where it has not', `bar 16 "${kicksIn(played, 16)}", 17 "${kicksIn(played, 17)}", 18 "${kicksIn(played, 18)}"`);
    {
      const dd = fresh(played);
      let peak = 0;
      for (let t = bar(17) + 0.6; t < bar(18) - 0.05; t += 1 / 60) peak = Math.max(peak, dd.frame(t, true, 1 / 60, {}).notes.kickImpact);
      check(peak < 0.3, 'and a bar with no drums has no kick in the numbers of the moment', peak.toFixed(2));
    }
    // (A `drums` that is not whole is not believed.)
    check(kicksIn(Object.assign({}, FIXTURE, { drums: { at: [0, 1], bars: [W] } }), 16) === '0 4 8 12', 'a list of drums with no place for every bar is left alone');
  }
  // How open a hat is, and how long a chord.
  f = fresh().frame(bar(16) + 0.45, true, 1 / 60, {});
  const hat = f.events.find(e => e.live && e.voice === 2), stab = f.events.find(e => e.live && e.voice === CHORD && e.sub === 0);
  check(hat && hat.dur === 0.2 && stab && stab.dur === 2, 'a hat says how open it is and a chord how long', hat ? `${hat.dur}` : 'no hat');
  // The voice played as an instrument is the voice's visitor.
  const mi = Object.assign({}, FIXTURE, { gestures: [{ t: 'reveal', f: 16 * 16, e: 16 * 20, v: 'micinst' }] });
  f = fresh(mi).frame(bar(18), true, 1 / 60, {});
  check(f.future.visitors.voice > 0.9, 'a reveal of micinst is the voice', `${f.future.visitors.voice.toFixed(2)}`);
  // The sound itself. With nothing to hear with, the score fills the names in.
  d = fresh();
  for (let t = bar(16); t < bar(16) + 0.4; t += 1 / 60) f = d.frame(t, true, 1 / 60, {});
  check(f.audio.has === 0 && f.audio.sub > 0.3 && f.audio.flux === 0 && f.audio.centroid > 0 && f.audio.centroid < 1, 'with no analyser the bands come from the score', `sub ${f.audio.sub.toFixed(2)}`);
  // With one: sound low down is the sub's, sound from 2 to 4 kHz the presence's and brighter, and a new sound is flux.
  const fake = (lo, hi) => ({ fftSize: 2048, frequencyBinCount: 1024, context: { sampleRate: 48000 }, lo, hi, getByteFrequencyData(b) { b.fill(0); const w = 48000 / 2048; for (let i = Math.round(this.lo / w); i <= Math.round(this.hi / w); i++) b[i] = 200; } });
  const an = fake(30, 80);
  d = fresh();
  for (let t = bar(16); t < bar(16) + 0.5; t += 1 / 60) f = d.frame(t, true, 1 / 60, { analyser: an });
  const lowC = f.audio.centroid, subOnly = f.audio.has === 1 && f.audio.sub > 0.8 && f.audio.pres < 0.05 && f.audio.air < 0.05;
  an.lo = 2000; an.hi = 4000;
  f = d.frame(bar(16) + 0.5 + 1 / 60, true, 1 / 60, { analyser: an });
  const flux = f.audio.melFlux;
  for (let t = bar(16) + 0.52; t < bar(16) + 1.2; t += 1 / 60) f = d.frame(t, true, 1 / 60, { analyser: an });
  check(subOnly && flux > 0.9 && f.audio.pres > 0.8 && f.audio.sub < 0.1 && f.audio.centroid > 0.7 && f.audio.melFlux < 0.1, 'with one: five bands, how bright the middle is, and what came in new', `presence ${f.audio.pres.toFixed(2)}, brightness ${lowC.toFixed(2)} to ${f.audio.centroid.toFixed(2)}, flux ${flux.toFixed(2)}`);
}

// ---- pitch, and the track's sections ----
{
  const { BASS } = await import(pathToFileURL(path.join(viz, 'director.js')));
  // The bass's notes are attacks too, each with its pitch, from the phrase its block plays.
  let d = fresh(), f = null;
  for (let t = bar(16); t < bar(16) + 0.6; t += 1 / 60) f = d.frame(t, true, 1 / 60, {});
  const b16 = f.events.filter(e => e.live && e.voice === BASS && e.at >= bar(16) - 1e-6);
  check(b16.length > 0 && b16[0].pitch === 0 && b16[0].dur === 6 && f.notes.bassSemi === 0 && f.notes.bassStep === 16 * 16, 'a bass note is an attack with its pitch and its length, from its block\'s own phrase', b16.length ? `pitch ${b16[0].pitch}, length ${b16[0].dur}` : 'none');
  d = fresh();
  for (let t = bar(8) + 0.5; t < bar(8) + 1.2; t += 1 / 60) f = d.frame(t, true, 1 / 60, {});
  check(f.notes.bassSemi === 7 && f.events.some(e => e.live && e.voice === BASS && e.pitch === 7 && e.v > 0.5), 'and the note sounding says how high it is', `${f.notes.bassSemi}`);
  // A chord's attack has the chord's root; after the key moves, both move with it.
  f = fresh().frame(bar(19) + 0.2, true, 1 / 60, {});
  const c19 = f.events.find(e => e.live && e.voice === CHORD && e.at >= bar(19) - 1e-6);
  const g = fresh().frame(bar(55) + 0.2, true, 1 / 60, {});
  check(f.future.chordRoot === 5 && f.future.chordSpan === 10 && c19 && c19.pitch === 5 && g.future.chordRoot === 10, 'a chord says its root, and a change of key moves it', `${f.future.chordRoot}, then ${g.future.chordRoot}`);
  // The plan's block: which, and how far in.
  f = fresh().frame(bar(34.5), true, 1 / 60, {});
  check(f.block.i === 4 && f.block.n === 9 && f.block.bass === 1 && f.block.dyn === 1 && Math.abs(f.block.into - 2.5) < 1e-6, 'the block of the plan the listener is in, and how far into it', `block ${f.block.i}, ${f.block.into.toFixed(2)} bars in`);
  // The echo's repeats go by the desk's own time where it says.
  const throwAt = 10 * 16 + 4;
  f = fresh().frame(bar(11), true, 1 / 60, {});
  const r3 = f.events.filter(e => e.live && e.voice === 4).map(e => e.step - throwAt).sort((a, b) => a - b);
  f = fresh().frame(bar(11), true, 1 / 60, { desk: { 'echo.time': 2 * 15 / 124, 'echo.fb': 0.8 } });
  const r2 = f.events.filter(e => e.live && e.voice === 4).map(e => e.step - throwAt).sort((a, b) => a - b);
  check(r3[1] === 3 && r2[1] === 2 && r2.length > r3.length, 'an echo\'s repeats are three steps apart, or as far as the desk\'s echo time says', `${r3.slice(0, 3)} and ${r2.slice(0, 3)}`);
  // The tune's pitch, heard: one tone among a little noise, then another a fifth up.
  const tone = hz => ({ fftSize: 2048, frequencyBinCount: 1024, context: { sampleRate: 48000 }, hz, getByteFrequencyData(b) { const w = 48000 / 2048, c = this.hz / w; for (let i = 0; i < b.length; i++) b[i] = Math.max(20, Math.round(220 * Math.exp(-((i - c) * (i - c)) / 1.5))); } });
  const an = tone(440);
  d = fresh();
  for (let t = bar(16); t < bar(16) + 0.5; t += 1 / 60) f = d.frame(t, true, 1 / 60, { analyser: an });
  const a4 = f.audio.semi, conf = f.audio.conf;
  an.hz = 659.26;
  let stepped = null, t = bar(16) + 0.5;
  for (; t < bar(16) + 1; t += 1 / 60) { f = d.frame(t, true, 1 / 60, { analyser: an }); if (f.audio.noteAge === 0 && stepped === null) stepped = f.audio.noteStep; }
  check(Math.abs(a4 - 12) < 0.35 && conf > 0.6 && stepped !== null && Math.abs(stepped - 7) < 0.5 && Math.abs(f.audio.semi - 19) < 0.35 && f.audio.pitch > 0.4, 'the pitch of a tone is heard to the semitone, and a new note says how far it stepped', `A at ${a4.toFixed(2)}, then a step of ${stepped === null ? 'none' : stepped.toFixed(2)} to ${f.audio.semi.toFixed(2)}`);
  // Noise alone is no pitch.
  const noise = { fftSize: 2048, frequencyBinCount: 1024, context: { sampleRate: 48000 }, getByteFrequencyData(b) { for (let i = 0; i < b.length; i++) b[i] = 120 + ((i * 37) % 11); } };
  d = fresh();
  for (let t = bar(16); t < bar(16) + 0.5; t += 1 / 60) f = d.frame(t, true, 1 / 60, { analyser: noise });
  check(f.audio.has === 1 && f.audio.conf < 0.25, 'and a sound with no tone in it has no pitch', `${f.audio.conf.toFixed(2)}`);
}


// ---- the mix between tracks, the eight bands, and the desk's newly read dials (2027-01-02) ----
{
  // A track that is mixed out of over its last eight bars, a horn teasing the next track's hook in the last four; and mixed into over its first eight.
  const gs = FIXTURE.gestures.filter(g => g.t !== 'wash' && g.t !== 'airlock').concat([{ t: 'mixin', f: 0, e: 8 * 16 }, { t: 'mixout', f: 64 * 16, e: 72 * 16, v: 'horn' }]);
  const sc = Object.assign({}, FIXTURE, { airlock: 0, swing: 0.11, skeleton: 'onedrop', gestures: gs });
  const at = b => fresh(sc).frame(bar(b), true, 1 / 60, {});
  const a = at(0.5), b = at(6), c = at(20), o1 = at(65), o2 = at(70), o3 = at(71.9);
  check(a.future.mixIn > 0.9 && b.future.mixIn > 0.1 && b.future.mixIn < 0.4 && c.future.mixIn === 0 && c.future.mixOut === 0, 'a way in from the last track is all of itself at the first bar and gone by its end', `${a.future.mixIn.toFixed(2)}, ${b.future.mixIn.toFixed(2)}, ${c.future.mixIn.toFixed(2)}`);
  check(o1.future.mixOut > 0 && o1.future.mixOut < 0.3 && o3.future.mixOut > 0.9 && o1.future.tease === 0 && o2.future.tease === 1 && o2.future.teaseVoice === 'horn' && o2.future.washDissolve === 0 && o2.future.airlockVoid === 0,
    'a way out is followed to its end, its tease is the last four bars and names its voice, and nothing is washed', `${o1.future.mixOut.toFixed(2)} then ${o3.future.mixOut.toFixed(2)}; tease ${o1.future.tease} then ${o2.future.tease} (${o2.future.teaseVoice})`);
  check(c.swing === 0.11 && c.skel === 0 && fresh().frame(bar(20), true, 1 / 60, {}).skel === 2, 'the riddim\'s swing and its skeleton are the score\'s');
  // Eight bands: a tone at 1 kHz is the fifth bar's and nobody else's.
  const tone = { fftSize: 2048, frequencyBinCount: 1024, context: { sampleRate: 48000 }, getByteFrequencyData(b2) { const c2 = 1000 / (48000 / 2048); for (let i = 0; i < b2.length; i++) b2[i] = Math.max(12, Math.round(230 * Math.exp(-((i - c2) * (i - c2)) / 6))); } };
  const d = fresh(); let f = null;
  for (let t = bar(16); t < bar(16) + 0.6; t += 1 / 60) f = d.frame(t, true, 1 / 60, { analyser: tone });
  const b8 = Array.from(f.audio.b8), top = b8.indexOf(Math.max(...b8));
  check(b8.length === 8 && top === 4 && b8[4] > 0.6 && b8[1] < 0.3 && b8[7] < 0.3, 'eight bands are heard, and a tone at 1 kHz stands in the fifth of them alone', b8.map(x => x.toFixed(2)).join(' '));
  // With nothing to hear, the eight are drawn from the five, so a world that reads them has something.
  const n8 = Array.from(fresh().frame(bar(16) + 0.1, true, 1 / 60, {}).audio.b8);
  check(n8.every(x => x >= 0 && x <= 1) && n8.some(x => x > 0.05), 'with no analyser the eight bands are the five\'s, from the score', n8.map(x => x.toFixed(2)).join(' '));
  // The panel's meters end in eight bands (engine/main.scd, sdBands): read where there is no analyser, each against its own loudest.
  { const { STRIPS } = await import(pathToFileURL(path.join(viz, 'director.js'))), names = STRIPS.slice(0, 21), dm = fresh(); let fm = null, m = null;
    for (let t = bar(16); t < bar(16) + 1; t += 1 / 60) { if (!m || Math.round(t * 10) !== Math.round((t - 1 / 60) * 10)) m = [1, 1, 0.5, 1, 1, 0].concat(names.map(() => 0.1), [0.001, 0.001, 0.2, 0.001, 0.001, 0.001, 0.05, 0.001]); fm = dm.frame(t, true, 1 / 60, { meters: m, strips: names }); }
    const q = Array.from(fm.audio.b8), short = fresh().frame(bar(16), true, 1 / 60, { meters: [1, 1, 0.5, 1, 1, 0].concat(names.map(() => 0.1)), strips: names });
    check(fm.audio.has === 0 && fm.audio.b8Live === 1 && q[2] > 0.9 && q[6] > 0.9 && q[0] < 0.2 && q[7] < 0.2 && short.audio.b8Live === 0, 'the panel\'s meters carry eight bands after the strips, and a page with no analyser stands its bars by them', q.map(x => x.toFixed(2)).join(' ')); }
  // The desk: the sweep as it stands, the pump, the three phasers, the cloud's pitch, a break.
  const g = fresh().frame(bar(20), true, 1 / 60, { desk: { bus_sweep: 800, x_pump: 6, x_phase_echo: 1, x_cloud: 0.6, x_cloud_pitch: 1, x_break: 0.8, x_break_chop: 0.5, x_reverse: 0.4, x_beatless: 1 } });
  const g0 = fresh().frame(bar(20), true, 1 / 60, { desk: {} });
  check(g.fx.sweepNow > 0.7 && g.fx.sweepNow < 0.9 && g0.fx.sweepNow === 0 && g.dna.pump === 1 && g0.dna.pump === 0 && g.dna.chorus === 0.8 && g.dna.cloudPitch === 1 && g0.dna.cloudPitch === 0 && g.dna.brk === 0.8 && g.dna.reverse === 0.4 && g.dna.beatless === 1,
    'a hand on the sweep, the pump, a phaser, a pitched cloud, a break and a beatless line are all read from the desk', `sweep ${g.fx.sweepNow.toFixed(2)}, pump ${g.dna.pump}, chorus ${g.dna.chorus}`);
}

// ---- the genre's family, the moods (presets.js, moods.js) ----
{
  const P = await import(pathToFileURL(path.join(viz, 'presets.js'))), M = await import(pathToFileURL(path.join(viz, 'moods.js'))), L = await import(pathToFileURL(path.join(viz, 'lab.js')));
  const fam = n => P.signatureOf(n, {}, 1).family;
  const keys = new Set(L.LAB.map(x => x.k)), badM = [];
  for (const id in P.FAMILIES) { const F = P.FAMILIES[id]; for (const k in F.m) if (!keys.has(k) || !(F.m[k] > 0.1 && F.m[k] < 2)) badM.push(id + '.' + k); if (!F.schools.every(i => i >= 0 && i < 8) || !L.HAT_MODES.includes(F.hat)) badM.push(id); }
  for (const id in P.TWISTS) for (const k in P.TWISTS[id].m || {}) if (!keys.has(k)) badM.push('twist ' + id + '.' + k);
  check(badM.length === 0 && Object.keys(P.SIGNATURES).every(n => fam(n) && fam(n).name), 'every preset has a family, and a family leans only dials the Lab has, by amounts a hand could', badM.join(' '));
  check(fam('dub plate').id === 'roots' && fam('ambient dub').id === 'ambient' && fam('halftime').id === 'dubstep' && fam('techno').m.kickRing === 0.75 && fam('deep house').m.kickRing === 0.6 && fam('dubstep').m.kickRing === 1.15
    && P.signatureOf('techno', { x_beatless: 1 }, 1).family.id === 'ambient' && fam('acid warehouse').m.solarize > 1.6 && P.SIGNATURES.techno.family === undefined,
    'roots, ambient, half-time and the four to the floor each have their own ring, a beatless line is ambient, a twist is laid over its family, and the table itself is left alone');
  const lean = Object.values(M.LEAN).every(g => g.moods.every(i => i >= 0 && i < M.MOODS.length)), used = new Set(Object.values(M.LEAN).flatMap(g => g.moods));
  check(M.MOODS.length === 24 && L.PALETTES.length === 24 && M.MOODS.every((m, i) => m[0] === L.PALETTES[i] && m.length === 6) && lean && used.size === 24, 'twenty-four moods, each named in the Lab in its place, and every one leaned to by some genre', `${M.MOODS.length} moods, ${used.size} leaned to`);
}

// ---- the Lab's table (viz/lab.js): every dial rests inside its range, and a value is kept clean ----
{
  const { LAB, LAB_CHANNELS, labDefaults, labClean, labChanged, HAT_MODES, FLOW_TOPOS } = await import(pathToFileURL(path.join(viz, 'lab.js')));
  const d0 = labDefaults(), bad = LAB.filter(x => x.opts ? !x.opts.includes(x.def) : !(x.def >= x.min && x.def <= x.max) || !x.label || !x.g);
  check(bad.length === 0 && new Set(LAB.map(x => x.k)).size === LAB.length && LAB.length >= 36 && LAB_CHANNELS.length === 10, 'every dial of the Lab has a name, a group, and a resting value inside its range', `${LAB.length} dials, ${LAB_CHANNELS.length} with solo and mute` + (bad.length ? '; wrong: ' + bad.map(x => x.k).join(' ') : ''));
  check(d0.bloomKnee === 0.85 && d0.bloomAmt === 0.22 && d0.wetDiff === 0.015 && d0.wetBlend === 'dye' && d0.hatMode === 'mercury' && d0.flowTopo === 'auto' && d0.plateSharp === 1 && d0.kaleido === 0, 'its resting values are the third pass\'s: a high bloom knee, a crisp dyed wet, mercury hats (his, 2027-01-01), the topology left to the sections');
  const l = labDefaults(); l.hatGain = 2; l.chHat_s = 1; l.flowTopo = 'vortex';
  check(labClean('hatMode', 'glass') === 'glass' && labClean('hatMode', 'rain') === undefined && labClean('bloomAmt', -3) === 0 && labClean('chKick_m', 'yes') === 0 && labClean('chKick_m', 1) === 1 && labClean('chKick_x', 1) === undefined
    && JSON.stringify(labChanged(l)) === '{"hatGain":2,"flowTopo":"vortex","chHat_s":1}' && JSON.stringify(labChanged(d0)) === '{}' && HAT_MODES.length === 7 && FLOW_TOPOS.length === 7,
    'a value is held to its range or refused, and only what differs from rest is kept', JSON.stringify(labChanged(l)));
}

console.log(failed ? `${failed} failed` : 'all passed');
process.exit(failed ? 1 : 0);
