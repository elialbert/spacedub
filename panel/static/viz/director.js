// The visualizer's director: the score and a moment in, one frame's state
// out. It draws nothing and knows nothing of WebGL.
//
// The score (VISUALIZER_SPEC.md, section 11) says everything the track
// will do. Every structural number here is a pure function of the step
// the listener is at, so scrubbing to a step, joining there and playing
// through it give the same frame (section 10.3). Only three things are
// integrated from frame to frame, and all three are decoration: the
// drift's own time `t`, the smoothed meters, and the standby breath.
//
//
// Attacks are events (fs.events): every onset of the last three seconds,
// each with the second it is heard at, found from the score and the
// moment alone. A picture reads one by its AGE, so a late frame shows a
// hit as old as it is and loses none of it, and what a hit lays down is
// the integral of its tail over the frame (`tail`, below), the same at
// thirty frames a second as at a hundred and twenty. Nothing is replayed
// after a seek: a hit first seen already old is given its age and no past.
//
// Nothing is allocated in frame().

// What an exponential tail of height A and time constant tau lays down
// between the ages a and b (seconds, 0 <= a <= b).
export const tail = (A, tau, a, b) => A * tau * (Math.exp(-a / tau) - Math.exp(-b / tau));
export const KICK = 0, SNARE = 1, HAT = 2, CHORD = 3, ECHO = 4, BASS = 5;
const EV_MAX = 96, EV_KEEP = 3;
// [the score's loop, the voice, its slot in an id, its weight, whose strip says it is heard]
const SOURCES = [['kick', KICK, 0, 1, 'kick'], ['snare', SNARE, 1, 1, 'snare'], ['hat', HAT, 2, 1, 'hat'], ['stab', CHORD, 3, 1, ''], ['skank', CHORD, 4, 0.85, ''], ['organ', CHORD, 5, 0.7, '']];

const clamp = (x, a, b) => x < a ? a : x > b ? b : x;
const c01 = x => x < 0 ? 0 : x > 1 ? 1 : x;
const smooth = x => { x = c01(x); return x * x * (3 - 2 * x); };
// 0 outside [a - up, b + down), 1 inside [a, b), straight ramps between.
const gate = (s, a, b, up, down) => s < a ? (up > 0 ? c01(1 - (a - s) / up) : 0) : s < b ? 1 : (down > 0 ? c01(1 - (s - b) / down) : 0);

const VISITORS = ['melodica', 'horn', 'perc', 'sigh', 'siren', 'drone', 'voice'];
// Every strip of the desk that is music (the engines send a meter for each).
export const STRIPS = ['bass', 'growl', 'mid', 'kick', 'snare', 'hat', 'perc', 'stab', 'skank', 'organ', 'melodica', 'horn', 'siren', 'sigh', 'drone',
  'mic', 'news', 'tape', 'tdrums', 'tbass', 'tvocals', 'tother', 'echo', 'spring', 'chamber'];
const zeros = () => { const o = {}; for (const n of STRIPS) o[n] = 0; return o; };
const ones = () => { const o = {}; for (const n of STRIPS) o[n] = 1; return o; };
const OFF = { bass: 1, kick: 2, snare: 4, hat: 8, stab: 16, skank: 32, organ: 64 };
// The desk's dials that wander from track to track and inside one (lean.rs, WANDER), and where each rests.
// A world may follow them (the Optical Desk's Lab does): fs.wander has each as it stands now.
export const WANDER_KEYS = { x_kit: 0, x_squelch: 0, x_reese_move: 0, feel_crunch: 0.5, x_warm_crunch: 0, x_break_grit: 0, x_chord_fm: 0, x_gate: 0, bass_presence: 0.7, x_super: 0,
  'echo.pingpong': 0, x_space_chop: 0, x_fx_listen: 0, x_resonator: 0 };
const num = (v, z) => typeof v === 'number' && isFinite(v) ? v : z;
const lv = x => c01((20 * Math.log10(Math.max(x || 0, 1e-6)) + 54) / 54);
const follow = (was, x, k, fall) => x > was ? was + (x - was) * k : was + (x - was) * fall;
const pos = x => x - Math.floor(x);

export function createDirector() {
  const fs = {
    valid: false, playing: false, standby: 1, t: 0, dt: 0, speed: 1,
    rel: 0, stepF: 0, barF: 0, stepPhase: 0, beatPhase: 0, barPhase: 0, phrase4Phase: 0, phrase8Phase: 0,
    bpm: 120, bpmLive: 120, stepSec: 0.125, bars: 0, seed: 1,
    trackProgress: 0, thirdF: 0, dyn: 0.8, off: 0, pending: 0,
    future: {
      breakdownApproach: 0, inBreakdown: 0, breakdownFlavor: 0, buildTension: 0, preDropBreath: 0,
      dropImpact: 0, dropAge: 1e9, dropSecs: 1e9, dropW: 0, returnIn: 1e9, fakeSecs: 1e9, peak: 0, half: 0, fakeHold: 0, flip: 0, small: 0,
      washDissolve: 0, airlockVoid: 0, arrive: 0, hollow: 0,
      // The mix between tracks (the script's `mixout` and `mixin`): how far through the way out (0: not
      // in one), how much of the way in is still to come (1 at the track's first step, 0 past it), and
      // the tease: 1 over the last bars of a way out in which one voice plays the NEXT track's hook
      // (`teaseVoice`: which, or '').
      mixOut: 0, mixIn: 0, tease: 0, teaseVoice: '',
      harmonicHue: 0, keySemi: 0, chordTurn: 0, chordApproach: 0, chordIndex: 0, tension: 0, major: 0,
      // The chord of this bar: its root in semitones above the track's root (the key with it), and how wide it is.
      chordRoot: 0, chordSpan: 7,
      visitors: { melodica: 0, horn: 0, perc: 0, sigh: 0, siren: 0, drone: 0, voice: 0 },
    },
    fx: {
      echoThrow: 0, echoPan: 0, echoAge: 1e9, ghostThrow: 0, springStrike: 0, springRing: 0, runaway: 0,
      tapeBrake: 0, brakeSnap: 0, cloudFreeze: 0, sweep: 0, recede: 0, spaceChop: 0, glitchCatch: 0,
      micPresence: 0, newsPresence: 0, smear: 0, swell: 0,
      // The high-pass as it stands (`bus_sweep`: the script's sweeps, a build's, and a hand on the dial), 0..1.
      sweepNow: 0,
    },
    notes: {
      kickImpact: 0, kickAnticipate: 0, snareCrack: 0, hatShimmer: 0,
      bassPitch: 0.5, bassHold: 0, bassSlideLean: 0, chordBloom: 0,
      // The bass note sounding: semitones above the track's root (the key
      // moved with it), and the step it began at (-1: none yet).
      bassSemi: 0, bassStep: -1,
    },
    // The plan's block the listener is in (eight bars of it, as a rule):
    // which one, its chapter, which of the bass's phrases it plays, how
    // loud, and how many bars into it.
    block: { i: 0, n: 1, from: 0, len: 8, chap: 0, bass: 0, dyn: 0.8, into: 0 },
    live: {
      fresh: 0, subRms: 0, peak: 0, limiterGr: 0, density: 0.5, wetness: 0.5, tension: 0.5,
      // strip: how loud each strip is now (the meters, ten a second: they
      // breathe and no more). gate: where its fader stands and whether it
      // is cut, from the desk, at once (1 where the desk does not say).
      strip: zeros(), gate: ones(),
    },
    // The sound itself, sixty times a second, where the page can hear it
    // (`has` 1: the browser's own output through an analyser). Five bands,
    // each against its own recent loudest, so 0..1 whatever the mix; how
    // bright the middle of the sound is (`centroid`: a filter opening, a
    // lead going up; not a pitch); and how much came in new this frame
    // (`flux` of everything, `melFlux` of the middle and the presence,
    // `airFlux` of the top). With no analyser the same names are filled
    // from the score and the meters, and the fluxes are 0.
    // The tune's pitch, heard: the strongest single tone from 230 Hz to
    // 2.1 kHz. `note`: the note it is on, in semitones above the A under
    // middle C (0 to 39), and `semi` the same followed smoothly;
    // `pitch`: the same, 0..1, followed smoothly; `conf`: how far it
    // stands out of the rest (0: nothing to go by, and always 0 with no
    // analyser); `noteAge`: seconds since it last moved to another note;
    // `noteStep`: how many semitones that move was, up or down.
    // `b8`: eight bands a little under an octave and a half each, 90 Hz to 9 kHz (where a voice's formants
    // are), each against its own recent loudest: the vocoder's eight bars. Filled from the five where
    // nothing is heard.
    // `b8Live`: 1 where the eight are the sound's own (an analyser, or the panel's meters, which carry them
    // ten times a second after the strips' levels: engine/main.scd, sdBands).
    audio: { b8Live: 0, has: 0, sub: 0, low: 0, mid: 0, pres: 0, air: 0, centroid: 0.5, flux: 0, melFlux: 0, airFlux: 0, semi: 12, note: 12, pitch: 0.3, conf: 0, noteAge: 9, noteStep: 0, b8: new Float32Array(8) },
    // The attacks of the last seconds. live: in use. at: the second of the
    // track it is heard at. age: seconds since, now. a0: its age a frame
    // ago (0 where it began inside this frame; its age where it is first
    // seen old, so nothing is laid down for a past nobody saw). v: how
    // hard. step: where in the track. n, pan, src: a throw's repeat, its
    // side, and the step of the hit it repeats.
    // sub: which chord instrument (0 stab, 1 skank, 2 organ). dur: the
    // score's third number (a hat's decay, so how open it is; a chord's
    // length in steps; a bass note's). pitch: semitones above the track's
    // root, the key with it (a bass note's own; a chord's root; 0 for a drum). p: how hard by the plan alone; v is p where the
    // voice is heard, and follows the desk while the hit still rings.
    events: Array.from({ length: EV_MAX }, () => ({ live: false, id: 0, voice: 0, v: 0, p: 0, step: 0, at: 0, age: 0, a0: 0, n: 0, pan: 0, src: 0, sub: 0, dur: 0, pitch: 0, stamp: 0 })),
    // 1 on a frame that does not follow the one before (a first frame, a
    // seek, another score): a world clears what it kept.
    jump: 0,
    wander: Object.assign({}, WANDER_KEYS),
    dna: { crunch: 0.5, deep: 0.65, synth: 0.3, sparse: 0.65, metal: 0, acid: 0, reese: 0, chop: 0, cloud: 0, tunnel: 0, ring: 0, pingpong: 0, drift: 0, riser: 0, chorus: 0, echoFb: 0.55, echoTime: 0,
      // (More of the desk, 2027-01-02: the pump (0..1), the recordings played backwards, how far the cloud is
      // pitched from where it was (-1 an octave down, 1 an octave up), the break and how hard it is cut,
      // a beatless line, four to the floor, and the echo a mix is thrown into.)
      pump: 0, reverse: 0, cloudPitch: 0, brk: 0, brkChop: 0, beatless: 0, four: 0, mixEcho: 0 },
    // The riddim's swing (0 to about 0.16) and its skeleton (0 one drop, 1 rockers, 2 steppers, -1 none said).
    swing: 0, skel: -1,
  };
  let score = null, drums = null, stepBase = 0.125, knots = null, airF = 0, airE = 0, lifeE = 0;
  const hueOf = k => ((((score.root + k) * 7) % 12 + 12) % 12 / 11 - 0.5) * 56;
  const on = n => (fs.off & OFF[n]) ? 0 : 1;
  let stripIx = null, stripNames = null, lastMeters = null, meterAt = 0;
  const heard = { kick: 1, snare: 1, hat: 1, bass: 1 };
  // Hits the plan had for a voice since its strip last said anything, and
  // for how long (see live()).
  const unheard = { kick: 0, snare: 0, hat: 0 }, unheardFor = { kick: 0, snare: 0, hat: 0 };
  let bassQuiet = 0, keyNow = 0;
  // The tune's pitch as it is being heard: the note taken, and one waiting to be believed.
  let pCand = -1, pCandFor = 0, pNote = -1;
  let prevRel = null, fresh = true, stamp = 0;
  // The analyser's own numbers (made when one is first given).
  let bins = null, binsWas = null, anNode = null, anHeard = 0;
  const bandTop = [0.2, 0.2, 0.2, 0.2, 0.2], bandNow = [0, 0, 0, 0, 0], fluxTop = [0.02, 0.02, 0.02];
  // The eight bands' edges (Hz), and each one's recent loudest.
  const EDGE8 = [90, 160, 285, 507, 900, 1600, 2850, 5070, 9000], top8 = new Float32Array(8).fill(0.2), met8 = new Float32Array(8);
  let met8On = 0;

  function setScore(s) {
    score = s && s.v === 1 && s.bpm > 0 && s.bars > 0 ? s : null;
    fs.valid = !!score; fresh = true;
    if (!score) return;
    stepBase = 15 / score.bpm;
    // The engine's own map. Anything that is not strictly increasing in
    // both is left out, and the base tempo used.
    knots = null;
    const w = score.warp || [];
    if (w.length >= 2) {
      let ok = true;
      for (let i = 1; i < w.length; i++) if (!(w[i][0] > w[i - 1][0] && w[i][1] > w[i - 1][1])) ok = false;
      // And it must be this riddim's: it ends where the riddim does, and
      // takes about as long as the tempo says (an engine was once caught
      // handing over the map of the track before).
      const end = w[w.length - 1], all = score.bars * 16;
      if (end[0] !== all || Math.abs(end[1] / (all * stepBase) - 1) > 0.06) ok = false;
      if (ok) knots = w;
    }
    // The drums as played (`drums`, VISUALIZER_SPEC.md 11.1): believed
    // only whole, a place for every bar and a bar at every place.
    const D = score.drums;
    drums = D && Array.isArray(D.at) && Array.isArray(D.bars) && D.at.length === score.bars && D.at.every(i => Array.isArray(D.bars[i]) && D.bars[i].length === 3) ? D : null;
    lifeE = (score.bars - (score.airlock || 0)) * 16;
    airF = lifeE; airE = score.bars * 16;
    fs.bars = score.bars; fs.bpm = score.bpm; fs.seed = score.seed || 1;
    fs.swing = num(score.swing, 0); fs.skel = ['onedrop', 'rockers', 'steppers'].indexOf(score.skeleton);
  }

  // Seconds into the track to steps, by the engine's arithmetic: straight
  // lines between the knots, the base tempo outside them. At a knot the
  // interval that follows it.
  function stepAt(rel) {
    if (!knots) { fs.stepSec = stepBase; return rel / stepBase; }
    const last = knots[knots.length - 1];
    if (rel >= last[1]) { fs.stepSec = stepBase; return last[0] + (rel - last[1]) / stepBase; }
    if (rel <= knots[0][1]) { fs.stepSec = stepBase; return knots[0][0] + (rel - knots[0][1]) / stepBase; }
    let lo = 0, hi = knots.length - 1;
    while (hi - lo > 1) { const mid = (lo + hi) >> 1; if (knots[mid][1] > rel) hi = mid; else lo = mid; }
    const a = knots[lo], b = knots[hi], sps = (b[1] - a[1]) / (b[0] - a[0]);
    fs.stepSec = sps;
    return a[0] + (rel - a[1]) / sps;
  }

  // Steps to seconds: the same map, the other way.
  function relAt(st) {
    if (!knots) return st * stepBase;
    const last = knots[knots.length - 1];
    if (st >= last[0]) return last[1] + (st - last[0]) * stepBase;
    if (st <= knots[0][0]) return knots[0][1] + (st - knots[0][0]) * stepBase;
    let lo = 0, hi = knots.length - 1;
    while (hi - lo > 1) { const mid = (lo + hi) >> 1; if (knots[mid][0] > st) hi = mid; else lo = mid; }
    const a = knots[lo], b = knots[hi];
    return a[1] + (st - a[0]) * (b[1] - a[1]) / (b[0] - a[0]);
  }

  // What the plan says of a step, with no frame before it: the block's
  // mask, how far a breakdown has cut the band, how far the airlock has.
  function blockAt(bar) {
    const blocks = score.blocks || [];
    for (let i = 0; i < blocks.length; i++) if (bar >= blocks[i][0] && bar < blocks[i][0] + blocks[i][1]) return blocks[i];
    return blocks.length ? blocks[blocks.length - 1] : null;
  }
  function cutAt(s) {
    let c = 0;
    const builds = score.builds || [];
    for (let i = 0; i < builds.length; i++) { const b = builds[i]; if (s >= b.f && s < b.to + (b.fake || 0)) c = Math.max(c, smooth((s - b.f) / 16)); }
    return c;
  }
  function airAt(s) {
    let air = -1;
    const gs = score.gestures || [];
    for (let i = 0; i < gs.length; i++) { const g = gs[i]; if (g.t === 'airlock' && s >= g.f) air = c01((s - g.f) / ((g.e > g.f ? g.e : g.f + 1) - g.f)); }
    if (air < 0 && airE > airF && s >= airF) air = c01((s - airF) / (airE - airF));
    return air < 0 ? 0 : smooth(air / 0.3) * (1 - 0.85 * smooth((air - 0.75) / 0.25));
  }

  // A bar of the kick, the snare or the hats: as the engine plays it
  // where the score says (this third's kick, a break in place of the
  // written drums, no drums in a beatless line, what a half-time peak
  // keeps), and as written where it does not (an engine from before
  // `drums`, a fixture). Past the riddim's end, as played, there is none.
  const DRUM = { kick: 0, snare: 1, hat: 2 };
  function barOf(name, b) {
    const k = DRUM[name];
    if (drums && k !== undefined) { const row = drums.bars[drums.at[b]]; return row ? row[k] : null; }
    const pat = score.pat && score.pat[name];
    return pat && pat.length ? pat[b % pat.length] : null;
  }

  // ---- the attacks ----
  const heardOf = voice => voice === KICK ? heard.kick : voice === SNARE ? heard.snare : voice === HAT ? heard.hat : voice === BASS ? heard.bass : 1;
  function note(id, voice, os, v, rel, natural, n, pan, src, dur, pitch) {
    const E = fs.events;
    let free = -1;
    for (let i = 0; i < EV_MAX; i++) {
      const e = E[i];
      // (Whether it is heard is asked again each frame: a strip that
      // opens a tenth of a second after the hit still shows the hit.)
      if (e.live && e.id === id) { e.a0 = natural ? e.age : rel - e.at; e.age = rel - e.at; e.stamp = stamp; e.v = e.p * heardOf(voice); return; }
      if (!e.live && free < 0) free = i;
    }
    if (free < 0) return;                       // more at once than any score has had: the newest waits
    const e = E[free], at = relAt(os);
    e.live = true; e.id = id; e.voice = voice; e.step = os; e.at = at; e.age = rel - at; e.stamp = stamp;
    e.a0 = natural && at > prevRel ? 0 : e.age;
    e.n = n; e.pan = pan; e.src = src; e.sub = voice === CHORD ? (id >> 22) - 3 : 0; e.dur = dur || 0; e.pitch = pitch || 0;
    // How hard is the plan's, at the step it falls on; whether it is
    // heard is the strip's, now.
    const blk = blockAt(Math.max(0, Math.floor(os / 16)));
    const name = voice === CHORD ? (id >> 22 === 3 ? 'stab' : id >> 22 === 4 ? 'skank' : 'organ') : voice === KICK ? 'kick' : voice === SNARE ? 'snare' : voice === HAT ? 'hat' : voice === BASS ? 'bass' : '';
    const off = name && blk && (blk[5] & OFF[name]) ? 0 : 1;
    e.p = v * off * (1 - Math.max(cutAt(os) * (voice === ECHO ? 0 : 0.85), airAt(os)));
    e.v = e.p * heardOf(voice);
    if (natural && e.p > 0.3 && unheard[name] !== undefined) { if (!unheard[name]) unheardFor[name] = 0; unheard[name]++; }
  }
  // The root of the chord a bar has (semitones above the track's root).
  function rootAt(b) {
    const cb = score.chord_bars, ch = score.chords;
    if (!cb || !cb.length || !ch || !ch.length) return 0;
    const c = ch[cb[((b % cb.length) + cb.length) % cb.length] % ch.length];
    return c && c.length ? c[0] : 0;
  }
  function attacks(rel, s, natural) {
    stamp++;
    const keepStepSec = fs.stepSec, sLo = Math.max(0, stepAt(rel - EV_KEEP));
    fs.stepSec = keepStepSec;
    const P = score.pat || {}, b0 = Math.floor(sLo / 16), b1 = Math.floor(s / 16);
    if (s >= 0) for (let k = 0; k < SOURCES.length; k++) {
      const src = SOURCES[k];
      for (let b = b0; b <= b1; b++) {
        const evs = barOf(src[0], b);
        if (!evs) continue;
        for (let i = 0; i < evs.length; i++) {
          const os = b * 16 + evs[i][0];
          if (os > s || os <= sLo) continue;
          note(src[2] * 4194304 + Math.round(os * 4), src[1], os, (evs[i][1] === undefined ? 1 : evs[i][1]) * src[3], rel, natural, 0, 0, os, evs[i][2], src[1] === CHORD ? rootAt(b) + keyNow : 0);
        }
      }
    }
    // The bass's notes, each with its pitch: the phrase is the block's own.
    if (s >= 0 && P.bass && P.bass.length) for (let b = b0; b <= b1; b++) {
      const blk = blockAt(b), ph = P.bass[blk ? Math.min(blk[3], P.bass.length - 1) : 0];
      const evs = ph && ph.length ? ph[b % ph.length] : null;
      if (!evs) continue;
      for (let i = 0; i < evs.length; i++) {
        const os = b * 16 + evs[i][0];
        if (os > s || os <= sLo) continue;
        note(7 * 4194304 + Math.round(os * 4), BASS, os, evs[i][3] === undefined ? 1 : evs[i][3], rel, natural, 0, 0, os, evs[i][2], evs[i][1] + keyNow);
      }
    }
    // A throw and its repeats. The engine does not say when each repeat
    // sounds: the desk's own echo time and feedback where it gives them
    // (to the half step), and a dotted eighth apart (three steps), each
    // 0.71 of the last, where it does not. An approximation either way.
    const D = fs.dna, gap = D.echoTime > 0 ? clamp(Math.round(2 * D.echoTime / fs.stepSec) / 2, 1, 8) : 3, fb = clamp(0.3 + 0.75 * D.echoFb, 0.3, 0.93);
    const gs = score.gestures || [];
    for (let i = 0; i < gs.length; i++) {
      const g = gs[i];
      if (g.t !== 'throw' || g.f > s || g.f < sLo - 30) continue;
      for (let n = 0; n < 10; n++) {
        const os = g.f + gap * n;
        if (os > s) break;
        if (os <= sLo) continue;
        note(6 * 4194304 + Math.round(os * 4), ECHO, os, Math.pow(fb, n), rel, natural, n, fs.dna.pingpong > 0 ? (n % 2 ? 1 : -1) : 0, g.f, 0);
      }
    }
    const E = fs.events;
    for (let i = 0; i < EV_MAX; i++) if (E[i].live && E[i].stamp !== stamp) E[i].live = false;
  }

  // One voice's loop at a step: how hard the last hit still rings, and
  // how near the next is. Looks at this bar and the one before.
  let hitNext = 99;
  function hit(name, s, decay, col) {
    hitNext = 99;
    if (s < 0) return 0;
    const bar = Math.floor(s / 16);
    let env = 0;
    for (let k = -1; k <= 1; k++) {
      const b = bar + k;
      if (b < 0) continue;
      const evs = barOf(name, b);
      if (!evs) continue;
      for (let i = 0; i < evs.length; i++) {
        const age = s - (b * 16 + evs[i][0]);
        if (age >= 0) { const v = (evs[i][col] === undefined ? 1 : evs[i][col]) * Math.exp(-age / decay); if (v > env) env = v; }
        else if (-age < hitNext) hitNext = -age;
      }
    }
    return env;
  }

  function live(inp, dt) {
    const L = fs.live, d = inp && inp.desk || {}, c = inp && inp.cond || {};
    L.density = num(c.density, 0.5); L.wetness = num(c.wetness, 0.5); L.tension = num(c.tension, 0.5);
    for (const k in WANDER_KEYS) fs.wander[k] = num(d[k], WANDER_KEYS[k]);
    const D = fs.dna;
    D.crunch = num(d.feel_crunch, 0.5); D.deep = num(d.feel_deep, 0.65); D.synth = num(d.feel_synth, 0.3);
    D.sparse = num(d.feel_sparse, 0.65); D.acid = num(d.x_squelch, 0); D.reese = num(d.x_reese_move, 0);
    D.chop = num(d.x_space_chop, 0); D.cloud = num(d.x_cloud, 0); D.tunnel = num(d.x_tunnel, 0);
    D.ring = num(d.x_ring, 0); D.metal = num(d.x_resonator, 0); D.pingpong = num(d['echo.pingpong'], 0);
    D.drift = num(d.x_drift, 0);
    D.riser = Math.max(num(d.x_riser, 0), num(d.x_pitch_riser, 0));
    D.chorus = Math.max(num(d.x_chorus, 0), num(d.x_phaser, 0), 0.8 * num(d.x_phase_chords, 0), 0.8 * num(d.x_phase_echo, 0), 0.6 * num(d.x_phase_hat, 0));
    D.pump = c01(num(d.x_pump, 0) / 6); D.reverse = num(d.x_reverse, 0); D.cloudPitch = num(d.x_cloud, 0) > 0.02 ? clamp(2 * (num(d.x_cloud_pitch, 0.5) - 0.5), -1, 1) : 0;
    D.brk = num(d.x_break, 0); D.brkChop = num(d.x_break_chop, 0); D.beatless = num(d.x_beatless, 0); D.four = num(d.x_four_floor, 0); D.mixEcho = num(d.x_mix_echo, 0); D.echoFb = num(d['echo.fb'], 0.55); D.echoTime = num(d['echo.time'], 0);
    // The meters: ten a second at best, so they only ever breathe. Element
    // 3 is the limiter's gain, and unity is no reduction (board.js).
    const v = inp && inp.meters, names = inp && inp.strips;
    if (names !== stripNames) {
      stripNames = names; stripIx = {};
      if (names) for (const n of STRIPS) stripIx[n] = names.indexOf(n);
    }
    if (v && v !== lastMeters) { lastMeters = v; meterAt = 0; } else meterAt += dt;
    const fresh = v && meterAt < 0.6 ? 1 : 0;
    L.fresh = fresh;
    const k = 1 - Math.exp(-dt * 12), fall = 1 - Math.exp(-dt * 3);
    L.peak = follow(L.peak, fresh ? lv(v[0]) : 0, k, fall);
    L.subRms = follow(L.subRms, fresh ? lv(v[2]) : 0, k, fall);
    L.limiterGr = follow(L.limiterGr, fresh ? c01(Math.max(0, -20 * Math.log10(Math.max(v[3] || 1, 1e-4))) / 8) : 0, k, fall);
    for (const n of STRIPS) {
      const i = stripIx ? stripIx[n] : -1;
      L.strip[n] = follow(L.strip[n], fresh && i >= 0 && 6 + i < v.length ? lv(v[6 + i]) : 0, k, fall);
    }
    // (The panel's meters end in eight bands of the whole sound: each against its own recent loudest, as the analyser's are.)
    met8On = fresh && names && v.length >= 6 + names.length + 8 ? 1 : 0;
    if (met8On) for (let b = 0; b < 8; b++) {
      const x = lv(v[6 + names.length + b]);
      top8[b] = Math.max(0.12, x, top8[b] * Math.exp(-dt / 10));
      met8[b] = c01((x / top8[b] - 0.35) / 0.65);
    }
    // The desk's own word on each strip, at once: its cut, and where its
    // fader stands (decibels; 0 is 1, and 50 down is a tenth).
    const gk = 1 - Math.exp(-dt / 0.04);
    for (const n of STRIPS) {
      const fd = d[n + '.fader'];
      const to = d[n + '.mute'] > 0.5 ? 0 : typeof fd === 'number' && isFinite(fd) ? (fd <= -58 ? 0 : Math.min(1.35, Math.pow(10, fd / 50))) : 1;
      L.gate[n] += (to - L.gate[n]) * gk;
    }
    // Scheduled or heard. A voice loses its accents when the desk has it
    // out, or when the plan has had two hits and half a second for it and
    // its strip has said nothing of them (a hand somewhere the desk does
    // not show). Silence alone takes nothing away: a one drop's kick
    // comes every three seconds, and the first kick of a return comes
    // after a breakdown's worth of quiet (it used to be born faint). With
    // no meters, the score is believed.
    for (const n in unheard) {
      const metered = fresh && stripIx && stripIx[n] >= 0;
      if (!metered || L.strip[n] > 0.12) unheard[n] = 0; else if (unheard[n]) unheardFor[n] += dt;
      const to = (L.gate[n] > 0.03 ? 1 : 0) * (unheard[n] >= 2 && unheardFor[n] > 0.5 ? 0 : 1);
      heard[n] += (to - heard[n]) * (1 - Math.exp(-dt / (to > heard[n] ? 0.03 : 0.05)));
    }
    {
      const metered = fresh && stripIx && stripIx.bass >= 0;
      bassQuiet = !metered || L.strip.bass > 0.12 ? 0 : bassQuiet + dt;
      const to = (L.gate.bass > 0.03 ? 1 : 0) * (bassQuiet > 2.5 ? 0 : 1);
      heard.bass += (to - heard.bass) * (1 - Math.exp(-dt / (to > heard.bass ? 0.03 : 0.1)));
    }
  }

  // ---- the sound itself ----
  // Five bands (their upper edges in Hz), read from an analyser of the
  // page's own making: bytes of decibels, a bin every 23 Hz or so.
  const EDGE = [20, 85, 280, 1500, 5000, 16000];
  function hear(an, dt) {
    const A = fs.audio;
    if (an !== anNode) { anNode = an; anHeard = 0; if (an && (!bins || bins.length !== an.frequencyBinCount)) { bins = new Uint8Array(an.frequencyBinCount); binsWas = new Uint8Array(an.frequencyBinCount); } }
    let any = 0;
    if (an) {
      an.getByteFrequencyData(bins);
      const hz = an.context.sampleRate / an.fftSize, n = bins.length;
      let cw = 0, cs = 0, fAll = 0, fMel = 0, fAir = 0;
      for (let b = 0; b < 5; b++) {
        const i0 = Math.max(1, Math.round(EDGE[b] / hz)), i1 = Math.min(n, Math.max(i0 + 1, Math.round(EDGE[b + 1] / hz)));
        let sum = 0, up = 0;
        for (let i = i0; i < i1; i++) {
          const v = bins[i]; sum += v;
          const dv = v - binsWas[i]; if (dv > 0) up += dv;
          // How bright the middle is: by the log of the frequency, 150 Hz to 6 kHz.
          if (b >= 1 && b <= 3) { const w = v * v; cw += w; cs += w * Math.log2((i + 0.5) * hz); }
        }
        const lvl = sum / ((i1 - i0) * 255); up /= (i1 - i0) * 255;
        any += lvl;
        // Against its own recent loudest (which lets go over ten seconds).
        bandTop[b] = Math.max(0.12, lvl, bandTop[b] * Math.exp(-dt / 10));
        const x = c01((lvl / bandTop[b] - 0.35) / 0.65);
        bandNow[b] += (x - bandNow[b]) * (1 - Math.exp(-dt / (x > bandNow[b] ? 0.012 : 0.16)));
        fAll += up; if (b === 2 || b === 3) fMel += up; if (b === 4) fAir += up;
      }
      binsWas.set(bins);
      anHeard = any > 0.02 ? 1 : Math.max(0, anHeard - dt);
      if (anHeard > 0) {
        for (let b = 0; b < 8; b++) {
          const i0 = Math.max(1, Math.round(EDGE8[b] / hz)), i1 = Math.min(n, Math.max(i0 + 1, Math.round(EDGE8[b + 1] / hz)));
          let sum = 0;
          for (let i = i0; i < i1; i++) sum += bins[i];
          const lvl = sum / ((i1 - i0) * 255);
          top8[b] = Math.max(0.12, lvl, top8[b] * Math.exp(-dt / 10));
          const x = c01((lvl / top8[b] - 0.35) / 0.65);
          A.b8[b] += (x - A.b8[b]) * (1 - Math.exp(-dt / (x > A.b8[b] ? 0.012 : 0.12)));
        }
        A.has = 1; A.b8Live = 1; A.sub = bandNow[0]; A.low = bandNow[1]; A.mid = bandNow[2]; A.pres = bandNow[3]; A.air = bandNow[4];
        if (cw > 0) { const c = c01((cs / cw - 7.23) / 5.32); A.centroid += (c - A.centroid) * (1 - Math.exp(-dt / 0.09)); }
        const fl = [fAll / 5, fMel / 2, fAir];
        for (let k = 0; k < 3; k++) { fluxTop[k] = Math.max(0.012, fl[k], fluxTop[k] * Math.exp(-dt / 6)); fl[k] = c01(fl[k] / fluxTop[k]); }
        A.flux = fl[0]; A.melFlux = fl[1]; A.airFlux = fl[2];
        // The tune's pitch: the strongest tone from 230 Hz to 2.1 kHz (a
        // little is given to the higher ones: a lead sits over the chords),
        // placed between its two neighbours. It is believed once it has
        // stood within a semitone for three frames.
        const j0 = Math.max(2, Math.round(230 / hz)), j1 = Math.min(n - 2, Math.round(2100 / hz));
        let best = -1, bi = j0, mean = 0;
        for (let i = j0; i <= j1; i++) { const v = bins[i]; mean += v; const w = v + 6 * Math.log2(i / j0); if (w > best && v >= bins[i - 1] && v >= bins[i + 1]) { best = w; bi = i; } }
        mean /= j1 - j0 + 1;
        const pa = bins[bi - 1], pb = bins[bi], pc = bins[bi + 1], den = pa - 2 * pb + pc;
        const f0 = (bi + (den < 0 ? 0.5 * (pa - pc) / den : 0)) * hz, semi = 12 * Math.log2(Math.max(f0, 1) / 220);
        const conf = best < 0 || pb < 50 ? 0 : c01((pb - mean) / 70);
        A.conf += (conf - A.conf) * (1 - Math.exp(-dt / (conf > A.conf ? 0.05 : 0.3)));
        A.noteAge += dt;
        if (conf > 0.3) {
          if (pCand >= 0 && Math.abs(semi - pCand) < 0.8) pCandFor += dt; else { pCand = semi; pCandFor = 0; }
          if (pCandFor >= 0.032) {
            if (pNote < 0 || Math.abs(pCand - pNote) > 0.8) { A.noteStep = pNote < 0 ? 0 : pCand - pNote; A.noteAge = 0; pNote = pCand; }
            else pNote += (semi - pNote) * 0.3;
          }
        }
        if (pNote >= 0) { A.note = pNote; A.semi += (pNote - A.semi) * (1 - Math.exp(-dt / 0.045)); A.pitch = c01(A.semi / 39); }
        return;
      }
    }
    // Nothing to hear with: the same names from the score and the meters.
    const N = fs.notes, V = fs.future.visitors, S = fs.live.strip, k = 1 - Math.exp(-dt / 0.05);
    const vis = Math.max(V.melodica, V.horn, V.siren, V.voice, 0.7 * V.sigh, 0.7 * V.drone);
    A.has = 0;
    A.sub += (Math.max(0.85 * N.bassHold, fs.live.subRms) - A.sub) * k;
    A.low += (Math.max(N.kickImpact, 0.6 * N.bassHold, S.growl, S.mid) - A.low) * k;
    A.mid += (Math.max(N.chordBloom, S.stab, S.skank, S.organ, 0.6 * vis) - A.mid) * k;
    A.pres += (Math.max(0.8 * vis, 0.5 * N.snareCrack, S.melodica, S.horn, S.siren) - A.pres) * k;
    A.air += (Math.max(N.hatShimmer, S.perc) - A.air) * k;
    A.centroid += (0.35 + 0.3 * N.bassPitch + 0.25 * fs.fx.sweep - A.centroid) * k;
    A.flux = 0; A.melFlux = 0; A.airFlux = 0;
    A.b8Live = met8On;
    if (met8On) for (let b = 0; b < 8; b++) A.b8[b] += (met8[b] - A.b8[b]) * (1 - Math.exp(-dt / (met8[b] > A.b8[b] ? 0.03 : 0.12)));
    else for (let b = 0; b < 8; b++) { const x = 0.4 + 3.2 * b / 7, i = Math.min(3, Math.floor(x)), t = x - i, q0 = i === 0 ? A.sub : i === 1 ? A.low : i === 2 ? A.mid : A.pres, q1 = i === 0 ? A.low : i === 1 ? A.mid : i === 2 ? A.pres : A.air; A.b8[b] = q0 + (q1 - q0) * t; }
    // (No pitch is heard: where the chord stands is the nearest thing.)
    A.conf = 0; A.noteAge = 9; A.noteStep = 0; pNote = -1; pCand = -1;
    A.semi += (12 + ((fs.future.chordRoot % 12) + 12) % 12 - A.semi) * k; A.pitch = c01(A.semi / 39);
  }

  // rel: seconds into the track as heard now (null: no clock yet).
  // dt: real seconds since the last frame, for decoration only.
  function frame(rel, playing, dt, inp) {
    dt = clamp(dt || 0, 0, 0.05);
    const F = fs.future, X = fs.fx, N = fs.notes;
    live(inp, dt);
    const running = !!(score && playing && rel !== null && isFinite(rel));
    fs.playing = running;
    fs.standby += ((running ? 0 : 1) - fs.standby) * (1 - Math.exp(-dt / 0.9));
    if (!score || rel === null || !isFinite(rel)) {
      hear(inp && inp.analyser || null, dt);
      fs.dt = dt; fs.speed = 0.15; fs.t += dt * 0.15;
      if (prevRel !== null) { for (let i = 0; i < EV_MAX; i++) fs.events[i].live = false; prevRel = null; }
      fs.jump = 0;
      return fs;
    }
    // Does this frame follow the last? (Held, it does: nothing moves.)
    const natural = !fresh && prevRel !== null && rel >= prevRel && rel - prevRel <= 0.25;
    fs.jump = natural ? 0 : 1; fresh = false;
    if (!natural) { unheard.kick = unheard.snare = unheard.hat = 0; bassQuiet = 0; }
    fs.rel = rel;
    // A start that is still to come stays pending: nothing fires at step 0
    // until the track is there.
    fs.pending = rel < 0 ? 1 : 0;
    const s = stepAt(rel);
    fs.stepF = s; fs.barF = s / 16; fs.bpmLive = 15 / fs.stepSec;
    fs.stepPhase = pos(s); fs.beatPhase = pos(s / 4); fs.barPhase = pos(s / 16);
    fs.phrase4Phase = pos(s / 64); fs.phrase8Phase = pos(s / 128);
    fs.trackProgress = c01(s / Math.max(16, lifeE));
    const ver = inp && inp.desk && typeof inp.desk.x_versions === 'number' ? inp.desk.x_versions : 0;
    fs.thirdF = clamp(fs.trackProgress * 3 - 0.5, 0, 2) * (0.45 + 0.55 * ver);
    const bar = Math.max(0, Math.floor(s / 16));

    // ---- the plan's block ----
    let blk = null;
    const blocks = score.blocks || [];
    for (let i = 0; i < blocks.length; i++) if (bar >= blocks[i][0] && bar < blocks[i][0] + blocks[i][1]) { blk = blocks[i]; break; }
    if (!blk && blocks.length) blk = blocks[blocks.length - 1];
    fs.dyn = blk ? blk[4] : 0.8; fs.off = blk ? blk[5] : 0;
    {
      const B = fs.block;
      B.n = Math.max(1, blocks.length); B.i = blk ? blocks.indexOf(blk) : 0;
      B.from = blk ? blk[0] : 0; B.len = blk ? blk[1] : 8; B.chap = blk ? blk[2] : 0; B.bass = blk ? blk[3] : 0; B.dyn = fs.dyn; B.into = Math.max(0, s / 16 - B.from);
    }

    // ---- the builds the conductor resolved ----
    let cut = 0, app = 0, inb = 0, ten = 0, breath = 0, imp = 0, age = 1e9, peak = 0, half = 0, fake = 0, flav = 0, small = 0;
    let dropW = 0, dropAt = 0, retIn = 1e9, fakeAt = -1;
    const builds = score.builds || [];
    for (let i = 0; i < builds.length; i++) {
      const b = builds[i], ret = b.to + (b.fake || 0), gap = b.gap || 0;
      const w = b.main ? 1 : b.small ? 0.45 : 0.75;
      if (s < b.f) {
        if (b.f > 0 && b.f - s < 128) app = Math.max(app, smooth(1 - (b.f - s) / 128) * w);
      } else if (s < ret) {
        if (ret - s < retIn) retIn = ret - s, dropAt = ret;
        inb = Math.max(inb, smooth((s - b.f) / 16)); cut = inb; flav = b.fl || 0; small = b.small ? 1 : 0;
        if (s >= b.bf && b.to > b.bf) ten = Math.max(ten, Math.pow(c01((Math.min(s, b.to) - b.bf) / (b.to - b.bf)), 2.1) * (b.small ? 0.5 : 1));
        if (gap > 0 && s >= b.to - gap && s < b.to) breath = Math.max(breath, c01((s - (b.to - gap)) / Math.min(2, gap)));
        if (s >= b.to) {
          // A fakeout: a crack of the return at the nominal downbeat, and
          // the space held in reserve for the real one.
          fake = 1; fakeAt = b.to; breath = Math.max(breath, 0.8); ten = Math.max(ten, 0.9);
          imp = Math.max(imp, Math.exp(-(s - b.to) * 0.5) * 0.22);
        }
      } else {
        const a = s - ret;
        if (a < age) { age = a; dropW = w; if (retIn > 1e8) dropAt = ret; }
        if (a < 96) imp = Math.max(imp, Math.exp(-a * 0.22) * w);
        inb = Math.max(inb, c01(1 - a / 4));
        if (s < b.pe) { peak = Math.max(peak, w * (1 - 0.5 * a / Math.max(16, b.pe - ret))); if (b.half) half = 1; }
        else peak = Math.max(peak, w * 0.5 * c01(1 - (s - b.pe) / 32));
      }
    }
    F.breakdownApproach = app; F.inBreakdown = inb; F.buildTension = ten; F.preDropBreath = breath;
    // The return, by the score's own position and the engine's map of
    // time: how big the last one was and the seconds since it, whether or
    // not any frame was drawn on the way; and the seconds to the next.
    F.dropW = dropW; F.dropSecs = age < 1e8 ? rel - relAt(s - age) : 1e9;
    F.returnIn = retIn < 1e8 ? relAt(dropAt) - rel : 1e9;
    F.fakeSecs = fakeAt >= 0 ? rel - relAt(fakeAt) : 1e9;
    F.dropImpact = imp; F.dropAge = age; F.peak = peak; F.half = half; F.fakeHold = fake; F.breakdownFlavor = flav; F.small = small;

    // ---- the script ----
    let thr = 0, thrAge = 1e9, gho = 0, strike = 0, ring = 0, run = 0, brake = 0, snap = 0, frz = 0, swp = 0, rec = 0;
    let glitch = 0, mic = 0, news = 0, smear = 0, swell = 0, wash = 0, air = -1, flip = 0, arrive = 0, hollow = 0, mixOut = 0, mixIn = 0, tease = 0, teaseV = '';
    const V = F.visitors;
    for (let i = 0; i < VISITORS.length; i++) V[VISITORS[i]] = 0;
    const gs = score.gestures || [];
    for (let i = 0; i < gs.length; i++) {
      const g = gs[i], f = g.f, e = g.e > g.f ? g.e : g.f + 1;
      if (s < f - 288 || s > e + 96) continue;
      const p = c01((s - f) / (e - f));
      switch (g.t) {
        case 'throw': if (s >= f) { const a = s - f, v = s < e ? 1 : Math.exp(-(s - e) / 10); if (v > thr) thr = v; if (a < thrAge) thrAge = a; } break;
        case 'ghost': if (s >= f) gho = Math.max(gho, s < e ? 1 : Math.exp(-(s - e) / 6)); break;
        case 'strike': if (s >= f) { const ts = (s - f) * fs.stepSec; if (ts < 4) { const en = Math.exp(-ts * 3.5); if (en > strike) { strike = en; ring = Math.sin(ts * 42) * en; } } } break;
        case 'runaway': if (s >= f) run = Math.max(run, s < e ? 0.25 + 0.75 * p : Math.exp(-(s - e) / 12)); break;
        case 'brake': if (s >= f && s < e) brake = Math.max(brake, p * p); else if (s >= e) snap = Math.max(snap, Math.exp(-(s - e) * 0.6)); break;
        case 'freeze': frz = Math.max(frz, gate(s, f, e, 2, 8)); break;
        case 'sweep': case 'stripsweep': if (s >= f && s < e) swp = Math.max(swp, Math.sin(Math.PI * p) * (g.t === 'sweep' ? 1 : 0.6)); break;
        case 'recede': rec = Math.max(rec, gate(s, f, e, 16, 16) * (g.d ? clamp(Math.abs(g.d), 0.3, 1) : 1)); break;
        case 'auxcatch': case 'catchcut': glitch = Math.max(glitch, gate(s, f, e, 0, 2)); break;
        case 'mic': mic = Math.max(mic, gate(s, f, e, 8, 16)); break;
        case 'news': news = Math.max(news, gate(s, f, e, 8, 16)); break;
        case 'smear': smear = Math.max(smear, gate(s, f, e, 4, 8)); break;
        case 'swell': if (s >= f) swell = Math.max(swell, s < e ? p : Math.exp(-(s - e) / 4)); break;
        case 'wash': if (s < f) wash = Math.max(wash, 0.4 * smooth(1 - (f - s) / 256)); else wash = Math.max(wash, 0.4 + 0.6 * smooth(p)); break;
        case 'airlock': if (s >= f) air = p; break;
        case 'flip': flip = Math.max(flip, gate(s, f, e, 1, 4)); break;
        case 'arrive': if (s >= f && s < e) arrive = Math.max(arrive, 1 - p); break;
        case 'mute': if (s >= f && s < e) hollow += (g.n || 1); break;
        // The way out into the next track, and the tease in its last four bars (or its last half, where
        // it is shorter than eight: the engines' `tease_from`); and the way in from the last.
        case 'mixout': if (s >= f) { mixOut = Math.max(mixOut, 0.02 + 0.98 * p);
          if (g.v) { const tf = e - clamp(Math.floor((e - f) / 32), 1, 4) * 16; if (s >= tf - 4) { tease = Math.max(tease, smooth((s - tf + 4) / 4) * (s < e ? 1 : 0)); teaseV = g.v; } } } break;
        case 'mixin': if (s < e) mixIn = Math.max(mixIn, s < f ? 1 : 1 - p); break;
        case 'reveal':
          // (`micinst` is the voice played as an instrument: the voice's visitor.)
          { const vn = g.v === 'micinst' ? 'voice' : g.v;
            if (vn && V[vn] !== undefined) {
              const v = s < f ? 0.35 * smooth(1 - (f - s) / 32) : s < e ? 0.35 + 0.65 * smooth((s - f) / 16) : c01(1 - (s - e) / 16);
              if (v > V[vn]) V[vn] = v;
            } }
          break;
      }
    }
    // The airlock, where the script names none: the riddim's own tail.
    if (air < 0 && airE > airF && s >= airF) air = c01((s - airF) / (airE - airF));
    F.airlockVoid = air < 0 ? 0 : smooth(air / 0.3) * (1 - 0.85 * smooth((air - 0.75) / 0.25));
    if (air >= 0) wash = 1;
    F.washDissolve = wash; F.flip = flip; F.arrive = arrive; F.hollow = c01(hollow / 7);
    F.mixOut = mixOut; F.mixIn = mixIn; F.tease = tease; F.teaseVoice = teaseV;

    const d = inp && inp.desk || {};
    if (d['cloud.freeze'] > 0.5 || d.cloud_freeze_now > 0.5) frz = 1;
    if (d['echo.runaway'] > 0.5) run = Math.max(run, 0.8);
    X.echoThrow = thr; X.echoAge = thrAge; X.ghostThrow = gho; X.springStrike = strike; X.springRing = ring; X.runaway = run;
    X.tapeBrake = brake; X.brakeSnap = snap; X.cloudFreeze = frz; X.sweep = swp; X.recede = rec; X.glitchCatch = glitch;
    X.micPresence = mic; X.newsPresence = news; X.smear = smear; X.swell = swell;
    // (20 Hz is the filter open; 2 kHz is as far as anything is told apart.)
    X.sweepNow = c01(Math.log2(Math.max(20, num(d.bus_sweep, 20)) / 20) / 6.64);
    X.echoPan = fs.dna.pingpong > 0 ? Math.sin(s * Math.PI / 3) : 0;
    // The chopped space gates on the sixteenth.
    X.spaceChop = fs.dna.chop > 0 && running ? fs.dna.chop * (fs.stepPhase < 0.5 ? 1 : 0) : 0;

    // ---- harmony: the key, and the chord's turn ----
    let key = 0, nextKey = null, nextAt = 0;
    const keys = score.keys || [];
    for (let i = 0; i < keys.length; i++) {
      if (keys[i][0] <= s) key = keys[i][1];
      else { nextKey = keys[i][1]; nextAt = keys[i][0]; break; }
    }
    let hue = hueOf(key);
    if (nextKey !== null && nextAt - s < 32) hue += (hueOf(nextKey) - hue) * smooth(1 - (nextAt - s) / 32);
    F.harmonicHue = hue; F.keySemi = key; keyNow = key;
    F.major = score.mode === 'ionian' || score.mode === 'mixolydian' ? 1 : 0;
    F.tension = score.mode === 'phrygian' ? 1 : score.mode === 'dorian' ? 0.35 : 0.5;
    const cb = score.chord_bars || [];
    if (cb.length) {
      const ci = cb[bar % cb.length], prev = cb[(bar + cb.length - 1) % cb.length], next = cb[(bar + 1) % cb.length];
      F.chordIndex = ci;
      { const ch = score.chords && score.chords.length ? score.chords[ci % score.chords.length] : null; F.chordRoot = (ch && ch.length ? ch[0] : 0) + key; F.chordSpan = ch && ch.length > 1 ? ch[ch.length - 1] - ch[0] : 7; }
      const into = s - bar * 16;
      F.chordTurn = ci !== prev && bar > 0 ? Math.exp(-into / 10) : 0;
      F.chordApproach = next !== ci ? smooth((into - 12) / 4) : 0;
    }

    // ---- the notes, as a forecast ----
    const P = score.pat || {}, quiet = 1 - Math.max(cut * 0.85, F.airlockVoid, fs.pending);
    const kick = hit('kick', s, 1.1, 1) * on('kick') * quiet * heard.kick;
    N.kickAnticipate = hitNext < 0.6 ? smooth(1 - hitNext / 0.6) * on('kick') * quiet * heard.kick : 0;
    N.kickImpact = kick;
    N.snareCrack = hit('snare', s, 0.7, 1) * on('snare') * quiet * heard.snare;
    N.hatShimmer = hit('hat', s, 0.35, 1) * on('hat') * quiet * heard.hat;
    N.chordBloom = Math.max(hit('stab', s, 2.4, 1) * on('stab'), hit('skank', s, 1.2, 1) * on('skank'), hit('organ', s, 1.6, 1) * on('organ') * 0.8) * quiet;
    // The bass: the note sounding, and a lean toward one it will slide to.
    let hold = 0, pitch = N.bassPitch, lean = 0, bSemi = N.bassSemi, bStep = N.bassStep;
    const ph = P.bass && P.bass.length ? P.bass[blk ? Math.min(blk[3], P.bass.length - 1) : 0] : null;
    if (ph && ph.length && on('bass') && s >= 0) {
      let cur = null, curAt = 0, nxt = null, nxtAt = 0;
      for (let k = -1; k <= 1; k++) {
        const b = bar + k;
        if (b < 0) continue;
        const evs = ph[b % ph.length];
        if (!evs) continue;
        for (let i = 0; i < evs.length; i++) {
          const at = b * 16 + evs[i][0];
          if (at <= s) { if (!cur || at > curAt) { cur = evs[i]; curAt = at; } }
          else if (!nxt || at < nxtAt) { nxt = evs[i]; nxtAt = at; }
        }
      }
      if (cur) {
        const a = s - curAt, dur = cur[2] || 1;
        hold = (cur[3] === undefined ? 1 : cur[3]) * (a < dur ? 1 : Math.exp(-(a - dur) / 1.5)) * quiet * heard.bass;
        pitch = c01(((cur[1] + key) % 24 + 24) % 24 / 19); bSemi = cur[1] + key; bStep = curAt;
        if (nxt && nxt[4]) {
          // No sooner than the lookahead allows; late, it is only shorter.
          const secs = (nxtAt - s) * fs.stepSec;
          if (secs < 0.12) lean = Math.sign(nxt[1] - cur[1]) * (1 - secs / 0.12);
        }
      }
    }
    attacks(rel, s, natural);
    prevRel = rel;
    N.bassHold = hold; N.bassPitch += (pitch - N.bassPitch) * (1 - Math.exp(-dt * 18)); N.bassSlideLean = lean; N.bassSemi = bSemi; N.bassStep = bStep;
    hear(inp && inp.analyser || null, dt);

    // ---- decoration's own time ----
    // Slower at a slow tempo, nearly stopped under the tape brake, in the
    // breath and while the cloud is frozen; and a breath in standby.
    const tempo = clamp(fs.bpmLive / 120, 0.4, 1.5);
    const sp = tempo * (1 - 0.92 * brake) * (1 - 0.9 * breath) * (1 - 0.85 * frz) * (half ? 0.55 : 1);
    fs.speed = sp * (1 - fs.standby) + 0.15 * fs.standby;
    fs.dt = dt; fs.t += dt * fs.speed;
    return fs;
  }

  return { fs, setScore, frame, stepAt, relAt, score: () => score };
}
