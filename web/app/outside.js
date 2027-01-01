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
      const r = await fetch(url, { cache: 'no-store', signal: AbortSignal.timeout(20000) });
      return r.ok ? await r.json() : null;
    } catch (e) { return null; }
  }
  // Tell the engine the lean as it stands.
  function sendLean() {
    const p = (k, v) => SD.cmd('p', k, v);
    p('lean_density', lean.density || 0); p('lean_wetness', lean.wetness || 0); p('lean_tension', lean.tension || 0);
    p('lean_warm', lean.warm != null ? lean.warm : -1); p('lean_light', lean.light != null ? lean.light : -1);
  }
  // Eli's public daily file: two colours and three rows of numbers for
  // the lean, and a few lines of text, which are spoken. It is what a
  // browser that has been told nothing reads (his word, 2026-12-27). An
  // address saved on the Outside tab replaces it, and an empty one
  // switches it off.
  const DEFAULT_DATA = 'https://qs-storage.s3.amazonaws.com/qs-data.json';
  const urls = () => SD.LS.json('sd_outside_urls', { data: DEFAULT_DATA, home: '' });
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
  // The lines the vocoder holds now, and how many were found in all: for
  // the page to show, and nothing else.
  let ready = [], found = 0;
  // How long the second speaker took over each line (0: there was none).
  let others = [];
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
  // Where the lines come from: an address, or a name on Bluesky ("@name",
  // "bsky:name" or the address of a profile), whose public posts need no
  // login and may be read by any page.
  // An empty field is the default file (a browser that saved its lines
  // before there was a default has an empty one stored); "none" is none.
  const feedField = () => SD.LS.get('sd_headlines_url').trim() || DEFAULT_DATA;
  const feedUrl = () => /^none$/i.test(feedField()) ? '' : feedField();
  function sourceUrl(feed) {
    const m = feed.match(/^(?:@|bsky:|https?:\/\/bsky\.app\/profile\/)([A-Za-z0-9.:-]+)\/?$/);
    return m ? 'https://public.api.bsky.app/xrpc/app.bsky.feed.getAuthorFeed?filter=posts_no_replies&limit=30&actor=' + encodeURIComponent(m[1]) : feed;
  }
  // Prose as phrases short enough to say: sentences, and a long one in
  // pieces of a dozen words. Addresses are not read out.
  function phrases(text) {
    const out = [];
    for (const sent of String(text).replace(/https?:\/\/\S+/g, ' ').match(/[^.!?\n]+[.!?]*/g) || []) {
      const w = sent.trim().split(/\s+/).filter(Boolean);
      let i = 0;
      while (i < w.length) { const n = w.length - i <= 16 ? w.length - i : 12; out.push(w.slice(i, i + n).join(' ')); i += n; }
    }
    return out;
  }
  // The lines in whatever an address answered with: posts (Bluesky's
  // JSON), every piece of prose in any other JSON, the titles of a feed
  // (RSS or Atom), or plain text, one line each.
  function linesFrom(body) {
    const t = String(body).trim();
    if (t[0] === '{' || t[0] === '[') {
      let j;
      try { j = JSON.parse(t); } catch (e) { return []; }
      const found = [];
      if (j && Array.isArray(j.feed)) {
        for (const f of j.feed) { const x = f && f.post && f.post.record && f.post.record.text; if (typeof x === 'string') found.push(x); }
      } else {
        const walk = (x, depth) => {
          if (found.length >= 200 || depth > 6) return;
          if (typeof x === 'string') { if (!/^https?:\/\//.test(x) && x.trim().split(/\s+/).length >= 3) found.push(x); }
          else if (Array.isArray(x)) x.forEach(v => walk(v, depth + 1));
          else if (x && typeof x === 'object') Object.values(x).forEach(v => walk(v, depth + 1));
        };
        walk(j, 0);
      }
      return found.flatMap(phrases);
    }
    if (t[0] === '<') {
      try {
        const doc = new DOMParser().parseFromString(t, 'text/xml');
        return [...doc.querySelectorAll('item > title, entry > title')].map(e => e.textContent || '');
      } catch (e) { return []; }
    }
    return t.split('\n');
  }
  // (Asked for while it was busy, it did nothing: lines saved in the
  // first seconds after the page loaded were not spoken. It goes round
  // once more when it is done.)
  let again = false;
  async function speak() {
    if (speaking) { again = true; return; }
    speaking = true;
    try {
      // What was typed, and what the address has.
      let raw = SD.LS.get('sd_headlines').split('\n');
      const feed = feedUrl();
      if (feed) {
        try { const r = await fetch(sourceUrl(feed), { cache: 'no-store', signal: AbortSignal.timeout(20000) }); if (r.ok) raw = raw.concat(linesFrom(await r.text())); } catch (e) {}
      }
      let lines = [...new Set(raw.map(tidyLine).filter(t => t.length >= 8))];
      found = lines.length;
      if (!lines.length) { ready = []; others = []; SD.setClips('news', []); newsNote = ''; return; }
      if (!(await loadSpeech())) { newsNote = 'This build has no speech synthesizer (web/build-web.sh fetches one when it can).'; return; }
      // A different handful each time.
      for (let i = lines.length - 1; i > 0; i--) { const j = Math.floor(Math.random() * (i + 1)); [lines[i], lines[j]] = [lines[j], lines[i]]; }
      const ctx = SD.context(), clips = [], alt = [], said = [];
      // The same line by another speaker, for "Other speakers": higher or
      // lower, faster or slower, and another of the synthesizer's voices
      // where it has them.
      const hows = [
        { pitch: 68, speed: 165, variant: 'f2' }, { pitch: 18, speed: 135, variant: 'm3' },
        { pitch: 58, speed: 140, variant: 'f4' }, { pitch: 28, speed: 172, variant: 'm6' },
      ];
      const say = async opts => {
        const wav = meSpeak.speak(opts.line, Object.assign({ rawdata: 'array', wordgap: 1 }, opts.how));
        const buf = await ctx.decodeAudioData(new Uint8Array(wav).buffer);
        return buf.duration > 0.3 ? { data: buf.getChannelData(0).slice(), sr: buf.sampleRate } : null;
      };
      for (const line of lines.slice(0, LINES)) {
        try {
          const one = await say({ line, how: { speed: 150, pitch: 40 } });
          if (!one) continue;
          const o = hows[clips.length % hows.length];
          let two = null;
          try { two = await say({ line, how: o }); } catch (e) {}
          if (!two) { try { two = await say({ line, how: { speed: o.speed, pitch: o.pitch } }); } catch (e) {} }
          clips.push(one); alt.push(two || one); said.push(line);
        } catch (e) {}
      }
      SD.setClips('news', clips, alt);
      others = alt.map((c, i) => c === clips[i] ? 0 : c.data.length / c.sr);
      ready = said;
      newsNote = '';
    } finally { speaking = false; onchange(); if (again) { again = false; speak(); } }
  }
  function setLines(text, feed) {
    SD.LS.set('sd_headlines', text);
    SD.LS.set('sd_headlines_url', feed.trim());
    speak();
  }

  function start() {
    leanTick();
    setInterval(leanTick, 30e3);
    if (SD.LS.get('sd_headlines') || feedUrl()) speak();
    setInterval(() => { if (feedUrl()) speak(); }, 3600e3);
  }

  return {
    start, setUrls, urls, setLines, speak,
    leanNote: () => leanNote, newsNote: () => newsNote,
    lines: () => SD.LS.get('sd_headlines'), feed: feedField,
    ready: () => ready.slice(), found: () => found, others: () => others.slice(),
    onchange(f) { onchange = f; },
    // For the tests.
    _: { colourLean, seriesPlace, workOut, dayNumber, tidyLine, phrases, linesFrom, sourceUrl },
  };
})();
