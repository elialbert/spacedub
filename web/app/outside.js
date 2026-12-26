// What comes into the machine from outside the clock: the lean from a
// website's numbers, and headlines spoken through the vocoder. A port of
// the rest of panel/outside.py. See "Outside inputs" in spec.md.
//
// Three rules hold, as they did there:
// - The machine plays the same with the network down. Every failure here
//   ends in "no lean" or "no headlines", never in an error.
// - Nothing private goes into the repo or leaves this browser. Where to
//   fetch from, and the lines to speak, are kept in localStorage.
// - The text of a headline is never logged, and is handed to nothing but
//   the speech synthesizer.

window.SDOut = (() => {
  const clamp = (x, lo, hi) => Math.max(lo, Math.min(hi, x));
  const isNum = v => typeof v === 'number' && isFinite(v);
  let onchange = () => {};

  // ---- the lean -------------------------------------------------------------
  let lean = {}, leanNote = '', leanLast = 0, home = null;

  // The engine's day: local, turning over at 4:00.
  function dayNumber(t = Date.now()) {
    const d = new Date(t - 4 * 3600e3);
    return Math.floor(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()) / 86400e3);
  }
  function hsv(r, g, b) {
    const mx = Math.max(r, g, b), mn = Math.min(r, g, b), d = mx - mn;
    let h = 0;
    if (d > 0) {
      if (mx === r) h = ((g - b) / d) % 6; else if (mx === g) h = (b - r) / d + 2; else h = (r - g) / d + 4;
      h /= 6; if (h < 0) h += 1;
    }
    return [h, mx === 0 ? 0 : d / mx, mx];
  }
  // Two hex colours as [warm, light], each 0 to 1. Orange is warmest and
  // its opposite coldest; a grey is neither.
  function colourLean(main, comp) {
    const out = [];
    for (const hex of [main, comp]) {
      if (!/^[0-9a-fA-F]{6}$/.test(String(hex || ''))) return null;
      const [r, g, b] = [0, 2, 4].map(i => parseInt(hex.slice(i, i + 2), 16) / 255);
      const [h, s] = hsv(r, g, b);
      out.push([0.5 + 0.5 * Math.cos((h - 30 / 360) * 2 * Math.PI) * s, 0.299 * r + 0.587 * g + 0.114 * b]);
    }
    const warm = 0.7 * out[0][0] + 0.3 * out[1][0], light = 0.7 * out[0][1] + 0.3 * out[1][1];
    return [Math.round(clamp(warm, 0, 1) * 20) / 20, Math.round(clamp(light, 0, 1) * 20) / 20];
  }
  // Where the latest reading sits in its own last hundred days, 0 to 1.
  // A blank is no reading, never a zero.
  function seriesPlace(values) {
    if (!Array.isArray(values)) return null;
    const nums = values.filter(isNum), recent = values.slice(-3).filter(isNum);
    if (!recent.length || nums.length < 10 || Math.max(...nums) <= Math.min(...nums)) return null;
    return clamp((recent[recent.length - 1] - Math.min(...nums)) / (Math.max(...nums) - Math.min(...nums)), 0, 1);
  }
  // The lean from today's latched daily data and the hourly object. Every
  // part is optional.
  function workOut(state, home) {
    let d = 0, w = 0, t = 0;
    const out = {}, day = state.daily || {};
    if (day.day === dayNumber()) {
      if (day.warm != null) { out.warm = day.warm; out.light = day.light; }
      // Moved more: more tension. Practised more: wetter. Better rested:
      // more of the band. All three are guesses for Eli's ears to correct.
      for (const [key, name] of [['ex', 't'], ['med', 'w'], ['f', 'd']]) {
        const z = day[key];
        if (z != null) { const push = (z - 0.5) * 0.12; if (name === 'd') d += push; if (name === 'w') w += push; if (name === 't') t += push; }
      }
    }
    if (home && typeof home === 'object') {
      const age = (Date.now() - Date.parse(String(home.generated_at))) / 1000;
      if (age < 3 * 3600) {
        const hours = (((home.solar || {}).hours) || []).filter(isNum);
        if (hours.length >= 2) {
          const made = Math.max(0, hours[hours.length - 1] - hours[hours.length - 2]);  // the counter is cumulative
          const ref = Math.max(0.2, (state.solar_ref || 0) * 0.98, made);
          state.solar_ref = ref;
          const sun = clamp(made / ref, 0, 1);
          out.sun = Math.round(sun * 100) / 100;
          // Sun out: more of the band, and drier.
          d += (sun - 0.25) * 0.12; w -= (sun - 0.25) * 0.10;
        }
        const quotas = Object.values(home.ai || {}).filter(isNum);
        if (quotas.length) {
          const used = clamp(quotas.reduce((a, b) => a + b, 0) / quotas.length / 100, 0, 1);
          out.used = Math.round(used * 100) / 100;
          t += (used - 0.3) * 0.10;
        }
      }
    }
    const q = x => Math.round(clamp(x, -0.2, 0.2) / 0.02) * 0.02;
    return Object.assign(out, { density: q(d), wetness: q(w), tension: q(t) });
  }
  async function fetchJson(url) {
    try {
      const r = await fetch(url, { cache: 'no-store' });
      return r.ok ? await r.json() : null;
    } catch (e) { return null; }
  }
  // Tell the engine the lean as it stands.
  function sendLean() {
    const p = (k, v) => SD.cmd('p', k, v);
    p('lean_density', lean.density || 0); p('lean_wetness', lean.wetness || 0); p('lean_tension', lean.tension || 0);
    p('lean_warm', lean.warm != null ? lean.warm : -1); p('lean_light', lean.light != null ? lean.light : -1);
  }
  const urls = () => SD.LS.json('sd_outside_urls', {});
  // Fetch at most hourly; tell the engine every half minute.
  async function leanTick() {
    const u = urls();
    if (!u.data && !u.home) {
      if (Object.keys(lean).length) { lean = {}; sendLean(); }
      leanNote = '';
      SD.st.outside.lean = lean; onchange();
      return;
    }
    const state = SD.LS.json('sd_lean', {});
    const stale = (state.daily || {}).day !== dayNumber();
    if (Date.now() - leanLast >= (stale && u.data ? 300e3 : 3600e3)) {
      leanLast = Date.now();
      let failed = false;
      // The daily object changes late in the evening. Take it once per
      // engine day, so that a day keeps its keys.
      if (u.data && stale) {
        const data = await fetchJson(u.data);
        if (data && typeof data === 'object') {
          const col = colourLean(data.main, data.comp1), series = data.data && typeof data.data === 'object' ? data.data : {};
          state.daily = { day: dayNumber(), warm: col ? col[0] : null, light: col ? col[1] : null,
            ex: seriesPlace(series.ex), med: seriesPlace(series.med), f: seriesPlace(series.f) };
        } else failed = true;
      }
      if (u.home) {
        home = await fetchJson(u.home);
        if (home === null) { failed = true; leanLast = Date.now() - 3300e3; }
      }
      leanNote = failed ? 'Could not fetch (the address must allow this page to read it: see web/README.md). The clock alone decides until it can.' : '';
      lean = workOut(state, home);
      SD.LS.set('sd_lean', JSON.stringify(state));
    } else if (stale && lean.warm != null) {
      // Past 4:00 with yesterday's keys: let go until the next fetch.
      delete lean.warm; delete lean.light;
    }
    SD.st.outside.lean = lean;
    sendLean();
    onchange();
  }
  function setUrls(data, home_) {
    SD.LS.set('sd_outside_urls', JSON.stringify({ data: data.trim(), home: home_.trim() }));
    leanLast = 0;
    leanTick();
  }

  // ---- headlines -------------------------------------------------------------
  // Lines typed or pasted on the Outside tab, or fetched as plain text,
  // one to a line. They are spoken by a small synthesizer that runs in the
  // page (meSpeak, if the build brought it), and only their loudness in
  // eighteen bands is ever heard: the chord does the talking.
  const LINES = 8;
  let speech = null, newsNote = '', speaking = false;
  function loadSpeech() {
    if (speech) return speech;
    speech = new Promise(ok => {
      const s = document.createElement('script');
      s.src = 'vendor/mespeak/mespeak.js';
      s.onload = async () => {
        try {
          const [cfg, voice] = await Promise.all([fetch('vendor/mespeak/mespeak_config.json').then(r => r.json()), fetch('vendor/mespeak/voices/en/en.json').then(r => r.json())]);
          meSpeak.loadConfig(cfg); meSpeak.loadVoice(voice);
          ok(true);
        } catch (e) { ok(false); }
      };
      s.onerror = () => ok(false);
      document.head.appendChild(s);
    });
    return speech;
  }
  // Titles as they are spoken: no asides, no symbols, sixteen words.
  function tidyLine(t) {
    t = String(t).replace(/\s*[\(\[][^\)\]]*[\)\]]\s*/g, ' ').replace(/[^\w\s'’,.:;!?&-]/g, ' ');
    return t.split(/\s+/).filter(Boolean).slice(0, 16).join(' ').replace(/^[ \-:;,]+|[ \-:;,]+$/g, '');
  }
  async function speak() {
    if (speaking) return;
    speaking = true;
    try {
      let text = SD.LS.get('sd_headlines');
      const feed = SD.LS.get('sd_headlines_url');
      if (feed) {
        try { const r = await fetch(feed, { cache: 'no-store' }); if (r.ok) text = await r.text(); } catch (e) {}
      }
      let lines = text.split('\n').map(tidyLine).filter(t => t.length >= 8);
      if (!lines.length) { SD.setClips('news', []); newsNote = ''; return; }
      if (!(await loadSpeech())) { newsNote = 'This build has no speech synthesizer (web/build-web.sh fetches one when it can).'; return; }
      // A different handful each time.
      for (let i = lines.length - 1; i > 0; i--) { const j = Math.floor(Math.random() * (i + 1)); [lines[i], lines[j]] = [lines[j], lines[i]]; }
      const ctx = SD.context(), clips = [];
      for (const line of lines.slice(0, LINES)) {
        try {
          // A WAV file as a list of bytes.
          const wav = meSpeak.speak(line, { rawdata: 'array', speed: 150, pitch: 40, wordgap: 1 });
          const buf = await ctx.decodeAudioData(new Uint8Array(wav).buffer);
          if (buf.duration > 0.3) clips.push({ data: buf.getChannelData(0).slice(), sr: buf.sampleRate });
        } catch (e) {}
      }
      SD.setClips('news', clips);
      newsNote = '';
    } finally { speaking = false; onchange(); }
  }
  function setLines(text, feed) {
    SD.LS.set('sd_headlines', text);
    SD.LS.set('sd_headlines_url', feed.trim());
    speak();
  }

  function start() {
    leanTick();
    setInterval(leanTick, 30e3);
    if (SD.LS.get('sd_headlines') || SD.LS.get('sd_headlines_url')) speak();
    setInterval(() => { if (SD.LS.get('sd_headlines_url')) speak(); }, 3600e3);
  }

  return {
    start, setUrls, urls, setLines, speak,
    leanNote: () => leanNote, newsNote: () => newsNote,
    lines: () => SD.LS.get('sd_headlines'), feed: () => SD.LS.get('sd_headlines_url'),
    onchange(f) { onchange = f; },
    // For the tests.
    _: { colourLean, seriesPlace, workOut, dayNumber, tidyLine },
  };
})();
