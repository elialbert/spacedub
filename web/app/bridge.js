// The bridge: what the panel's server (panel/server.py) was, in the page.
//
// The page still speaks the panel's protocol: it calls SD.send({cmd: ...})
// and is handed messages {t: 'state' | 'desk' | 'band' | 'cond' | 'tape' |
// 'preset' | 'station' | 'meter' | 'marked' | 'saved'}. Here those go to
// and from the controller (a Web Worker) and the sound engine (an
// AudioWorklet), and what the server kept in files is kept in this
// browser: dials and presets in localStorage, marks and recordings in
// IndexedDB.
//
// Every browser tab is its own engine. Two that are on the same dials
// play the same broadcast, because the music is a function of the time.

window.SD = (() => {
  const LS = {
    get(k, d = '') { try { const v = localStorage.getItem(k); return v === null ? d : v; } catch (e) { return d; } },
    set(k, v) { try { localStorage.setItem(k, v); } catch (e) {} },
    json(k, d) { try { return JSON.parse(localStorage.getItem(k)) ?? d; } catch (e) { return d; } },
  };

  let ctx = null, node = null, gain = null, worker = null, bundle = { presets: {}, desk_yaml: '', commit: '' };
  let handler = () => {}, riddim = {}, booted = false, bootError = '';
  let keepEl = null, keepDest = null;
  const pendingMarks = {};
  const listeners = {};

  // The page's picture of the machine, as the server's snapshot() was.
  const st = {
    t: 'state', engine: {}, engine_alive: false, desk: {}, spec: {}, strips: [],
    tape: { files: 0, playing: 0, pos: 0, dur: 0 }, band: {}, cond: {},
    preset: { name: '', dirty: false }, presets: [], custom: [],
    station: { on: false, day: '', night: '', mix: 0, period: 86400 },
    outside: { mic: 0, news: 0, lean: {} },
    audio: { state: 'off', sr: 0, latency: 0, error: '' },
    others: [], yielding: false,
  };
  const emit = m => { try { handler(m); } catch (e) { console.error(e); } };
  const emitState = () => emit(Object.assign({}, st));
  const fire = (name, arg) => (listeners[name] || []).forEach(f => f(arg));

  // ---- storage: IndexedDB, for what is too big for localStorage ---------
  let dbp = null;
  function db() {
    if (!dbp) dbp = new Promise((ok, no) => {
      const r = indexedDB.open('spacedub_db', 1);
      r.onupgradeneeded = () => {
        r.result.createObjectStore('recordings', { keyPath: 'id' });
        r.result.createObjectStore('marks', { keyPath: 'id' });
      };
      r.onsuccess = () => ok(r.result);
      r.onerror = () => no(r.error);
    });
    return dbp;
  }
  const idb = {
    async all(store) {
      const d = await db();
      return new Promise((ok, no) => { const r = d.transaction(store).objectStore(store).getAll(); r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
    },
    async put(store, v) {
      const d = await db();
      return new Promise((ok, no) => { const t = d.transaction(store, 'readwrite'); t.objectStore(store).put(v); t.oncomplete = ok; t.onerror = () => no(t.error); t.onabort = () => no(t.error || new Error('aborted')); });
    },
    async del(store, id) {
      const d = await db();
      return new Promise((ok, no) => { const t = d.transaction(store, 'readwrite'); t.objectStore(store).delete(id); t.oncomplete = ok; t.onerror = () => no(t.error); t.onabort = () => no(t.error || new Error('aborted')); });
    },
  };

  // ---- the configuration the controller starts from ----------------------
  function configText(sr) {
    const custom = LS.json('sd_presets', {}), gone = LS.json('sd_presets_deleted', []);
    let cfg = `sr\t${sr}\ntz\t${-new Date().getTimezoneOffset() * 60}\nseed\t${Math.floor(Math.random() * 2 ** 31)}\n`;
    cfg += `preset_name\t${LS.get('sd_preset_name', 'e1')}\n`;
    const stn = LS.get('sd_station').split('\n');
    if (stn.length >= 3) cfg += `station\t${stn[0]}\t${stn[1]}\t${stn[2]}\t${stn[3] || 86400}\n`;
    cfg += '@desk_yaml\n' + (LS.get('sd_desk_yaml') || bundle.desk_yaml) + '\n';
    cfg += '@last\n' + LS.get('sd_desk_last') + '\n';
    for (const [name, text] of Object.entries(bundle.presets)) {
      if (!gone.includes(name) && !(name in custom)) cfg += `@preset\t${name}\t0\n${text}\n`;
    }
    for (const [name, text] of Object.entries(custom)) cfg += `@preset\t${name}\t1\n${text}\n`;
    return cfg;
  }

  // What the engine wrote to files, this keeps in the browser.
  function persist(k, v) {
    if (k === 'desk_last') LS.set('sd_desk_last', v || '');
    else if (k === 'preset_name') LS.set('sd_preset_name', v || '');
    else if (k === 'station') LS.set('sd_station', v || '');
    else if (k === 'desk_yaml') LS.set('sd_desk_yaml', v || '');
    else if (k.startsWith('preset:')) {
      const name = k.slice(7), custom = LS.json('sd_presets', {});
      let gone = LS.json('sd_presets_deleted', []);
      if (v === null) {
        delete custom[name];
        // A preset that came with the page stays deleted.
        if (name in bundle.presets && !gone.includes(name)) gone.push(name);
      } else {
        custom[name] = v;
        gone = gone.filter(n => n !== name);
      }
      LS.set('sd_presets', JSON.stringify(custom));
      LS.set('sd_presets_deleted', JSON.stringify(gone));
    }
  }

  // ---- messages from the controller and the engine -----------------------
  function fromWorker(d) {
    if (d.ready) { booted = true; st.engine_alive = true; fire('ready'); return; }
    for (const line of d.msgs || []) {
      let m;
      try { m = JSON.parse(line); } catch (e) { continue; }
      switch (m.t) {
        case 'spec': st.strips = m.strips; st.spec = m.spec; st.kinds = m.kinds || {}; st.desk = m.desk; st.engine_alive = true; emitState(); break;
        case 'desk': Object.assign(st.desk, m.p); emit(m); break;
        case 'band': st.band = m.band; emit(m); mediaSession(); break;
        case 'cond': st.cond = m.cond; emit(m); break;
        case 'now': st.now = m.now; emit(m); break;
        case 'tape': st.tape = m.tape; emit(m); break;
        case 'station': st.station = m.station; emit(m); break;
        case 'preset': st.preset = m.preset; st.presets = m.presets; st.custom = m.custom; emit(m); break;
        case 'engine': st.engine = m.engine; emitState(); break;
        case 'riddim': riddim = m.riddim; break;
        case 'persist': persist(m.k, m.v); break;
        case 'saved': emit(m); break;
        case 'changes': emit(m); fire('changes', m); break;
        case 'viz_clock': onVizClock(m); break;
        case 'viz_score': fire('viz_score', m.score); break;
      }
    }
  }
  function fromNode(m) {
    if (m.t === 'meter') { emit(m); fire('meter', m.v); }
    else if (m.t === 'ring') finishMark(m);
    else if (m.t === 'viz_frame') vizOff = m.engine - m.context;
  }

  // ---- the visualizer's clock (VISUALIZER_SPEC.md, section 11) -------------
  // The controller says, about four times a second, how many seconds into
  // the riddim the engine's output was at one of the engine's frames. The
  // engine says which of the context's frames its own are. vizNow() puts
  // the two together with where the context says its output is now.
  let vizClock = null, vizAt = 0, vizOff = null, ctSeen = -1, ctAt = 0;
  function onVizClock(m) {
    // (With the sound suspended and the band playing the engine stands
    // still and says the same again: the first saying is kept, so that
    // the picture can go on from it without starting over each time.)
    const c = vizClock;
    if (!(c && c.frame === m.frame && c.rel === m.rel && c.rev === m.rev && c.playing === m.playing && c.s === m.s)) {
      vizClock = m;
      vizAt = performance.now();
    }
    fire('viz_clock', m);
  }
  // What is at the output now: {rel, playing, rev, s}, or null before the
  // first clock. It starts no sound.
  function vizNow() {
    const c = vizClock;
    if (!c) return null;
    const now = performance.now();
    let rel = c.rel;
    if (ctx && ctx.state === 'running' && vizOff !== null) {
      // The context's time at the output. Its own answer where it has
      // one (that has the latency in it already); otherwise its clock
      // less the latency it reports, carried between the clock's steps.
      let t = null;
      if (ctx.getOutputTimestamp) {
        const ts = ctx.getOutputTimestamp();
        if (ts && ts.performanceTime > 0 && ts.contextTime > 0) t = ts.contextTime + (now - ts.performanceTime) / 1000;
      }
      if (t === null) {
        const ct = ctx.currentTime;
        if (ct !== ctSeen) { ctSeen = ct; ctAt = now; }
        t = ct + Math.min(0.1, (now - ctAt) / 1000) - (ctx.outputLatency || ctx.baseLatency || 0);
      }
      rel += (t * ctx.sampleRate + vizOff - c.frame) / ctx.sampleRate;
    } else if (c.playing) {
      // No sound is going out (suspended, or not yet started): the
      // picture goes on by the page's clock from when the sample came.
      rel += (now - vizAt) / 1000;
    }
    return { rel, playing: c.playing, rev: c.rev, s: c.s };
  }
  // Ask for the score: it comes back as SD.on('viz_score', score).
  const vizGet = () => cmd('viz_get');

  const cmd = (...a) => worker && worker.postMessage({ t: 'cmd', line: a.join('\t') });

  // ---- the sound ----------------------------------------------------------
  function audioState() {
    st.audio.state = ctx ? ctx.state : 'off';
    st.audio.sr = ctx ? ctx.sampleRate : 0;
    st.audio.latency = ctx ? (ctx.outputLatency || ctx.baseLatency || 0) : 0;
    emitState();
  }
  let wasRunning = false;
  function onAudioState() {
    const running = ctx.state === 'running';
    // Back after a pause (a call, the microphone, a sleeping tab): the
    // broadcast has moved on, and so does the band.
    if (running && !wasRunning && worker) worker.postMessage({ t: 'resync' });
    // The media player may have been paused with it (a call, headphones
    // pulled out): the sound goes out through it, so it must play again.
    if (running && keepEl && keepEl.srcObject && keepEl.paused) keepEl.play().catch(() => {});
    wasRunning = running;
    audioState();
  }
  // A browser plays nothing until the page has been touched: every button
  // that starts sound comes through here.
  async function resume() {
    if (!ctx) return;
    if (ctx.state !== 'running') {
      try { await ctx.resume(); } catch (e) {}
    }
    if (keepEl && keepEl.paused) keepEl.play().catch(() => {});
    onAudioState();
  }
  const volume = () => Math.max(0, Math.min(1, parseFloat(LS.get('sd_volume', '1')) || 0));
  function setVolume(v) {
    v = Math.max(0, Math.min(1, v));
    LS.set('sd_volume', String(v));
    // Never above unity: the limiter's ceiling is the loudest it gets.
    if (gain) gain.gain.setTargetAtTime(v, ctx.currentTime, 0.03);
  }

  // Playing through an <audio> element instead of straight out: that
  // keeps the sound going with the screen locked or the page behind
  // another app (Eli's iPhone, 2026-12-27, from the home screen). On
  // unless it has been switched off in this browser.
  const keepAliveOn = () => LS.get('sd_keepalive', '1') === '1';
  function keepAlive(on) {
    LS.set('sd_keepalive', on ? '1' : '0');
    if (!ctx || !gain) return;
    try { gain.disconnect(); } catch (e) {}
    if (on && ctx.createMediaStreamDestination) {
      // A new one each time: switching this off and on again is then a
      // fresh way out for the sound, without loading the page again.
      keepDest = ctx.createMediaStreamDestination();
      gain.connect(keepDest);
      if (!keepEl) { keepEl = new Audio(); keepEl.setAttribute('playsinline', ''); }
      keepEl.srcObject = keepDest.stream;
      if (ctx.state === 'running') keepEl.play().catch(() => {});
    } else {
      if (keepEl) { keepEl.pause(); keepEl.srcObject = null; }
      gain.connect(ctx.destination);
    }
    // disconnect() dropped the board's analyser too.
    if (tap) gain.connect(tap);
    if (vtap && vtapOn) gain.connect(vtap);
  }
  function mediaSession() {
    if (!('mediaSession' in navigator) || !window.MediaMetadata) return;
    const b = st.band || {};
    try {
      navigator.mediaSession.metadata = new MediaMetadata({ title: b.name || 'spacedub', artist: 'spacedub', album: b.playing ? 'the broadcast' : 'stopped' });
      navigator.mediaSession.setActionHandler('play', () => { resume(); cmd('show', 'start'); });
      navigator.mediaSession.setActionHandler('pause', () => cmd('show', 'stop'));
    } catch (e) {}
  }

  async function boot() {
    try {
      const AC = window.AudioContext || window.webkitAudioContext;
      if (!AC || !window.AudioWorkletNode || !window.WebAssembly) throw new Error('This browser has no AudioWorklet or no WebAssembly: spacedub cannot run in it.');
      const [wasm, b] = await Promise.all([
        fetch('spacedub.wasm').then(r => { if (!r.ok) throw new Error('spacedub.wasm is missing: run web/build-web.sh'); return r.arrayBuffer(); }),
        fetch('bundle.json').then(r => r.json()),
      ]);
      bundle = b;
      const hint = LS.get('sd_latency', 'interactive');
      // 48 kHz is the rate the engine was tuned at. A browser that will
      // not give it gets its own: every filter follows the rate.
      try { ctx = new AC({ sampleRate: 48000, latencyHint: hint }); } catch (e) { ctx = new AC({ latencyHint: hint }); }
      await ctx.audioWorklet.addModule('worklet.js');
      node = new AudioWorkletNode(ctx, 'spacedub', {
        numberOfInputs: 0, numberOfOutputs: 1, outputChannelCount: [2],
        processorOptions: { wasm, seed: Math.floor(Math.random() * 2 ** 31) },
      });
      node.onprocessorerror = () => { st.audio.error = 'The sound engine stopped with an error. Reload the page.'; st.engine_alive = false; emitState(); };
      node.port.onmessage = e => fromNode(e.data);
      gain = ctx.createGain();
      gain.gain.value = volume();
      node.connect(gain);
      gain.connect(ctx.destination);
      if (keepAliveOn()) keepAlive(true);
      const ch = new MessageChannel();
      node.port.postMessage({ t: 'port', port: ch.port1 }, [ch.port1]);
      worker = new Worker('controller.worker.js');
      worker.onmessage = e => fromWorker(e.data);
      worker.onerror = e => { st.audio.error = 'The controller stopped with an error: ' + (e.message || '') + '. Reload the page.'; st.engine_alive = false; emitState(); };
      worker.postMessage({ t: 'init', wasm, cfg: configText(ctx.sampleRate), port: ch.port2 }, [ch.port2]);
      ctx.onstatechange = onAudioState;
      wasRunning = ctx.state === 'running';
      audioState();
      // iOS suspends the sound when the page is hidden and may not give
      // it back by itself.
      document.addEventListener('visibilitychange', () => { if (!document.hidden && showing() && (ctx.state !== 'running' || (keepEl && keepEl.srcObject && keepEl.paused))) resume(); });
    } catch (e) {
      bootError = String(e && e.message || e);
      st.audio.error = bootError;
      emitState();
    }
  }
  const showing = () => !!((st.band || {}).playing || (st.tape || {}).playing || st.desk.room_on);

  // ---- marks --------------------------------------------------------------
  // One record with everything needed to find the moment again, and the
  // last 30 seconds as it was heard.
  let lastMark = ['', 0];
  function mark(o) {
    const now = new Date(), p2 = n => String(n).padStart(2, '0');
    let id = `${now.getFullYear()}${p2(now.getMonth() + 1)}${p2(now.getDate())}-${p2(now.getHours())}${p2(now.getMinutes())}${p2(now.getSeconds())}`;
    // Two marks in one second must not share a clip.
    if (id === lastMark[0]) { lastMark[1] += 1; id += '-' + (lastMark[1] + 1); } else lastMark = [id, 0];
    const tzo = -now.getTimezoneOffset(), sign = tzo >= 0 ? '+' : '-';
    pendingMarks[id] = {
      id,
      time: `${now.getFullYear()}-${p2(now.getMonth() + 1)}-${p2(now.getDate())}T${p2(now.getHours())}:${p2(now.getMinutes())}:${p2(now.getSeconds())}${sign}${p2(Math.floor(Math.abs(tzo) / 60))}:${p2(Math.abs(tzo) % 60)}`,
      unix: Math.round(Date.now() / 10) / 100,
      commit: bundle.commit || '',
      engine_kind: 'web',
      sample_rate: ctx ? ctx.sampleRate : 0,
      tags: (o.tags || []).map(t => String(t).slice(0, 40)).slice(0, 10),
      note: String(o.note || '').slice(0, 2000),
      clip: `renders/mark-${id}.wav`,
      band: Object.assign({}, st.band), conductor: Object.assign({}, st.cond), tape: Object.assign({}, st.tape),
      engine: Object.assign({}, st.engine), desk: Object.assign({}, st.desk), riddim: Object.assign({}, riddim),
    };
    if (node) node.port.postMessage({ t: 'mark', id });
    else finishMark({ id, sr: 48000, data: new Float32Array(0) });
  }
  async function finishMark(m) {
    const record = pendingMarks[m.id];
    if (!record) return;
    delete pendingMarks[m.id];
    const data = SDWav.trimLead(m.data);
    const wav = data.length ? SDWav.stereo24(data, m.sr) : null;
    let kept = true;
    try {
      await idb.put('marks', { id: m.id, record, wav });
      // Clips are large: the newest six are kept, the records all stay.
      const all = (await idb.all('marks')).sort((a, b) => (a.id < b.id ? 1 : -1));
      for (const old of all.slice(6)) if (old.wav) await idb.put('marks', { id: old.id, record: old.record, wav: null });
    } catch (e) { kept = false; }  // a private window, or no room
    emit({ t: 'marked', id: m.id, kept });
    fire('marks');
  }
  function download(blob, name) {
    const a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = name;
    document.body.appendChild(a);
    a.click();
    setTimeout(() => { URL.revokeObjectURL(a.href); a.remove(); }, 2000);
  }
  // The record as marks/marks.jsonl holds one: sorted keys, one line.
  const sorted = v => Array.isArray(v) ? v.map(sorted) : v && typeof v === 'object' ? Object.fromEntries(Object.keys(v).sort().map(k => [k, sorted(v[k])])) : v;
  const marks = {
    list: async () => (await idb.all('marks')).sort((a, b) => (a.id < b.id ? 1 : -1)).map(m => ({ id: m.id, tags: m.record.tags, note: m.record.note, clip: !!m.wav })),
    async clip(id) { const m = (await idb.all('marks')).find(x => x.id === id); if (m && m.wav) download(m.wav, `mark-${id}.wav`); },
    async records() {
      const all = (await idb.all('marks')).sort((a, b) => (a.id < b.id ? -1 : 1));
      download(new Blob([all.map(m => JSON.stringify(sorted(m.record))).join('\n') + '\n'], { type: 'application/x-ndjson' }), 'marks.jsonl');
    },
    async forget(id) { await idb.del('marks', id); fire('marks'); },
  };

  // ---- tape in --------------------------------------------------------------
  // One stereo file plays on the Tape strip; four files with drums, bass,
  // vocals and other in their names play on the four stem strips, in step.
  const STEMS = ['drums', 'bass', 'vocals', 'other'];
  async function loadTape(files) {
    if (!ctx || !files.length) return 'No file.';
    files = [...files];
    let slots;
    if (files.length === 1) slots = [[0, files[0]]];
    else {
      slots = STEMS.map((s, i) => [i + 1, files.find(f => f.name.toLowerCase().includes(s))]);
      if (files.length !== 4 || slots.some(s => !s[1])) return 'For stems, pick four files with drums, bass, vocals and other in their names. For a mix, pick one.';
    }
    let dur = Infinity;
    const decoded = [];
    for (const [slot, f] of slots) {
      let buf;
      try { buf = await ctx.decodeAudioData(await f.arrayBuffer()); } catch (e) { return 'The browser could not read ' + f.name + '.'; }
      const l = buf.getChannelData(0), r = buf.numberOfChannels > 1 ? buf.getChannelData(1) : l;
      const data = new Float32Array(buf.length * 2);
      for (let i = 0; i < buf.length; i++) { data[i * 2] = l[i]; data[i * 2 + 1] = r[i]; }
      dur = Math.min(dur, buf.duration);
      decoded.push([slot, data, buf.sampleRate]);
    }
    node.port.postMessage({ t: 'tape_clear' });
    for (const [slot, data, sr] of decoded) node.port.postMessage({ t: 'tape', slot, data, sr }, [data.buffer]);
    cmd('tape_loaded', files.length, dur);
    return '';
  }

  // ---- clips: recordings and spoken lines -----------------------------------
  // `clips` is [{data: Float32Array, sr}], newest first. `alt` is the same
  // spoken lines in the same order by other speakers: the engine holds
  // them after the first ones, and the controller is told their lengths.
  function setClips(kind, clips, alt) {
    const news = kind === 'news';
    alt = news && alt && alt.length === clips.length ? alt : [];
    if (node) node.port.postMessage({ t: 'clips', news, clips: clips.concat(alt).map(c => ({ data: c.data, sr: c.sr })) });
    cmd('clips', kind, ...clips.map(c => (c.data.length / c.sr).toFixed(3)));
    if (news) cmd('clips', 'news_alt', ...alt.map(c => (c.data.length / c.sr).toFixed(3)));
    st.outside[news ? 'news' : 'mic'] = clips.length;
    emitState();
  }

  // ---- commands from the page (the server's handle_cmd) ----------------------
  function send(o) {
    switch (o.cmd) {
      case 'p': cmd('p', o.k, o.v); break;
      case 'show': if (o.op === 'start') resume(); cmd('show', o.op); break;
      case 'band': if (o.op === 'play') resume(); cmd('band', o.op); break;
      case 'tape': if (o.op === 'play') resume(); cmd('tape', o.op, o.pos || 0); break;
      case 'release': case 'giveback': case 'desk_save': case 'desk_reset': case 'cal_stop': cmd(o.cmd); break;
      case 'strike': resume(); cmd('strike'); break;
      case 'news_play': resume(); cmd('news_play'); break;
      case 'mic_play': resume(); cmd('mic_play', o.newest ? 1 : 0, o.index >= 0 ? o.index + 1 : 0); break;
      case 'preset_load': case 'preset_save': case 'preset_delete': cmd(o.cmd, o.name); break;
      case 'preset_changes': cmd('preset_changes'); break;
      case 'preset_random': cmd('preset_random'); break;
      case 'station': cmd('station', o.on ? 1 : 0, o.day, o.night, o.period || 86400); break;
      case 'unlock': cmd('unlock', o.on ? 1 : 0); break;
      case 'tone': resume(); cmd('tone', o.type, o.freq, o.db, o.bypass ? 1 : 0, o.dur || 90); break;
      case 'cal_set': cmd('cal_set', o.key, o.value); break;
      case 'cal_bal': cmd('cal_bal', o.value); break;
      case 'mark': mark(o); break;
    }
  }

  // ---- presets as files ---------------------------------------------------------
  // The output, for a picture of it (the board's spectrum). Made when
  // first asked for; it listens beside the output and changes nothing.
  let tap = null;
  function analyser() {
    if (!tap && ctx && gain) {
      tap = ctx.createAnalyser();
      tap.fftSize = 4096; tap.smoothingTimeConstant = 0.75; tap.minDecibels = -90; tap.maxDecibels = -10;
      gain.connect(tap);
    }
    return tap;
  }
  // The output again, for the visualizer: its own tap, unsmoothed (it
  // wants the onsets, and the board's picture is not to be changed by a
  // second reader). Connected only while the visualizer is open.
  let vtap = null, vtapOn = false;
  function vizTap(on) {
    if (on && !vtap && ctx && gain) {
      vtap = ctx.createAnalyser();
      vtap.fftSize = 2048; vtap.smoothingTimeConstant = 0; vtap.minDecibels = -85; vtap.maxDecibels = -15;
    }
    if (vtap && gain && !!on !== vtapOn) { try { if (on) gain.connect(vtap); else gain.disconnect(vtap); vtapOn = !!on; } catch (e) {} }
    return on ? vtap : null;
  }
  function exportPreset(name) {
    const text = (LS.json('sd_presets', {})[name]) || bundle.presets[name];
    if (text) download(new Blob([text], { type: 'text/yaml' }), name + '.yaml');
  }
  async function importPreset(file) {
    const name = file.name.replace(/\.(ya?ml|txt)$/i, '').toLowerCase().replace(/[^a-z0-9 _-]/g, '').slice(0, 24).trim();
    const text = await file.text();
    if (!name || !/^[\w.]+:\s*-?[\d.]+\s*$/m.test(text)) return 'That is not a preset file: it should be lines of "name: value".';
    // (As Save as refuses it: brought in, it took the starting tuning's place for good, with no button to delete it.)
    if (name === 'e1') return 'A preset cannot be called e1: that is the starting tuning. Rename the file and bring it in again.';
    cmd('preset_import', name, text.replace(/\r/g, '').replace(/\t/g, ' ').replace(/\n/g, '\\n'));
    return 'Brought in "' + name + '". Tap it to load it.';
  }

  boot();

  return {
    send, st,
    onmessage(f) { handler = f; if (st.strips.length) emitState(); },
    on(name, f) { (listeners[name] = listeners[name] || []).push(f); },
    resume, setVolume, volume, keepAlive,
    keepAliveOn,
    latency: () => LS.get('sd_latency', 'interactive'),
    setLatency(v) { LS.set('sd_latency', v); },
    context: () => ctx, analyser, vizTap, cmd, setClips, loadTape, marks, exportPreset, importPreset, idb, LS, download,
    bundle: () => bundle,
    vizGet, vizNow,
  };
})();
