// spacedub engine: plumbing and the master safety bus. The desk (tape in,
// strips, effects) is in desk.scd.
//
// Run with scripts/run-engine.sh, which sets the environment this needs
// (pw-jack, headless Qt, no JACK auto-connect, SPACEDUB_ROOT).
//
// What is here:
//   - scsynth with 4 outputs: 1-2 speakers, 3-4 phone stream
//   - the master safety bus and the watchdog gate
//   - calibration tones, behind an unlock
//   - OSC to and from the panel, on localhost
//
// Safety limits come from config/safety.yaml and are compiled into the
// SynthDefs as constants. No OSC message can change them.
(
var root, safety, system, num, str;
var subsonic, rmsCeil, calCapDb, calCap, calStartDb;
var calBypCapDb, calBypCap;
var calTimeout, calUnlockS, watchdogS, limAmp;
var enginePort, panelAddr, speakersLinked, linkCmd;
var state, master, srcGroup, mixBus, calBus, tone;
var lastYieldMsg = 0, lastCalCmd = 0, unlockedAt = 0, stripLevels, bandBus, bandLevels, bandSynth;
var sendState, applyYield, stopTone, startTone, local, on, dbToAmp, fail;
var ctx, desk, deskGlue = 0, applyGlue, setBal, spkPath;
var instance, portShift = 0, clientName, streamName, band, seq, cal, ringBuf, ringPos;

fail = { |why|
	("ENGINE FATAL: " ++ why).postln;
	1.exit;
};

root = "SPACEDUB_ROOT".getenv;
if(root.isNil) { fail.("SPACEDUB_ROOT is not set") };
safety = (root +/+ "config/safety.yaml").parseYAMLFile;
system = (root +/+ "config/system.yaml").parseYAMLFile;

num = { |dict, key|
	var v = dict[key];
	if(v.isNil) { fail.("missing config key " ++ key) };
	v.asFloat;
};
str = { |dict, key|
	var v = dict[key];
	if(v.isNil) { fail.("missing config key " ++ key) };
	v.asString;
};

subsonic = num.(safety, "subsonic_hz");
rmsCeil = num.(safety, "sub_rms_ceiling_db").dbamp;
calCapDb = num.(safety, "cal_cap_db");
calBypCapDb = num.(safety, "cal_bypass_cap_db");
calStartDb = num.(safety, "cal_start_db");
calTimeout = num.(safety, "cal_timeout_s");
calUnlockS = num.(safety, "cal_unlock_s");
watchdogS = num.(safety, "watchdog_s");

// Sanity bounds. A typo in the config must not unprotect the sub. These are
// wider than anything calibration should ask for.
if((subsonic < 25) or: { subsonic > 60 }) { fail.("subsonic_hz out of bounds 25..60") };
if(calCapDb > -6) { fail.("cal_cap_db above -6") };
if(calBypCapDb > -12) { fail.("cal_bypass_cap_db above -12") };
if(calBypCapDb > calCapDb) { fail.("cal_bypass_cap_db above cal_cap_db") };
if((watchdogS < 0.5) or: { watchdogS > 5 }) { fail.("watchdog_s out of bounds 0.5..5") };

calCap = calCapDb.dbamp;
calBypCap = calBypCapDb.dbamp;

// There is no speaker volume here. The engine sends its limited output to
// the hardware sink and the computer's main volume scales it, as it does
// any other app (Eli's word, 2026-12-26). So every level below is in dBFS
// before the main volume, calibration tones included.
limAmp = -1.dbamp;

// A private instance (SPACEDUB_INSTANCE=dev) runs beside the real engine
// for development: other names and ports, and no way to the speakers.
instance = "SPACEDUB_INSTANCE".getenv;
if(instance.notNil and: { instance.isEmpty or: { instance == "live" } }) { instance = nil };
clientName = str.(system, "engine_client");
streamName = str.(system, "stream_client");
if(instance.notNil) {
	portShift = 10;
	clientName = clientName ++ "_" ++ instance;
	streamName = "none";
};
enginePort = num.(system, "engine_osc_port").asInteger + portShift;
panelAddr = NetAddr("127.0.0.1", num.(system, "panel_osc_port").asInteger + portShift);
// Both must agree before outputs 1-2 are linked to the hardware:
// link_speakers in config/system.yaml, and SPACEDUB_SPEAKERS not set to 0.
speakersLinked = (str.(system, "link_speakers") == "true")
	and: { ("SPACEDUB_SPEAKERS".getenv ? "1") != "0" } and: { instance.isNil };
linkCmd = "% % % % %".format(
	(root +/+ "scripts/link.sh").quote,
	clientName.quote,
	str.(system, "hardware_sink").quote,
	streamName.quote,
	if(speakersLinked) { 1 } { 0 }
);

// Below -80 dB a tone is off.
dbToAmp = { |db| if(db <= -80) { 0 } { db.dbamp } };

state = (
	speakers: 1,
	yield_enabled: 1,
	yielding: 0,
	unlocked: 0,
	tone: \off,
	tone_freq: 50,
	tone_db: calStartDb,
	bypass: 0,
	sweep_run: 1,
	sweep_dur: 90,
	bal: 0
);

s = Server.default;
if(instance.notNil) { s.addr = NetAddr("127.0.0.1", 57310) };
s.options.numOutputBusChannels = 4;
s.options.numInputBusChannels = 0;
s.options.sampleRate = 48000;
s.options.device = clientName;
s.options.memSize = 65536;

ServerQuit.add({ fail.("scsynth quit") });

s.waitForBoot({
	if(s.sampleRate != 48000) { fail.("sample rate is not 48000") };

	// ---- master safety bus -------------------------------------------
	// The chain in spec.md section 5: mono below 100 Hz, subsonic filter,
	// glue compression, sub-band RMS ceiling, final safety filter, limiter,
	// watchdog gate. The shared saturation is in front of this, on the
	// desk's output (desk.scd), so calibration tones stay clean. The glue
	// compressor is the only stage here that is not protective and the
	// only one with controls.
	SynthDef(\sdMaster, { |inBus = 0, calBus = 0, spkOn = 1, yield = 0, t_beat = 0,
			glueOn = 0, glueThresh = 0.25, glueSlope = 0.5, glueMakeup = 1, bal = 0, glueScHpf = 0|
		var sig, low, high, mono, subLo, subHi, rms, rmsGain, sum, safe, cal, lim, glued, glueMix, det, detHi, scMix;
		var age, alive, gate, spk, spkPeak, phonePeak;

		sig = Sanitize.ar(In.ar(inBus, 2));

		// Mono below 100 Hz (24 dB/oct Linkwitz-Riley split).
		low = LPF.ar(LPF.ar(sig, 100), 100);
		high = HPF.ar(HPF.ar(sig, 100), 100);
		mono = (low[0] + low[1]) * 0.5;

		// Subsonic filter. Two sections here and one more after the RMS
		// ceiling make a 6th-order Butterworth high-pass: 36 dB/oct below
		// subsonic_hz, -3 dB at it, and nearly flat a few Hz above. (Three
		// identical sections would be -9 dB at the corner and cost the
		// low roots most of their level.) Section Qs: 0.518, 1.932, 0.707.
		// The same sections go on both bands so they stay in phase.
		mono = BHiPass.ar(BHiPass.ar(mono, subsonic, 1 / 0.5176), subsonic, 1 / 1.9319);
		high = BHiPass.ar(BHiPass.ar(high, subsonic, 1 / 0.5176), subsonic, 1 / 1.9319);

		sum = high + mono;

		// Glue compression, both channels moved together. Switched out
		// while a calibration tone plays. Makeup is at most 9 dB, and the
		// RMS ceiling and the limiter come after it.
		// What it listens to is the whole mix, or with `glueScHpf` the
		// mix above 120 Hz, so that the bass neither works it nor is
		// pulled down by every drum. Only the detector is filtered.
		det = max(sum[0].abs, sum[1].abs);
		detHi = HPF.ar(HPF.ar(sum, 120), 120);
		detHi = max(detHi[0].abs, detHi[1].abs);
		scMix = Lag.kr(glueScHpf.clip(0, 1), 0.1);
		det = (detHi * scMix) + (det * (1 - scMix));
		glued = Compander.ar(sum, det, glueThresh.clip(0.03, 1),
			1, glueSlope.clip(0.16, 1), 0.03, 0.25) * Lag.kr(glueMakeup.clip(1, 2.82), 0.1);
		glueMix = Lag.kr(glueOn.clip(0, 1), 0.1);
		sum = (glued * glueMix) + (sum * (1 - glueMix));

		// Sub-band RMS ceiling: slow gain reduction on the band below
		// 160 Hz only. It has its own split, higher than the mono split,
		// so that sustained bass cannot leak around it through the
		// crossover slope.
		subLo = LPF.ar(LPF.ar(sum, 160), 160);
		subHi = HPF.ar(HPF.ar(sum, 160), 160);
		// The mean of the two channels' power, so that bass which is out
		// of phase between them (possible from 100 to 160 Hz) counts too.
		rms = Lag.ar((subLo[0].squared + subLo[1].squared) * 0.5, 0.4).sqrt;
		rmsGain = Lag.ar((rmsCeil / rms.max(0.00001)).min(1), 0.3);
		sum = subHi + (subLo * rmsGain);

		// Third section of the subsonic filter (Q 0.707), placed last so
		// nothing after the RMS ceiling can add subsonics. The DC blocker's corner is
		// about 4 Hz (the default coefficient would put it near 38 Hz).
		safe = LeakDC.ar(HPF.ar(sum, subsonic), 0.9995);

		// Calibration tones that bypass the subsonic filter enter here,
		// hard-capped. This is the only path around the filters.
		cal = Sanitize.ar(In.ar(calBus, 2)).clip2(calBypCap);

		lim = Sanitize.ar(Limiter.ar(safe + cal, limAmp, 0.005));

		// Watchdog: closed until the first heartbeat, and closes again
		// when heartbeats stop for watchdogS seconds.
		age = Sweep.kr(t_beat, 1);
		alive = (age < watchdogS) * SetResetFF.kr(t_beat, 0);
		gate = LagUD.kr(alive, 1, 0.25);

		// Speaker path: the limiter's output through the output switch,
		// the yield fade and the watchdog gate. Its level at the amp is
		// the computer's main volume.
		spk = lim * Lag.kr(spkOn.clip(0, 1), 0.3)
			* LagUD.kr(1 - yield.clip(0, 1), 4, 1.5) * gate;
		// Calibration balance: turns one speaker channel down, never up.
		// It is after the mono stage, so it works on bass too. -1 is left
		// only, 1 is right only.
		spk = spk * Lag.kr([(1 - bal).clip(0, 1), (1 + bal).clip(0, 1)], 0.1);
		spk = spk.clip2(1);

		spkPeak = A2K.kr(Amplitude.ar(max(spk[0].abs, spk[1].abs), 0.005, 0.3));
		phonePeak = A2K.kr(Amplitude.ar(max(lim[0].abs, lim[1].abs), 0.005, 0.3));
		SendReply.kr(Impulse.kr(10), '/sd/meter',
			[spkPeak, phonePeak, A2K.kr(rms), A2K.kr(rmsGain), gate]);

		Out.ar(0, spk);
		Out.ar(2, lim);
	}).add;

	// ---- the visualizer's eight bands --------------------------------
	// What the stream hears (the limiter's output, outputs 3-4), in eight
	// bands from 90 Hz to 9 kHz, each a level on a control bus that goes
	// on with the meters, after the strips' levels. The visualizer's
	// vocoder bars stand by them (panel/static/viz/director.js, `b8`),
	// where the browser version has an analyser of the page's own. It
	// only listens: it writes to no audio bus, and the master above is
	// not touched.
	SynthDef(\sdBands, { |inBus = 2, outBus = 0|
		var sig = Mix(In.ar(inBus, 2)) * 0.5;
		var edges = [90, 160, 285, 507, 900, 1600, 2850, 5070, 9000];
		Out.kr(outBus, 8.collect { |i|
			var fc = (edges[i] * edges[i + 1]).sqrt, rq = (edges[i + 1] - edges[i]) / fc;
			Amplitude.kr(BPF.ar(BPF.ar(sig, fc, rq), fc, rq), 0.005, 0.12)
		});
	}).add;

	// ---- calibration tones -------------------------------------------
	SynthDef(\sdCalSine, { |out = 0, freq = 50, level = 0, gate = 1|
		var env = EnvGen.kr(Env.asr(0.5, 1, 0.3), gate, doneAction: 2);
		var sig = SinOsc.ar(Lag.kr(freq.clip(15, 2000), 0.1));
		sig = (sig * Lag.kr(level.clip(0, calCap), 0.2) * env).clip2(calCap);
		Out.ar(out, sig ! 2);
	}).add;

	SynthDef(\sdCalSweep, { |out = 0, f0 = 120, f1 = 20, dur = 90, run = 1, level = 0, gate = 1|
		var env = EnvGen.kr(Env.asr(0.5, 1, 0.3), gate, doneAction: 2);
		var pos = Sweep.kr(0, run.clip(0, 1) / dur.max(5)).clip(0, 1);
		var freq = (f0 * ((f1 / f0) ** pos)).clip(15, 2000);
		var sig = SinOsc.ar(freq);
		sig = (sig * Lag.kr(level.clip(0, calCap), 0.2) * env).clip2(calCap);
		SendReply.kr(Impulse.kr(10), '/sd/calpos', [freq, pos]);
		Out.ar(out, sig ! 2);
	}).add;

	SynthDef(\sdCalPink, { |out = 0, level = 0, gate = 1|
		var env = EnvGen.kr(Env.asr(0.5, 1, 0.3), gate, doneAction: 2);
		var sig = PinkNoise.ar * Lag.kr(level.clip(0, calCap), 0.2) * env;
		Out.ar(out, sig.clip2(calCap) ! 2);
	}).add;

	// The last 30 seconds of the phone path, kept going round in a buffer
	// so that a Mark can save the sound that was just heard.
	SynthDef(\sdRing, { |buf = 0, posBus = 0|
		var ph = Phasor.ar(0, 1, 0, BufFrames.kr(buf));
		BufWr.ar(In.ar(2, 2), buf, ph);
		Out.kr(posBus, A2K.kr(ph));
	}).add;

	// Development only, and only when the speakers are not linked: an
	// uncapped sine into the mix bus, so scripts/check-safety.py can push
	// the limiter and the RMS ceiling harder than a calibration tone may.
	if(speakersLinked.not) {
		SynthDef(\sdDevSine, { |out = 0, freq = 50, level = 0, gate = 1|
			var env = EnvGen.kr(Env.asr(0.2, 1, 0.2), gate, doneAction: 2);
			Out.ar(out, (SinOsc.ar(freq) * level * env) ! 2);
		}).add;
	};

	ctx = (
		server: s, root: root, panelAddr: panelAddr, enginePort: enginePort,
		speakersLinked: speakersLinked,
		local: { |addr| addr.ip == "127.0.0.1" },
		setGlue: { |v| deskGlue = v; applyGlue.() }
	);
	// The lowest note the sub may be given comes from calibration.
	cal = (root +/+ "config/calibration.yaml").parseYAMLFile;
	ctx[\lowestHz] = (cal["lowest_usable_hz"] ? "36.7").asFloat.clip(subsonic, 80);
	[\band, \desk, \riddim, \clock, \seq, \conductor].do { |n|
		var f = (root +/+ "engine" +/+ n ++ ".scd").load;
		if(f.isNil) { fail.("engine/" ++ n ++ ".scd did not load") };
		ctx[(n ++ "Make").asSymbol] = f;
	};
	band = ctx[\bandMake].(ctx);
	ctx[\band] = band;
	ctx[\bandNames] = band[\names];
	desk = ctx[\deskMake].(ctx);

	s.sync;

	mixBus = Bus.audio(s, 2);
	calBus = Bus.audio(s, 2);
	srcGroup = Group.head(s);
	// The speakers are on unless they were last switched off.
	spkPath = root +/+ "state/speakers" ++ (if(speakersLinked) { "" } { "-dev" }) ++ ".txt";
	if(File.exists(spkPath) and: { File.readAllString(spkPath).stripWhiteSpace == "0" }) { state[\speakers] = 0 };
	master = Synth.after(srcGroup, \sdMaster, [
		\inBus, mixBus, \calBus, calBus,
		\spkOn, state[\speakers], \yield, 0
	]);
	s.sync;
	// (After the master, so that it hears this block's output and not an empty bus.)
	bandBus = Bus.control(s, 8);
	bandSynth = Synth.after(master, \sdBands, [\inBus, 2, \outBus, bandBus]);

	ringBuf = Buffer.alloc(s, 48000 * 30, 2);
	ringPos = Bus.control(s, 1);
	s.sync;
	Synth.after(master, \sdRing, [\buf, ringBuf, \posBus, ringPos]);

	// ---- state out ---------------------------------------------------
	sendState = {
		panelAddr.sendMsg('/sd/state',
			"speakers", state[\speakers],
			"yield_enabled", state[\yield_enabled],
			"yielding", state[\yielding],
			"unlocked", state[\unlocked],
			"tone", state[\tone].asString,
			"tone_freq", state[\tone_freq],
			"tone_db", state[\tone_db],
			"bypass", state[\bypass],
			"bal", state[\bal],
			"sweep_run", state[\sweep_run],
			"sweep_dur", state[\sweep_dur],
			"cal_cap_db", calCapDb,
			"cal_bypass_cap_db", calBypCapDb,
			"subsonic_hz", subsonic,
			"speakers_linked", if(speakersLinked) { 1 } { 0 }
		);
	};

	applyYield = {
		master.set(\yield, state[\yield_enabled] * state[\yielding]);
	};

	// Left / right balance of the speaker path, for checking the wiring.
	// It only exists while Calibrate is unlocked.
	setBal = { |v|
		state[\bal] = v.clip(-1, 1);
		master.set(\bal, state[\bal]);
	};

	// The glue compressor would change the level of a calibration tone.
	applyGlue = {
		master.set(\glueOn, if((deskGlue == 1) and: { state[\tone] == \off }) { 1 } { 0 });
	};

	stopTone = {
		if(tone.notNil) { tone.set(\gate, 0); tone = nil };
		state[\tone] = \off;
		applyGlue.();
	};

	startTone = { |type, freq, db, bypass, dur|
		var out, level;
		stopTone.();
		freq = freq.clip(15, 2000);
		dur = dur.clip(10, 600);
		bypass = if(bypass > 0) { 1 } { 0 };
		db = db.clip(-90, if(bypass > 0) { calBypCapDb } { calCapDb });
		out = if(bypass > 0) { calBus } { mixBus };
		level = dbToAmp.(db);
		tone = switch(type,
			\sine, { Synth(\sdCalSine, [\out, out, \freq, freq, \level, level], srcGroup) },
			\sweep_down, { Synth(\sdCalSweep,
				[\out, out, \f0, 120, \f1, 20, \dur, dur, \level, level], srcGroup) },
			\sweep_up, { Synth(\sdCalSweep,
				[\out, out, \f0, 20, \f1, 120, \dur, dur, \level, level], srcGroup) },
			\pink, { Synth(\sdCalPink, [\out, out, \level, level], srcGroup) },
			{ nil }
		);
		if(tone.notNil) {
			state[\tone] = type;
			state[\tone_freq] = if(type == \sweep_down) { 120 } {
				if(type == \sweep_up) { 20 } { freq } };
			state[\tone_db] = db;
			state[\bypass] = bypass;
			state[\sweep_run] = 1;
			state[\sweep_dur] = dur;
			lastCalCmd = Main.elapsedTime;
		};
		applyGlue.();
	};

	// ---- OSC in, localhost only --------------------------------------
	thisProcess.openUDPPort(enginePort);
	local = { |addr| addr.ip == "127.0.0.1" };
	on = { |path, func|
		OSCFunc({ |msg, time, addr|
			if(local.(addr)) {
				try { func.(msg) } { |err|
					("OSC handler error on " ++ path ++ ": " ++ err.errorString).postln;
				};
				sendState.();
			};
		}, path, recvPort: enginePort);
	};

	on.('/sd/hello', { });

	on.('/sd/speakers', { |msg|
		state[\speakers] = if(msg[1].asFloat > 0) { 1 } { 0 };
		master.set(\spkOn, state[\speakers]);
		// Remembered across restarts: an engine that came back with the
		// speakers on, after "Phone only", would play into the house at
		// the next Start.
		File.mkdir(root +/+ "state");
		File.use(spkPath, "w", { |f| f.write(state[\speakers].asString) });
	});

	on.('/sd/yield_enabled', { |msg|
		state[\yield_enabled] = if(msg[1].asFloat > 0) { 1 } { 0 };
		applyYield.();
	});

	// The panel repeats this every second while it runs.
	on.('/sd/yielding', { |msg|
		state[\yielding] = if(msg[1].asFloat > 0) { 1 } { 0 };
		lastYieldMsg = Main.elapsedTime;
		applyYield.();
	});

	on.('/sd/cal/unlock', { |msg|
		state[\unlocked] = if(msg[1].asFloat > 0) { 1 } { 0 };
		unlockedAt = Main.elapsedTime;
		if(state[\unlocked] == 0) { stopTone.(); setBal.(0) };
	});

	// /sd/cal/bal -1..1
	on.('/sd/cal/bal', { |msg|
		if(state[\unlocked] == 1) { setBal.(msg[1].asFloat) };
	});

	// /sd/cal/tone type freq db bypass dur
	on.('/sd/cal/tone', { |msg|
		if(state[\unlocked] == 1) {
			startTone.(msg[1].asSymbol, msg[2].asFloat, msg[3].asFloat,
				msg[4].asFloat, (msg[5] ? 90).asFloat);
		};
	});

	// /sd/cal/set key value, for the tone that is playing
	on.('/sd/cal/set', { |msg|
		var key = msg[1].asSymbol, val = msg[2].asFloat;
		if((state[\unlocked] == 1) and: { tone.notNil }) {
			lastCalCmd = Main.elapsedTime;
			switch(key,
				\freq, {
					if(state[\tone] == \sine) {
						state[\tone_freq] = val.clip(15, 2000);
						tone.set(\freq, state[\tone_freq]);
					};
				},
				\db, {
					state[\tone_db] = val.clip(-90,
						if(state[\bypass] > 0) { calBypCapDb } { calCapDb });
					tone.set(\level, dbToAmp.(state[\tone_db]));
				},
				\run, {
					state[\sweep_run] = if(val > 0) { 1 } { 0 };
					tone.set(\run, state[\sweep_run]);
				}
			);
		};
	});

	on.('/sd/cal/stop', { stopTone.() });

	// /sd/mark id: save the ring buffer to renders/mark-<id>.wav and say
	// where in it "now" is. The panel puts the file in order.
	on.('/sd/mark', { |msg|
		var id = msg[1].asString.select { |c| c.isAlphaNum or: { c == $- } };
		var path = root +/+ "renders" +/+ "mark-" ++ id ++ ".wav";
		File.mkdir(root +/+ "renders");
		ringPos.get { |pos|
			// Tell the panel once the file is whole.
			fork {
				ringBuf.write(path, "wav", "int24");
				s.sync;
				panelAddr.sendMsg('/sd/marked', id, path, pos.asInteger);
			};
		};
	});

	// /sd/dev/sine freq db. Refused when the speakers are linked.
	if(speakersLinked.not) {
		on.('/sd/dev/sine', { |msg|
			stopTone.();
			tone = Synth(\sdDevSine, [\out, mixBus, \freq, msg[1].asFloat,
				\level, msg[2].asFloat.dbamp], srcGroup);
			state[\tone] = \dev;
			applyGlue.();
			lastCalCmd = Main.elapsedTime;
		});
	};

	// ---- replies from scsynth ----------------------------------------
	OSCFunc({ |msg|
		// msg: path, nodeID, replyID, spkPeak, phonePeak, subRms, rmsGain, gate
		// After the six, a level for each strip (the board's strip meters),
		// and after those the eight bands of the whole (the visualizer's).
		// The six go at once; the levels are the last ones read (a tenth of
		// a second old), so a reply that is late or lost holds nothing up
		// and no reply is sent on twice.
		var lb = ctx[\levelBus];
		if(lb.notNil) {
			lb.getn(lb.numChannels, { |lv| stripLevels = lv });
			if(bandBus.notNil) { bandBus.getn(8, { |bv| bandLevels = bv }) };
			panelAddr.sendMsg('/sd/meter', msg[3], msg[4], msg[5], msg[6], msg[7],
				state[\tone_freq], *((stripLevels ?? { 0 ! lb.numChannels }) ++ (bandLevels ?? { 0 ! 8 })));
		} {
			panelAddr.sendMsg('/sd/meter', msg[3], msg[4], msg[5], msg[6], msg[7],
				state[\tone_freq]);
		};
	}, '/sd/meter', s.addr);

	OSCFunc({ |msg|
		// msg: path, nodeID, replyID, freq, pos
		if(tone.notNil and: { msg[1] == tone.nodeID }) {
			state[\tone_freq] = msg[3];
			if(msg[4] >= 1) { stopTone.(); sendState.() };
		};
	}, '/sd/calpos', s.addr);

	// ---- heartbeat, timeouts -----------------------------------------
	// If this routine stops for any reason, scsynth mutes the speakers.
	SystemClock.sched(0, {
		var now = Main.elapsedTime;
		s.sendMsg(\n_set, master.nodeID, \t_beat, 1);
		// The panel went quiet: stop yielding, as the spec says.
		if((state[\yielding] == 1) and: { (now - lastYieldMsg) > 5 }) {
			state[\yielding] = 0;
			applyYield.();
			sendState.();
		};
		if(tone.notNil and: { (now - lastCalCmd) > calTimeout }) {
			stopTone.();
			sendState.();
		};
		if((state[\unlocked] == 1) and: { (now - unlockedAt) > calUnlockS }) {
			state[\unlocked] = 0;
			stopTone.();
			setBal.(0);
			sendState.();
		};
		0.5;
	});

	SystemClock.sched(0, { sendState.(); 1 });

	// ---- the desk ---------------------------------------------------------
	ctx[\srcGroup] = srcGroup;
	ctx[\master] = master;
	ctx[\mixBus] = mixBus;
	desk[\start].value;
	ctx[\riddims] = ctx[\riddimMake].(ctx);
	ctx[\clock] = ctx[\clockMake].(ctx);
	ctx[\clock][\begin].value;
	seq = ctx[\seqMake].(ctx);
	ctx[\seq] = seq;
	seq[\begin].value;
	ctx[\conductor] = ctx[\conductorMake].(ctx);
	ctx[\conductor][\begin].value;
	ctx[\deskHello].value;

	// ---- links, made by name and re-made if anything restarts ---------
	SystemClock.sched(0, { linkCmd.unixCmd(postOutput: false); 3 });

	"ENGINE READY subsonic=% Hz speakers_linked=%"
		.format(subsonic, speakersLinked).postln;
}, onFailure: { fail.("scsynth did not boot") });
)
