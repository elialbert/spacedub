// spacedub desk, milestone 1: tape in, channel strips, tape echo, spring,
// chamber, room tone, and the desk output (sweep filter and bus drive).
//
// Loaded by main.scd, which calls the function below with a context and
// gets back an Event of functions. Nothing here is a safety limit: every
// signal leaves through the master bus in main.scd.
//
// Signal flow, in node order:
//
//   sources (tape player, room tone)        -> one stereo bus per strip
//   source strips: HPF, fader, mute, sends  -> desk bus, send buses
//   effects: echo, spring, chamber          -> one return bus each
//   return strips: the same strip, so a return can be sent to any effect,
//       itself included                     -> desk bus, feedback send buses
//   desk out: sweep HPF, bus drive          -> the master's mix bus
//
// A return strip is later in the node order than the effects, so its sends
// go to separate "feedback" buses that the effects read one block late.
//
// Every control is a parameter with a name like \echo.time or \drums.fader,
// a range and a default. /sd/p sets one. config/desk.yaml holds the saved
// tuning and is read at start.
{ |ctx|
	var s = ctx[\server], root = ctx[\root], panelAddr = ctx[\panelAddr];
	var srcGroup, master, mixBus, tapeRun = 0;
	var local = ctx[\local], enginePort = ctx[\enginePort];
	var fxNames = [\echo, \spring, \chamber];
	var tapeDir = root +/+ "reference/tape";
	var stemNames = [\drums, \bass, \vocals, \other];
	var bandNames = ctx[\bandNames] ? [];
	var presetPath = root +/+ "config/desk.yaml";
	// Where the dials were last left by hand: kept across restarts, not
	// committed. A private instance has a file of its own.
	var lastPath = root +/+ "state/desk-last" ++ ({ |i| if(i.isNil or: { i.isEmpty } or: { i == "live" }) { "" } { "-" ++ i } }
		.("SPACEDUB_INSTANCE".getenv)) ++ ".yaml";
	var last, lastDirty = false, writeLast;
	// Presets: whole tunings with a name, one file each in config/presets.
	// Which one is loaded is remembered across restarts; `presetDirty`
	// says a dial has moved since.
	var presetDir = root +/+ "config/presets", instTag = ({ |i| if(i.isNil or: { i.isEmpty } or: { i == "live" }) { "" } { "-" ++ i } }
		.("SPACEDUB_INSTANCE".getenv));
	var presetNamePath = root +/+ "state/preset" ++ instTag ++ ".txt";
	var presetName = "e1", presetDirty = false, cleanName, turned, tuning, writeTuning, sendPreset, loadPreset, changes, dealDial;
	// The station: two presets, one for the day and one for the night, and
	// every dial somewhere between them by the clock. See "the station"
	// below.
	var stationPath = root +/+ "state/station" ++ instTag ++ ".txt";
	var stOn = false, stDay = "", stNight = "", stA, stB, stRev = 0, stX = -1, stPeriod = 86400, stPeriodOf;
	var kindTime, kindRiddim, sendKinds, dialTable;
	// Between tracks (`x_between`): see "between tracks" below.
	var bassAt, bassKeys, bassWander, leanKeys, leanUp, leanDraws, leanCounts, leanChoose, leanValue, leanX, leanSkip, leanCentre, leanCompute, leanPut, leanMoved,
		riddimDials, leanNow, leanClear, leanForget, leanTook;
	var wandKeys, wandSome, wandDraws, wandPlace, wandAt, wandX, wandCompute, wandTick, wandMap = IdentityDictionary.new;
	var wildKeys, wildCompute, poolKeys, poolWord, poolCompute;
	var leanMap = IdentityDictionary.new, leanHandAt = nil, leanHand = IdentitySet.new, leanCur = nil, leanDirty = false, leanText = "";
	var stSkip, stSnap, stFeel, stRead, stNightAt, stMix, stSetAll, stApply, stNow, stRestore, stWrite, stOff, sendStation;
	var tapeNames, tapePaths, tapeBufs, tapeDur = 0, tapeSeek = 0, tapeSeekAt = 0, tapePos = 0, tapeSynth;
	var stripNames, strips, stripGroup, fxGroup, retGroup, outGroup;
	var inBus, sendBus, fbBus, deskBus, levelBus, fx, room, deskOut;
	var params, order, values, preset, noSave;
	var add, addStrip, set, sendDesk, sendSpec, sendTape, save, release, hasSpring;
	var dbAmp, onDesk, momentary;
	// Two strips that are not the band's: the phone's microphone recordings
	// and the spoken headlines. See "Outside sound" in spec.md.
	var extraNames = [\mic, \news];
	var clips = (mic: [], news: [], newsAlt: []), clipPaths = (mic: [], news: [], newsAlt: []), setClips, clipDur;
	var clipSpots = IdentityDictionary.new, clipF0 = IdentityDictionary.new, spotsOf;
	var stripDefs;
	// The contemporary batch: a granular cloud beside the chamber, and a
	// tunnel (a pair of damped combs) across the echo's and the chamber's
	// returns. See "Contemporary dub" in spec.md.
	var cloud, cloudBuf, cloudAwake = false, cloudShifted = false, tunnels, ring, freezeSet, rumble;
	var gateOf, specPans, chops, resonator, glitch, glitchBuf, listenA, listenB, vocodeInst, chopNow = 1, widthNow = 1, tonesNow = [], moveNow = 0, sideNow = 1, holdNow = false, glitchOn = false;
	// New ground, batch 2: the chorus on the chord strips.
	var choruses;
	// New ground, batch 4: the gated room on the snare's strip, and its
	// level at full (set by measurement against the snare).
	var gateRoom, gateLevel = 3.0, gateReach = 0.1;
	// The drum bus (`x_drum_squash`, `x_drum_drive`, `x_drum_snap`): the
	// strips on it, and what a drum's loudest hits reach on the desk (the
	// snare's are 0.3 to 0.6 over the presets, the kick's 0.23 to 0.55),
	// which the bus's figures are set against.
	var drumNames = [\kick, \snare, \hat, \perc], drumBus, drumSynth, drumRef = 0.5;
	// The strips the kick pumps (`x_pump`).
	var pumped = [\stab, \skank, \organ, \melodica, \sigh, \horn, \drone];

	// Below -60 dB a level is off.
	dbAmp = { |db| if(db <= -59.9) { 0 } { db.dbamp } };

	params = IdentityDictionary.new;
	order = List.new;
	values = IdentityDictionary.new;
	noSave = IdentitySet.new;
	momentary = List.new;
	hasSpring = \SdSpring.asClass.notNil;
	if(hasSpring.not) {
		"DESK WARNING: SdSpring is not installed (scripts/build-dsp.sh). Using the stand-in spring.".postln;
	};

	// ---- tape files ----------------------------------------------------
	if(stemNames.every { |n| File.exists(tapeDir +/+ n ++ ".wav") }) {
		// "t" for tape: the band has a bass of its own.
		tapeNames = stemNames.collect { |n| ("t" ++ n).asSymbol };
	} {
		tapeNames = if(File.exists(tapeDir +/+ "mix.wav")) { [\tape] } { [] };
	};
	tapePaths = tapeNames.collect { |n|
		tapeDir +/+ (if(n == \tape) { "mix" } { n.asString.drop(1) }) ++ ".wav"
	};
	stripNames = bandNames ++ extraNames ++ tapeNames ++ [\room] ++ fxNames;

	// ---- saved tuning --------------------------------------------------
	// Two dials were turned over on 2026-12-28 ("Less synth" became Synth,
	// "Less melodic" became Melodic): a file from before names the old
	// ones. Every tuning file read goes through here, into a dictionary of
	// our own (the parser's would not take a new key).
	turned = { |y|
		var out = Dictionary.new;
		y.keysValuesDo { |k, v| out[k.asString] = v };
		[["feel_organic", "feel_synth"], ["feel_static", "feel_melodic"]].do { |p|
			var v = out.removeAt(p[0]);
			if(v.notNil and: { out[p[1]].isNil }) { out[p[1]] = ((1 - v.asFloat) * 10000).round / 10000 };
		};
		out;
	};
	preset = Dictionary.new;
	if(File.exists(presetPath)) {
		var y = presetPath.parseYAMLFile;
		if(y.isKindOf(Dictionary)) { preset = turned.(y) };
	};
	// The preset that was loaded when the engine last ran is the saved
	// tuning, where its file is still there: Reset goes back to it, and
	// not to config/desk.yaml under that preset's name.
	if(File.exists(presetNamePath)) {
		var n = File.readAllString(presetNamePath).toLower.select { |c| c.isAlphaNum or: { "-_ ".includes(c) } }
			.keep(24).stripWhiteSpace;
		var path = presetDir +/+ n ++ ".yaml", y;
		if(n.notEmpty) {
			presetName = n;
			if(File.exists(path)) { y = path.parseYAMLFile };
			if(y.isKindOf(Dictionary)) {
				preset = turned.(y);
			};
		};
	};

	last = Dictionary.new;
	if(File.exists(lastPath)) {
		var y = lastPath.parseYAMLFile;
		// Into a dictionary of our own: the parser's would not take a new
		// key ("Index out of range"), so a dial moved for the first time
		// was never remembered.
		if(y.isKindOf(Dictionary)) { last = turned.(y) };
	};
	writeLast = {
		var f;
		// state/ is not in the repo: on a fresh checkout it is not there.
		File.mkdir(root +/+ "state");
		f = File(lastPath, "w");
		if(f.isOpen) {
			f.write("# Where the dials were last left from the panel. Written by the engine,\n");
			f.write("# read when it starts, over config/desk.yaml. Reset in the panel empties it.\n");
			last.keys.asArray.sort.do { |k| f.write("%: %\n".format(k, last[k].asFloat.round(0.0001))) };
			f.close;
		};
	};

	// ---- parameters ----------------------------------------------------
	// `config/dials.tsv` is the one place a dial's range, resting value
	// and kind are written (the strips' own apart: fader, mute, hpf, pre,
	// sends, throws, ride). The browser engine builds its table from it.
	// Here its numbers are taken over the ones an `add` is called with,
	// and the log says "DIALS:" where the two differ or a dial is not in
	// the file. `/sd/dev/dials` posts the whole table.
	dialTable = IdentityDictionary.new;
	{
		var path = root +/+ "config/dials.tsv";
		if(File.exists(path)) {
			File.readAllString(path).split($\n).do { |line|
				var f = line.split($\t);
				if(line.notEmpty and: { line[0] != $# } and: { f.size == 5 }) {
					var flags = f[4].stripWhiteSpace.split($,);
					dialTable[f[0].stripWhiteSpace.asSymbol] = (lo: f[1].asFloat, hi: f[2].asFloat, def: f[3].asFloat,
						keep: flags.any { |x| x == "nosave" }.not,
						kind: if(flags.any { |x| x == "time" }) { 2 } { if(flags.any { |x| x == "riddim" }) { 1 } { 0 } },
						snap: flags.any { |x| x == "snap" });
				};
			};
		} { "DIALS: config/dials.tsv is not there: every dial is as the code has it, and none has a kind".postln };
	}.value;
	// add.(key, lo, hi, default, func, save): func gets the clipped value.
	add = { |key, lo, hi, def, func, keep = true|
		var v, saved = preset[key.asString], t = dialTable[key];
		if(t.notNil) {
			if((lo != t[\lo]) or: { hi != t[\hi] } or: { (def - t[\def]).abs > 1e-9 } or: { keep != t[\keep] }) {
				"DIALS: % is % to %, resting at %% in the code and % to %, resting at %% in config/dials.tsv, which wins".format(
					key, lo, hi, def, if(keep) { "" } { ", not saved" }, t[\lo], t[\hi], t[\def], if(t[\keep]) { "" } { ", not saved" }).postln;
			};
			lo = t[\lo]; hi = t[\hi]; def = t[\def]; keep = t[\keep];
		} {
			var k = key.asString;
			if((k.contains(".send_") or: { k.contains(".throw_") }
				or: { [".fader", ".mute", ".hpf", ".pre", ".ride"].any { |e| k.endsWith(e) } }).not and: { dialTable.notEmpty }) {
				"DIALS: % is not in config/dials.tsv".format(key).postln;
			};
		};
		v = def;
		if(keep and: { saved.notNil }) { v = saved.asFloat };
		// What the hand last left wins over the saved tuning.
		if(keep and: { last[key.asString].notNil }) { v = last[key.asString].asFloat };
		v = v.clip(lo, hi);
		params[key] = (lo: lo, hi: hi, def: def, func: func);
		order.add(key);
		values[key] = v;
		if(keep.not) { noSave.add(key) };
	};

	set = { |key, v|
		var p = params[key];
		if(p.notNil and: { v.isNumber } and: { v.isNaN.not }) {
			v = v.clip(p[\lo], p[\hi]);
			values[key] = v;
			p[\func].(v);
		};
	};

	// ---- SynthDefs -----------------------------------------------------
	// Three things on a strip are experiments, and each at its resting
	// value leaves the strip as it was:
	//   ride     a gain on the dry signal only, after the sends are taken:
	//            the conductor's, for a voice that recedes while its
	//            echoes stay
	//   t_duck, duckAmt   a short dip when the kick lands (the bass strips,
	//            and with `x_space_duck` the effects' returns and the room)
	//   shelf    a low shelf at 80 Hz, in dB (the bass strip)
	SynthDef(\sdStrip, { |in = 0, out = 0, busE = 0, busS = 0, busC = 0,
			fader = 1, mute = 0, hpf = 20, pre = 0, throwLvl = 1,
			sendE = 0, sendS = 0, sendC = 0, throwE = 0, throwS = 0, throwC = 0,
			ride = 1, t_duck = 0, duckAmt = 0, shelf = 0, phaser = 0, phRate = 0.18, phFb = 0, lvBus = 0, bal = 0, orbit = 0, orbSecs = 20, side = 0, gateBus = 0, exBus = 0, ex = 0, rip = 0|
		// (`orbit`, `x_stereo_move`: the strip drifts round its place, this
		// far either way, once in `orbSecs`.)
		var sig, filt, post, src, useHpf, preL, toDesk, lvTr,
			balNow = ((Lag.kr(bal.clip(-1, 1), 0.1) + (Lag.kr(orbit.clip(0, 1), 0.2) * SinOsc.kr(1 / orbSecs.max(1)))).clip(-1, 1) + 1) * 0.25pi;
		sig = In.ar(in, 2);
		// Where the strip sits between the speakers (`x_spread`): to one
		// side by `bal`, at equal power; in the middle, 0, each side is as
		// it came. Its sends go where it goes.
		sig = sig * (2.sqrt * [balNow.cos, balNow.sin]);
		// (`side`, `x_move_side`: what differs between the two sides is
		// more and less by this much, once round in 19 s. The organ's
		// strip, which the pad plays on. At 0 nothing is added.)
		sig = sig + ([1, -1] * (sig[0] - sig[1]) * 0.5 * Lag.kr(side.clip(0, 0.4), 0.2) * SinOsc.kr(1 / 19));
		// Down in 5 ms, held for 50, back over a fifth of a second.
		sig = sig * (1 - (EnvGen.kr(Env([0, 1, 1, 0], [0.005, 0.05, 0.2], [\lin, \lin, \sine]), t_duck) * duckAmt.clip(0, 0.68)));
		sig = BLowShelf.ar(sig, 80, 1, Lag.kr(shelf.clip(0, 6), 0.1));
		// Sweepable high-pass, 24 dB/oct. At the bottom of its range it
		// is switched out, so a bass strip keeps its lowest notes.
		hpf = Lag.kr(hpf.clip(20, 8000), 0.08);
		filt = BHiPass.ar(BHiPass.ar(sig, hpf, 1 / 0.541), hpf, 1 / 1.307);
		useHpf = Lag.kr(hpf > 21, 0.05);
		sig = (filt * useHpf) + (sig * (1 - useHpf));
		// A phaser on the strip (an experiment: `x_phase_*`): six all-pass
		// stages swept by a slow LFO, a quarter turn apart on the two
		// sides so it moves across the stereo, mixed half and half with
		// the dry signal. At 0 the strip is as it was.
		//
		// `phFb` is feedback: the end of the chain fed back to its start,
		// which turns the gentle humps between the notches into peaks that
		// ring as they sweep. A loop of all-passes cannot be closed here
		// (the server would put a block of delay in it, and that is a comb,
		// not a phaser), so the closed loop is worked out instead. With g
		// the feedback and A the six stages, the fed-back chain is
		// A / (1 - gA): the six stages as they are, then a filter with the
		// stages' six zeros and the loop's six poles, which are known
		// exactly (the sixth roots of g, each through one stage's map). Two
		// first-order sections and two second-order ones. The mix is then
		// (1 + A) / (1 - gA), scaled by the root of (1 - g) so that noise
		// comes out as loud as with no feedback: the notches stay where
		// they were and as deep. The peaks are 8 dB over the dry strip at
		// the most (g = 0.7), against 3 without. At 0 the chain is switched
		// past the filter and is exactly as it was.
		{
			// (`rip`, `x_listen_ripple`: the bass's level, which moves the
			// notches up by as much as a third of their place. At 0 they
			// are where they were.)
			var ripK = 1 + (0.35 * rip.clip(0, 1));
			var rate = phRate.clip(0.02, 4), lfo = SinOsc.ar(rate, [0, 0.5pi]);
			var k = (pi * lfo.linexp(-1, 1, 350, 2600) * ripK / SampleRate.ir).tan, ap = sig;
			var g = Lag.kr(phFb.clip(0, 0.7), 0.1), fbOn = g > 0.0005, r = g.max(0.000001) ** (1 / 6);
			// The same sweep at control rate, for the loop's coefficients.
			var kk = (pi * SinOsc.kr(rate, [0, 0.5pi]).linexp(-1, 1, 350, 2600) * ripK / SampleRate.ir).tan, res;
			k = (k - 1) / (k + 1);
			kk = (kk - 1) / (kk + 1);
			6.do { ap = FOS.ar(ap, k, 1, k.neg) };
			res = FOS.ar(ap, 1 / (1 - (r * kk)), kk / (1 - (r * kk)), (r - kk) / (1 - (r * kk)));
			res = FOS.ar(res, 1 / (1 + (r * kk)), kk / (1 + (r * kk)), (kk + r).neg / (1 + (r * kk)));
			// The poles at a sixth and a third of a turn, with their mirrors.
			[0.5, -0.5].do { |c|
				var a0 = 1 - (2 * r * kk * c) + (r * r * kk * kk);
				var a1 = 2 * ((kk * (1 + (r * r))) - (r * c * (1 + (kk * kk))));
				var a2 = (kk * kk) - (2 * r * kk * c) + (r * r);
				res = SOS.ar(res, 1 / a0, (2 * kk) / a0, (kk * kk) / a0, a1.neg / a0, a2.neg / a0);
			};
			ap = 2.collect { |i| Select.ar(fbOn, [ap[i], res[i]]) };
			g = g * fbOn;
			sig = sig + ((((sig + (ap * (1 + g))) * 0.7 * (1 - g).sqrt) - sig) * Lag.kr(phaser.clip(0, 1), 0.1));
		}.value;
		post = sig * Lag.kr(fader.clip(0, 4), 0.03) * Lag.kr(1 - mute.clip(0, 1), 0.008);
		// Sends follow the fader and the mute, unless the strip is "pre".
		preL = Lag.kr(pre.clip(0, 1), 0.03);
		src = (sig * preL) + (post * (1 - preL));
		toDesk = post * Lag.kr(ride.clip(0, 1), 0.06);
		Out.ar(out, toDesk);
		// (What the kick's and the three bass strips put on the desk, beside
		// it, for the glitch catch to leave alone: `x_glitch_spare`.)
		Out.ar(exBus, toDesk * ex);
		// How open the strip is (its mute and the conductor's ride, not
		// its fader), for the machines that listen to what comes into it:
		// they hear nothing of a strip that is cut or faded out.
		Out.kr(gateBus, Lag.kr(1 - mute.clip(0, 1), 0.008) * Lag.kr(ride.clip(0, 1), 0.06));
		// What the strip puts on the desk, for its meter on the board
		// (main.scd reads the bus with the other meters). Heard by nothing.
		// It is read ten times a second, so it is the peak of the tenth of
		// a second before (a hat between two readings is not missed, as
		// the browser engine's is not), over a fall of 0.3 s.
		// (The reading is latched by a control-rate trigger. It was an
		// audio-rate impulse one sample long read once a control block,
		// which is seen only if it lands on that sample: the latch never
		// fired and every strip's meter on the board stood at nought from
		// the engine's start of 2026-12-29 after 15:44. The peak is put
		// back to the signal one sample after the block's reading is
		// taken, so nothing between two readings is lost.)
		lvTr = Impulse.kr(10);
		Out.kr(lvBus, Latch.kr(A2K.kr(Peak.ar(Amplitude.ar(max(toDesk[0].abs, toDesk[1].abs), 0.0005, 0.3), T2A.ar(lvTr, 1))), lvTr));
		Out.ar(busE, src * Lag.kr((sendE + (throwE.clip(0, 1) * throwLvl)).clip(0, 2), 0.02));
		Out.ar(busS, src * Lag.kr((sendS + (throwS.clip(0, 1) * throwLvl)).clip(0, 2), 0.02));
		Out.ar(busC, src * Lag.kr((sendC + (throwC.clip(0, 1) * throwLvl)).clip(0, 2), 0.02));
	}).add;

	// Tape echo. One head, mono. In the loop: the delay, a high-pass and a
	// low-pass so each repeat gets thinner and darker, a DC blocker, and
	// saturation. Small signals go round at exactly `fb`, so above 1 the
	// loop grows until the saturation holds it: the level it settles at
	// is set by the drive. Moving the time bends the pitch of what is in
	// the loop, as moving a tape head does.
	SynthDef(\sdEcho, { |inBus = 0, fbBus = 0, out = 0, time = 0.31, fb = 0.55,
			runaway = 0, runFb = 1.5, loHz = 220, hiHz = 2800, drive = 2,
			wow = 0.3, flutter = 0.3, inHpf = 180, smear = 0.4, width = 0.5, head2 = 0, ratio2 = 1.3333, shift = 0,
			pingpong = 0, age = 0, t_snag = 0, snagAmt = 0, cross = 1, ghostAmt = 1, t_ghost = 0, ghostLen = 1, ghostBus = 0|
		var in, loop, g, t, mod, d, wide, d2, h2, mix, pp, dR, snag, old, sides, over, gh;
		sides = In.ar(inBus, 2) + InFeedback.ar(fbBus, 2);
		// 12 dB of gain into the soft clip: the sends hit the machine hard.
		in = (HPF.ar((sides[0] + sides[1]) * 0.5, inHpf.clip(20, 2000)) * 4).tanh;
		loop = LocalIn.ar(2);
		// Ping-pong (`echo.pingpong`): a second head that hears the first
		// and is on the right, and the loop closed through it, so a repeat
		// is left, then right, then left. The second is 12% duller. By the
		// dial the loop is that one and not the single head's; at 0 it is
		// the single head's, as it was.
		pp = Lag.kr(pingpong.clip(0, 1), 0.1);
		loop = loop[0] + ((loop[1] - loop[0]) * pp);
		// The first repeat on the other side (`echo.pingpong_cross`, from
		// 0.3 of the ping-pong up and all of it at 0.6): what of the send
		// is on the left goes to the second head, the one on the right,
		// so a hit on the left is answered from the right first. How far
		// left the send is, is read from how loud its two sides are.
		sides = Amplitude.ar(sides, 0.005, 0.05);
		over = in * ((pp - 0.3) / 0.3).clip(0, 1) * cross.clip(0, 1)
			* (1.6 * (sides[0] - sides[1]) / (sides[0] + sides[1] + 0.00001)).clip(0, 1);
		in = in - over;
		g = Lag.kr(fb.clip(0, 1.3).max(runaway.clip(0, 1) * runFb.clip(0, 2)), 0.08);
		t = Lag2.kr(time.clip(0.03, 2), smear.clip(0.01, 3));
		// (A snag of the tape, `x_tape_age`: the head falls behind by
		// `snagAmt` seconds over 90 ms and catches up in 50, so the pitch
		// dips and comes back.)
		snag = EnvGen.kr(Env([0, 1, 0], [0.09, 0.05]), t_snag) * snagAmt.clip(0, 0.05);
		t = t + snag;
		mod = 1 + (LFNoise2.kr(0.6) * 0.004 * wow) + (SinOsc.kr(0.9) * 0.0015 * wow)
			+ (LFNoise2.kr(11) * 0.0008 * flutter);
		// LocalIn is one control block late: take that off the delay.
		d = DelayC.ar(in + (loop * g), 2.6, ((t * mod) - ControlDur.ir).clip(0.005, 2.5));
		// A second playback head on the same tape (`echo.head2`), further
		// along or nearer. It is heard and not fed back, so the loop's
		// gain is what it was.
		d2 = DelayC.ar(in + (loop * g), 2.6, ((t * Lag2.kr(ratio2.clip(0.25, 2), 0.3) * mod) - ControlDur.ir).clip(0.005, 2.5));
		d2 = LPF.ar(HPF.ar(d2, loHz.clip(20, 2000)), hiHz.clip(300, 12000));
		d2 = Sanitize.ar((LeakDC.ar(d2, 0.999) * drive.clip(1, 16)).tanh / drive.clip(1, 16));
		d = LPF.ar(HPF.ar(d, loHz.clip(20, 2000)), hiHz.clip(300, 12000));
		// A frequency shifter in the loop (`echo.shift_hz`): every repeat
		// comes back some Hertz higher or lower than the one before, so a
		// few Hertz is a slow barber-pole drift and twenty is a spiral of
		// tones that are no longer harmonics of anything. Single sideband:
		// two chains of four all-passes whose outputs are a quarter turn
		// apart from about 100 Hz up (Olli Niemitalo's coefficients), each
		// multiplied by one of a pair of oscillators a quarter turn apart.
		// A shift down would walk the repeats into the sub, so what is
		// shifted is high-passed at 140 Hz. At 0 the loop is switched past
		// all of it and is exactly as it was.
		{
			var hz = Lag.kr(shift.clip(-40, 40), 0.1), on = Lag.kr(shift.abs > 0.05, 0.05);
			var ya = d, yb = d, sh;
			[0.6923878, 0.9360654322959, 0.9882295226860, 0.9987488452737].do { |a| ya = SOS.ar(ya, a * a, 0, -1, 0, a * a) };
			ya = Delay1.ar(ya);
			[0.4021921162426, 0.8561710882420, 0.9722909545651, 0.9952884791278].do { |a| yb = SOS.ar(yb, a * a, 0, -1, 0, a * a) };
			sh = (ya * SinOsc.ar(hz, 0.5pi)) + (yb * SinOsc.ar(hz, 0));
			sh = HPF.ar(sh, 140);
			d = d + ((sh - d) * on);
		}.value;
		d = LeakDC.ar(d, 0.999);
		drive = drive.clip(1, 16);
		d = (d * drive).tanh / drive;
		dR = DelayC.ar(d + over, 2.6, (t * mod).clip(0.005, 2.5));
		dR = LPF.ar(HPF.ar(dR, loHz.clip(20, 2000)), (hiHz.clip(300, 12000) * 0.88));
		dR = Sanitize.ar((LeakDC.ar(dR, 0.999) * drive).tanh / drive);
		LocalOut.ar([d, dR]);
		d = Sanitize.ar(d);
		// The backwards ghost (`x_tape_ghost`, a part of the tape's age):
		// the last `ghostLen` seconds the loop played, read backwards (a
		// delay that grows two seconds a second) into the chamber, 12 dB
		// down at full, in over 30 ms and out over 30. The sequencer
		// starts one half a bar before a throw into the echo.
		gh = DelayC.ar(d, 4.3, Sweep.ar(t_ghost, 2).clip(0, 4.25))
			* EnvGen.kr(Env([0, 1, 1, 0], [0.03, (ghostLen.clip(0.1, 2.1) - 0.06), 0.03]), t_ghost)
			* Lag.kr(0.25 * age.clip(0, 1) * ghostAmt.clip(0, 1), 0.1);
		Out.ar(ghostBus, gh ! 2);
		// The loop is mono, and its repeats sat dead centre on the bass
		// and the snare. Two short allpasses, different on each side,
		// spread them. The master makes everything below 100 Hz mono.
		wide = [AllpassN.ar(d, 0.05, 0.0113, 0.04), AllpassN.ar(d, 0.05, 0.0171, 0.04)];
		// With the second head up, the first leans left and the second
		// sits right: two rhythms, one in each ear.
		h2 = Lag.kr(head2.clip(0, 1), 0.1);
		mix = (d ! 2) + ((wide - d) * Lag.kr(width.clip(0, 1), 0.1));
		// (The ping-pong takes the place of the first head's sound only:
		// the second head is heard over either.)
		mix = mix * [1, 1 - (h2 * 0.6)];
		mix = (mix * (1 - pp)) + ([d, dR] * 1.4 * pp);
		mix = mix + ([0.25, 1] * d2 * h2);
		// (The tape's age: the right side up to a fifth duller.)
		old = Lag.kr(age.clip(0, 1), 0.1);
		mix = [mix[0], mix[1] + ((LPF.ar(mix[1], hiHz.clip(300, 12000) * 0.8) - mix[1]) * old)];
		Out.ar(out, mix);
	}).add;

	// Spring. The tank is Faust (dsp/SdSpring.dsp). Here: the send
	// high-pass, the drive into the tank, the strike, and the return tone.
	// A strike is what kicking the tank does: a thump and a rattle straight
	// into the springs, past the send filter.
	SynthDef(\sdSpring, { |inBus = 0, fbBus = 0, out = 0, decay = 2.5, bright = 0.3,
			wobble = 0.5, inHpf = 200, drive = 1.4, lpf = 5000, t_strike = 0, strikeLvl = 0.3|
		var in, strike, env, x, sig;
		in = In.ar(inBus, 2) + InFeedback.ar(fbBus, 2);
		in = HPF.ar((in[0] + in[1]) * 0.5, inHpf.clip(20, 2000));
		env = EnvGen.ar(Env.perc(0.0005, 0.045, 1, -6), t_strike);
		strike = env * (LPF.ar(WhiteNoise.ar, TRand.kr(900, 2200, t_strike))
			+ SinOsc.ar(TRand.kr(70, 110, t_strike), 0, 0.7)) * strikeLvl * 8;
		drive = drive.clip(1, 16);
		x = ((in * drive * 4) + strike).tanh;
		sig = if(hasSpring) {
			\SdSpring.asClass.ar(x, decay.clip(0.3, 8), bright.clip(0, 1), wobble.clip(0, 1));
		} {
			// Stand-in: a few allpass chains in a damped comb.
			var fbk = LocalIn.ar(2), y;
			y = x + (fbk * (0.001 ** (0.05 / decay.clip(0.3, 8))).neg);
			8.do { |i| y = AllpassN.ar(y, 0.01, [0.0021, 0.0023] * (1 + (i * 0.13)), 0.02) };
			y = LPF.ar(DelayN.ar(y, 0.1, [0.041, 0.056] - ControlDur.ir), 4500);
			LocalOut.ar(y);
			y;
		};
		sig = LPF.ar(sig, lpf.clip(500, 12000));
		Out.ar(out, Sanitize.ar(sig));
	}).add;

	// Chamber: long and dark, for the far distance.
	SynthDef(\sdChamber, { |inBus = 0, fbBus = 0, out = 0, time = 3, damp = 0.7,
			size = 3, predelay = 0.04, inHpf = 250, lpf = 2500|
		var in, sig;
		in = In.ar(inBus, 2) + InFeedback.ar(fbBus, 2);
		in = (HPF.ar(in, inHpf.clip(20, 2000)) * 4).tanh;
		in = DelayN.ar(in, 0.25, predelay.clip(0, 0.25));
		sig = JPverb.ar(in, time.clip(0.3, 30), damp.clip(0, 1), size.clip(0.5, 5),
			0.707, 0.12, 0.7, 1, 0.9, 0.5, 400, 2500);
		sig = LPF.ar(sig, lpf.clip(300, 12000));
		Out.ar(out, Sanitize.ar(sig));
	}).add;

	// The tunnel (`x_tunnel`): a pair of damped feedback combs across an
	// effect's return, one a side and of different lengths, so that a flat wash
	// comes back as if down a concrete pipe. It works on the return's bus
	// in place, after the effect and before the return's strip.
	//   tune 0 to 0.5    a cavity of a fixed size, 42 ms down to 14
	//   tune 0.5 to 0.75 tuned to the riddim: two octaves over its root
	//   tune above 0.75  three octaves over, with the fifth on the right
	// Only what is above 160 Hz goes into it, and only its ringing is added
	// to the return: the return itself is as it was, and under 160 Hz
	// nothing is added. (Taking the return's top out to put the combed top
	// in its place was tried first: a filter steep enough to keep the comb
	// out of the sub turns the phase so far that the two do not cancel, and
	// the comb's peaks moved off their pitches.) The ringing is added at a
	// level that leaves the return within 2 dB of what it was. The return
	// is split in two at 160 Hz and put together again (all of it as
	// soon as the dial is off nought: mixed in by the dial's first
	// twentieth, as it once was, the return and its turned self cancelled
	// at 160 Hz with the dial at 2.5%): that changes no level but turns its
	// phase as the comb's input is turned, so that the ringing lands on its
	// pitches and not a quarter-tone over them. In the loop
	// a one-pole low-pass, a DC blocker and a soft clip, and the feedback is
	// never over 0.77, so it rings and cannot take off. The loop is one
	// control block late, which is taken off the delay, with the low-pass's
	// own delay; a comb too short for that plays an octave down. At 0 the
	// synth pauses itself and the bus is not touched. It pauses a second
	// and a half after its input is closed, as the rumble does, so that the
	// combs are empty by then: paused full, they played what they held, in
	// the old key, when the dial next came up.
	// (`rip`, `x_listen_ripple`: the bass's level, which opens the loop's
	// low-pass as 15% more of `tune` would and leaves the tuning alone.)
	SynthDef(\sdTunnel, { |bus = 0, mix = 0, tune = 0.35, rootHz = 49, rip = 0|
		var in = In.ar(bus, 2), m = Lag.kr(mix.clip(0, 1), 0.1), t = tune.clip(0, 1);
		var off = (m <= 0.0001) * (mix <= 0.0001);
		var x = HPF.ar(HPF.ar(in, 160), 160), fb = (0.35 + (0.42 * m)).min(0.77), lpHz = 1800 + (1700 * (t + (0.15 * rip.clip(0, 1))));
		var fixed = 0.042 * ((14 / 42) ** (t * 2).min(1));
		var hz = rootHz.clip(30, 80) * Select.kr(t > 0.75, [4, 8]);
		var hzs = [hz, hz * Select.kr(t > 0.75, [1.013, 1.5])], times, loop, y, d;
		var split = LPF.ar(LPF.ar(in, 160), 160) + x;
		hzs = hzs * (1 - ((hzs > 620) * 0.5));
		// (Untuned, the two pipes are a ninth apart in length; tuned, a
		// little over a hundredth, and they beat.)
		times = Select.kr(t >= 0.5, [[fixed, fixed / 1.11], hzs.reciprocal]);
		times = Lag.kr(times, 0.2);
		loop = LocalIn.ar(2);
		y = (x * Lag.kr(mix > 0.0001, 0.02)) + (loop * fb);
		d = DelayC.ar(y, 0.06, (times - (1 / (2pi * lpHz)) - ControlDur.ir).clip(SampleDur.ir * 2, 0.05));
		d = OnePole.ar(d, exp(-2pi * lpHz * SampleDur.ir));
		d = LeakDC.ar(d, 0.999).tanh;
		LocalOut.ar(d);
		PauseSelf.kr(off * (Sweep.kr(off) > 1.5));
		ReplaceOut.ar(bus, in + ((split - in) * ((m - 0.0001) * 2000).clip(0, 1)) + (Sanitize.ar(loop * fb) * m * 0.6));
	}).add;

	// The ring modulator (`x_ring`, `x_ring_tune`): the echo's return
	// multiplied by a sine, so that the repeats turn to metal and the dry
	// band is as it was. It works on the return's bus in place, after the
	// echo and its tunnel (whose ringing it has too) and before the return's
	// strip.
	//   tune under 0.5   a sine of a fixed pitch, 180 Hz up to 900
	//   tune from 0.5    tuned to the riddim: three octaves over its root
	// Only what is above 200 Hz is multiplied. The return is split in two
	// at 200 Hz and put together again (all of it as soon as the dial
	// is off nought, as the tunnel does); the bottom half is left as it is, and the
	// top half is mixed with the multiplied top by the cosine and the sine
	// of an angle that goes by the root of the dial, as the chorus's does,
	// but to a quarter of a turn: at 100% the top of the return is all
	// multiplied and none of it is as it was. The sine's pitch is lagged a
	// fifth of a second, as the tunnel's times are.
	// What comes out of the multiplying is high-passed at 160 Hz four times
	// over (48 dB an octave). A ring modulator puts out the sum and the
	// difference of its two pitches, and the difference falls anywhere,
	// into the subwoofer too: that filter is what keeps the effect from
	// adding anything under 160 Hz, and it is not to be taken out. At 0 the
	// synth pauses itself and the bus is not touched; it pauses a second and
	// a half after its input is closed, as the tunnel does.
	// (Not `sdRing`: that is the name of the Mark's thirty seconds in
	// main.scd. With the two under one name this one took its place, and
	// every clip of a Mark from 2026-12-29, 14:38, was thirty seconds of
	// nothing.)
	SynthDef(\sdRingMod, { |bus = 0, mix = 0, tune = 0, rootHz = 49|
		var in = In.ar(bus, 2), m = Lag.kr(mix.clip(0, 1), 0.1), t = tune.clip(0, 1);
		var off = (m <= 0.0001) * (mix <= 0.0001);
		var x = HPF.ar(HPF.ar(in, 200), 200), split = LPF.ar(LPF.ar(in, 200), 200) + x;
		var hz = Lag.kr(Select.kr(t >= 0.5, [180 * (5 ** (t * 2).min(1)), rootHz.clip(30, 80) * 8]), 0.2);
		var th = m.sqrt * 0.5pi, wet = x * SinOsc.ar(hz);
		// The difference tones kept out of the sub: see above.
		4.do { wet = HPF.ar(wet, 160) };
		PauseSelf.kr(off * (Sweep.kr(off) > 1.5));
		ReplaceOut.ar(bus, in + ((split - in) * ((m - 0.0001) * 2000).clip(0, 1)) + (x * (th.cos - 1)) + (Sanitize.ar(wet) * th.sin));
	}).add;

	// The cloud (`x_cloud`): a granular delay beside the chamber. It hears
	// what the chamber is sent and comes back on the chamber's return, so
	// the chamber's fader, high-pass and duck are its own too. The last two
	// seconds are kept in a buffer, and four grains at a time are read from
	// it: 80 to 240 ms each under a Hann window, from somewhere up to 1.6 s
	// back, each at its own place across the stereo.
	//   pitch below 0.35   some grains at half speed, an octave down
	//   pitch 0.35 to 0.65 as it was, three grains in ten backwards
	//   pitch above 0.65   some an octave up, some a fifth
	// `freeze` stops the writing, so the grains go on turning over what was
	// last heard. Nothing under 180 Hz goes in or comes out, and nothing
	// over 5.5 kHz comes out. Half way up it is about as loud as the chamber
	// is for the same send, and all the way up 6 dB over it. At 0 the synth
	// pauses itself.
	// `shift` is the conductor's (`cloud.shift`, the held chord that leads a
	// key change, `x_hold_key`): every grain is played that many semitones
	// away, so that what the frozen cloud holds is moved whole to another
	// key. At 0 every grain's speed is what it was.
	SynthDef(\sdCloud, { |inBus = 0, fbBus = 0, out = 0, buf = 0, level = 0, pitch = 0.5, freeze = 0, shift = 0|
		var lv = Lag.kr(level.clip(0, 1), 0.2), frames = BufFrames.kr(buf), secs = frames / SampleRate.ir;
		var in = In.ar(inBus, 2) + InFeedback.ar(fbBus, 2), x = (HPF.ar((in[0] + in[1]) * 0.5, 180) * 4).tanh;
		var run = 1 - freeze.clip(0, 1).round, wr = Phasor.ar(0, run, 0, frames), p = pitch.clip(0, 1);
		var down = ((0.35 - p) / 0.35).clip(0, 1) * 0.7, up = ((p - 0.65) / 0.35).clip(0, 1);
		var mid = (p >= 0.35) * (p <= 0.65), sig;
		// (Frozen, the write head stands still and puts back what is there.)
		BufWr.ar(Select.ar(K2A.ar(run), [BufRd.ar(1, buf, wr, 1, 1), x]), buf, wr);
		sig = Mix(4.collect { |i|
			var trig = Impulse.ar(1 / 0.24, i / 4);
			var dur = TRand.ar(0.08, 0.24, trig), u = TRand.ar(0, 1, trig), off = TRand.ar(0.05, 1.6, trig);
			var rate = 1 - ((u < down) * 0.5) + ((u >= down) * (u < (down + (up * 0.45))))
				+ ((u >= (down + (up * 0.45))) * (u < (down + (up * 0.7))) * 0.5) - (mid * (u > 0.7) * 2);
			rate = rate * (2 ** (Lag.kr(shift.clip(-7, 7), 0.05) / 12));
			// A grain never reads across the write head: forwards it starts
			// far enough back, backwards not too far.
			off = Select.ar(rate < 0, [off.max((dur * rate) + 0.03), off.min(1.45)]);
			GrainBuf.ar(2, trig, dur, buf, rate, ((wr / frames) - (off / secs)).wrap(0, 1), 2, TRand.ar(-0.85, 0.85, trig));
		});
		sig = LPF.ar(HPF.ar(HPF.ar(sig, 180), 180), 5500) * lv * 2.8;
		PauseSelf.kr((lv <= 0.0001) * (level <= 0.0001));
		Out.ar(out, Sanitize.ar(sig));
	}).add;

	// Kick rumble (`x_rumble`): a cavernous, sidechained dark techno rumble
	// in place on the kick strip's input bus, ahead of its fader/mute/HPF.
	// Feeds the kick's low-mid body (55-420 Hz) into two allpass diffusers
	// and a prime-spaced stereo damped delay tank (67.3 ms / 89.7 ms),
	// soft-saturated and strictly band-limited (52-250 Hz), then ducked
	// hard on every kick transient so it swells in the pocket between beats.
	// At 0 the synth pauses itself and leaves the kick bus untouched. It
	// pauses a second and a half after its input is closed, so that the
	// tank is empty by then: a paused synth keeps what is in its delays,
	// and would play it when the dial next came up.
	SynthDef(\sdRumble, { |bus = 0, mix = 0, t_duck = 0|
		var in = In.ar(bus, 2), m = Lag.kr(mix.clip(0, 1), 0.1);
		var off = (m <= 0.0001) * (mix <= 0.0001);
		var x = LPF.ar(HPF.ar((in[0] + in[1]) * 0.5, 55), 420) * Lag.kr(mix > 0.0001, 0.02);
		var diff, loop, fb = (0.38 + (0.34 * m)).min(0.72), drive = 1.8 + (2.4 * m), d, duck, wet;
		diff = AllpassN.ar(x, 0.03, 0.0137, 0.09);
		diff = AllpassN.ar(diff, 0.03, 0.0231, 0.09);
		loop = LocalIn.ar(2);
		d = DelayC.ar([diff, diff] + (loop * fb), 0.12, [0.0673, 0.0897] - ControlDur.ir);
		d = LPF.ar(HPF.ar(d, 52), 250);
		d = (LeakDC.ar(d, 0.999) * drive).tanh / drive;
		LocalOut.ar(d);
		duck = 1 - (EnvGen.kr(Env([0, 1, 1, 0], [0.004, 0.065, 0.17], [\lin, \lin, \sine]), t_duck) * 0.92);
		wet = LPF.ar(HPF.ar(Sanitize.ar(d), 52), 250) * duck * m * 0.9;
		PauseSelf.kr(off * (Sweep.kr(off) > 1.5));
		ReplaceOut.ar(bus, in + wet);
	}).add;

	// The chorus (`x_chorus`, `x_chorus_kind`): one effect in three kinds, in
	// place on a chord strip's input bus ahead of the strip, so that the
	// strip's fader, mute, high-pass and sends have it too. One synth each
	// for the stab, the skank, the organ (which carries the pad) and the
	// melodica.
	//   kind under a third   chorus: one delay line a side, 7 to 12 ms,
	//                        swept at 0.3 Hz on the left and 0.5 on the right
	//   kind to two thirds   ensemble: three lines a side a third of a turn
	//                        apart, 6 ms moved at two rates at once (0.9 ms
	//                        at 0.6 Hz, 0.08 ms at 6 Hz), the right side's a
	//                        sixth of a turn from the left's: a string machine
	//   kind above           flanger: one line a side, 1 to 5 ms and back
	//                        over eight bars of the riddim (`bar` is a bar in
	//                        seconds, from the sequencer), the right side a
	//                        quarter turn behind, with feedback of 0.6 of
	//                        the dial
	// Only what is above 160 Hz goes through it. The strip is split in two
	// at 160 Hz and put together again (all of it as soon as the dial
	// is off nought, as the tunnel does); the bottom half is left as it is, and the
	// top half is mixed with the delayed top (high-passed once more on its
	// way into the lines: without that a tone at 100 Hz lost a decibel and
	// a half to the ensemble) by the cosine and the sine of
	// an eighth of a turn at the most, so that noise comes out as loud as it
	// went in: at 100% the dry and the delayed are equal. The angle goes by
	// the root of the dial, so that the delayed copy is 15 dB under the dry
	// at 5%, 9 under at 20%, 5 under at 45% and level with it at 100%: in a
	// straight line 20% was 16 dB under, which is next to nothing. The three lines of
	// the ensemble are each brought down by the root of three, and the
	// flanger's line by what its feedback adds, for the same reason. The
	// loudest a steady tone can come out is 3 dB over what went in with the
	// chorus, 5.7 with the ensemble and 6.5 with the flanger, all at 100%.
	// The flanger's loop is inside `CombC`, a sample at a time, so its
	// shortest delay is not a control block long: the decay time asked for
	// is the one that makes the loop's gain what is wanted, whatever the
	// delay. At 0 the synth pauses itself and the bus is not touched; it
	// pauses a second and a half after its input is closed, as the tunnel
	// does, so that the lines are empty by then.
	SynthDef(\sdChorus, { |bus = 0, mix = 0, kind = 0, bar = 2.5|
		var in = In.ar(bus, 2), m = Lag.kr(mix.clip(0, 1), 0.1);
		var off = (m <= 0.0001) * (mix <= 0.0001);
		var x = HPF.ar(HPF.ar(in, 160), 160), split = LPF.ar(LPF.ar(in, 160), 160) + x;
		var k = (kind.clip(0, 1) * 3).floor.min(2);
		var isC = Lag.kr(k < 0.5, 0.2), isE = Lag.kr((k > 0.5) * (k < 1.5), 0.2), isF = Lag.kr(k > 1.5, 0.2);
		var g = (m * isF * 0.6).clip(0, 0.6), th = m.sqrt * 0.25pi, feed = HPF.ar(x, 160) * Lag.kr(mix > 0.0001, 0.02);
		var w0 = 1 + (isE * (3.sqrt.reciprocal - 1)), w12 = isE * 3.sqrt.reciprocal;
		var wet = 2.collect { |c|
			var ens = 3.collect { |i|
				var ph = 2pi * ((i / 3) + (c / 6));
				0.006 + (SinOsc.kr(0.6, ph) * 0.0009) + (SinOsc.kr(6, ph) * 0.00008);
			};
			var cho = 0.0095 + (SinOsc.kr([0.3, 0.5][c]) * 0.0025);
			var fla = 0.001 * (5 ** ((SinOsc.kr((bar.clip(0.5, 8) * 8).reciprocal, c * 0.5pi) + 1) * 0.5));
			var t0 = (cho * isC) + (ens[0] * isE) + (fla * isF);
			// A loop gain of g: 60 dB down in log(0.001) / log(g) trips.
			var first = CombC.ar(feed[c], 0.02, t0, t0 * (0.001.log / g.max(0.000001).log));
			var rest = DelayC.ar(feed[c], 0.02, ens[1]) + DelayC.ar(feed[c], 0.02, ens[2]);
			((first * w0) + (rest * w12)) * (1 - (g * g)).sqrt;
		};
		PauseSelf.kr(off * (Sweep.kr(off) > 1.5));
		ReplaceOut.ar(bus, in + ((split - in) * ((m - 0.0001) * 2000).clip(0, 1)) + (x * (th.cos - 1)) + (Sanitize.ar(wet) * th.sin));
	}).add;

	// The gated room (`x_gate`): the snare of the 1980s, and of the On-U
	// desk. In place on the snare strip's input bus ahead of the strip (the
	// clap is on that strip too), so the strip's fader, mute and sends have
	// it. A short dense room: the two sides summed, two all-pass diffusers,
	// then four combs a side that die away in 0.4 s (29.7 to 46.1 ms, the
	// two sides' apart, so it is wide). It is heard only while the gate is
	// open: the sequencer opens it on a backbeat (`t_open`, as the kick's
	// duck is sent), it is held open for 120 ms with the dial just up and
	// 250 ms at full, and then shut in 20 ms. Nothing under 200 Hz goes in
	// or comes out. The level goes by the root of the dial (`gateLevel` at
	// full, set by measurement against the snare). The whole dial is what
	// its first tenth was (`gateReach`; 2026-12-30, Eli: "way too strong. i
	// sorta like it at 1% ... scale our current 0-10% out to 100"), for the
	// level and for how long it is open. At 0 the synth pauses
	// itself and the bus is not touched; it pauses a second and a half
	// after its input is closed, so that the room is empty by then.
	SynthDef(\sdGate, { |bus = 0, mix = 0, t_open = 0|
		var in = In.ar(bus, 2), m = Lag.kr(mix.clip(0, 1), 0.1);
		var off = (m <= 0.0001) * (mix <= 0.0001);
		var x = HPF.ar(HPF.ar((in[0] + in[1]) * 0.5, 200), 200) * Lag.kr(mix > 0.0001, 0.02);
		var env = EnvGen.ar(Env([0, 1, 1, 0], [0.002, 0.12 + (0.13 * m * gateReach), 0.02]), t_open);
		var diff = AllpassN.ar(AllpassN.ar(x, 0.02, 0.0047, 0.05), 0.02, 0.0113, 0.05);
		var wet = [[0.0297, 0.0371, 0.0411, 0.0437], [0.0313, 0.0353, 0.0397, 0.0461]].collect { |ts|
			ts.collect { |t| CombN.ar(diff, 0.06, t, 0.4) }.sum * 0.25;
		};
		wet = HPF.ar(HPF.ar(Sanitize.ar(wet), 200), 200) * env * (m * gateReach).sqrt * gateLevel;
		PauseSelf.kr(off * (Sweep.kr(off) > 1.5));
		ReplaceOut.ar(bus, in + wet);
	}).add;

	// The drum bus (`x_drum_squash`, `x_drum_drive`, `x_drum_snap`): the
	// kick's, the snare's (which has the clap), the hat's and the hand
	// drums' (which has the machine percussion) strips go to a bus of
	// their own on the way to the desk, and through one drive and one
	// compressor there, as the drums of a hip hop record are. The strips
	// are as they were, their sends too.
	//   drive    into a soft clip whose knee is at the loudest hits, up to
	//            15.6 dB harder, and brought back down by six tenths of
	//            that: at full the quiet is 6.2 dB up and a hit at the
	//            reference 9.4 dB down, with a flat top. All of it from
	//            20% of the dial; under that it is mixed in.
	//   squash   a compressor, the two sides moved together by the louder:
	//            the threshold 30 dB under the loudest hits, the slope 1
	//            less 0.75 of the dial (4 to 1 at full), out in 100 ms;
	//            then everything up by 14 dB times the dial. So the
	//            tails, the ghost notes and the hats come up and the hits
	//            are held where they were.
	//   snap     how long the compressor takes to close: 2 ms at 0, when
	//            the front of each hit is flattened with the rest, to 30
	//            ms at full, when it gets through whole.
	//   ceiling  after the makeup, a soft clip at 3.5 dB over the loudest
	//            hits (all of it from 20% of Squash), so the fronts that
	//            get through are clipped and no louder than that.
	// With both dials at 0 the drums go across the bus as they are: what
	// the bus makes, less what went in, is added by nothing.
	SynthDef(\sdDrumBus, { |in = 0, out = 0, squash = 0, drive = 0, snap = 0.3|
		var dry = In.ar(in, 2);
		var s = Lag.kr(squash.clip(0, 1), 0.1), d = Lag.kr(drive.clip(0, 1), 0.1);
		var on = Lag.kr(((squash > 0.0001) + (drive > 0.0001)).min(1), 0.05);
		var g = 1 + (5 * d), slope = 1 - (0.75 * s), ceil = drumRef * 1.5;
		var x = dry + (((((dry * (g / drumRef)).tanh * (drumRef / (g ** 0.6)))) - dry) * (d * 5).min(1));
		var wet = Compander.ar(x, max(x[0].abs, x[1].abs), drumRef * 0.0316, 1, slope,
			0.002 + (0.028 * snap.clip(0, 1)), 0.1) * (14 * s).dbamp;
		wet = wet + ((((wet / ceil).tanh * ceil) - wet) * (s * 5).min(1));
		Out.ar(out, dry + (Sanitize.ar(wet - dry) * on));
	}).add;

	// Room tone: mains hum (50 Hz, as in Kingston), air and hiss. Quiet.
	// It is there to give the echo something to chew on when the band is
	// muted. Off when the engine starts.
	SynthDef(\sdRoom, { |out = 0, on = 0, hum = 0.004, air = 0.01, hiss = 0.003, crackle = 0|
		var h, a, n, c, env = Lag.kr(on.clip(0, 1), 1.5);
		h = (SinOsc.ar(50) + (SinOsc.ar(100, 0.7) * 0.5) + (SinOsc.ar(150, 1.9) * 0.35)
			+ (SinOsc.ar(250, 0.3) * 0.12)) * Lag.kr(hum, 0.2);
		a = LPF.ar(HPF.ar(PinkNoise.ar(1 ! 2), 60), 500) * (1 + LFNoise2.kr(0.2 ! 2, 0.3))
			* Lag.kr(air, 0.2);
		n = HPF.ar(WhiteNoise.ar(1 ! 2), 2500) * Lag.kr(hiss, 0.2);
		// Crackle: sparse ticks, as from a worn record, each a little
		// different in weight and tone.
		c = Dust2.ar(7 ! 2) * LFNoise0.kr(11 ! 2).range(0.2, 1);
		c = LPF.ar(HPF.ar(c, 500), LFNoise0.kr(5 ! 2).exprange(1800, 7000)) * Lag.kr(crackle, 0.2);
		Out.ar(out, (h + a + n + c) * env);
	}).add;

	// Desk out: a high-pass to sweep over the whole mix, then the shared
	// saturation. The saturation never raises the level: quiet signals pass
	// at unity and loud ones are squashed.
	// `makeup` is gain after the saturation, at most 6 dB: the saturation
	// holds the mix under minus the drive, and this gives some of that
	// back. The master's ceilings and its limiter come after it.
	// `console` (`x_console`) is a preamp ahead of that saturation, pushed:
	// a soft clip that is not the same both ways (it adds the second
	// harmonic, which a symmetrical one cannot), then 2.5 dB more around
	// 650 Hz and 2 dB less above 6 kHz at the top of the dial. The mix gets
	// thick and a little dull, as off a cassette, at the level it had. At 0
	// the mix goes past it.
	SynthDef(\sdDeskOut, { |in = 0, out = 0, sweep = 20, drive = 1.4, makeup = 1, console = 0, width = 1|
		var sig, filt, f, use;
		sig = In.ar(in, 2);
		// The stereo story (`x_stereo_story`): what differs between the two
		// sides over 220 Hz, by `width` times, which the sequencer moves
		// (narrow into a drop, wide out of it). At 1 nothing is added.
		{
			var w = Lag.kr(width.clip(0, 2), 0.05) - 1, hi = HPF.ar(HPF.ar(sig, 220), 220), side = (hi[0] - hi[1]) * 0.5 * w;
			sig = [sig[0] + side, sig[1] - side];
		}.value;
		f = Lag.kr(sweep.clip(20, 8000), 0.08);
		filt = BHiPass.ar(BHiPass.ar(sig, f, 1 / 0.541), f, 1 / 1.307);
		use = Lag.kr(f > 21, 0.05);
		sig = (filt * use) + (sig * (1 - use));
		{
			var c = Lag.kr(console.clip(0, 1), 0.1), on = Lag.kr(console > 0.0005, 0.05);
			var pre = LeakDC.ar((sig + (0.18 * c * sig.squared)).tanh, 0.9995);
			pre = BHiShelf.ar(BPeakEQ.ar(pre, 650, 1, 2.5 * c), 6000, 1, -2 * c);
			sig = sig + ((pre - sig) * on);
		}.value;
		drive = Lag.kr(drive.clip(1, 16), 0.1);
		sig = (sig * drive).tanh / drive;
		sig = sig * Lag.kr(makeup.clip(1, 2), 0.1);
		Out.ar(out, Sanitize.ar(sig));
	}).add;

	// ---- MORE_CREATIVE_SOUNDS.md: the desk's new machines ---------------
	// Each is switched past, or pauses itself, with its dial at 0. The
	// same sums are in the browser engine's `dsp/creative.rs`.

	// Three bands of a return, each drifting across the speakers on its
	// own (`x_spectral_pan`): what is over 200 Hz is split at 650 Hz and
	// 2.2 kHz, and the three parts are moved by three slow sines, 17, 11
	// and 7 seconds round, a third of a turn apart, as far as 0.55, 0.75
	// and 0.9 of the way to a side at full. The parts add up to what came
	// in, so summed to one speaker nothing is changed.
	SynthDef(\sdSpecPan, { |bus = 0, mix = 0|
		var in = In.ar(bus, 2), m = Lag.kr(mix.clip(0, 1), 0.2), off = m <= 0.0001;
		var sub = LPF.ar(LPF.ar(in, 200), 200), lo = LPF.ar(LPF.ar(in, 650), 650), hi = HPF.ar(HPF.ar(in, 2200), 2200);
		var parts = [lo - sub, in - lo - hi, hi];
		var out = sub + Mix(parts.collect { |x, i|
			var at = ((SinOsc.kr(1 / [17, 11, 7][i], i * 2pi / 3) * [0.55, 0.75, 0.9][i] * m) + 1) * 0.25pi;
			x * (2.sqrt * [at.cos, at.sin]);
		});
		PauseSelf.kr(off * (Sweep.kr(off) > 0.5));
		ReplaceOut.ar(bus, out);
	}).add;

	// The space chopper's gate (`x_space_chop`): a return's level, which
	// the sequencer opens and closes in time. Up in 6 ms, down in 18.
	// (It pauses itself half a second after it is full open, and the
	// sequencer's next closing starts it again: see `ctx[\spaceChop]`.)
	SynthDef(\sdChop, { |bus = 0, gain = 1|
		var g = LagUD.kr(gain.clip(0, 1), 0.006, 0.018), off = g >= 0.9999;
		PauseSelf.kr(off * (Sweep.kr(off) > 0.5));
		ReplaceOut.ar(bus, In.ar(bus, 2) * g);
	}).add;

	// The singing drums (`x_resonator`): the hats, the snare and the hand
	// drums, over 240 Hz, through four resonances a quarter of a second
	// long, tuned to the chord the sequencer gives (it moves there over
	// 60 ms), each at a place of its own. Nothing under 220 Hz comes out.
	// (`gHat` and the rest are where each strip says how open it is: a
	// drum that is cut or faded out is not heard here either. It was: the
	// drums sang on through a drop, a spotlight and a sit-out. And the
	// kick dips it as it dips the returns, `x_space_duck`.)
	SynthDef(\sdResonator, { |inHat = 0, inSnare = 0, inPerc = 0, out = 0, mix = 0, f0 = 0, f1 = 0, f2 = 0, f3 = 0,
			gHat = 0, gSnare = 0, gPerc = 0, t_duck = 0, duckAmt = 0|
		var m = Lag.kr(mix.clip(0, 1), 0.1), off = m <= 0.0001;
		var h = In.ar(inHat, 2) * In.kr(gHat), sn = In.ar(inSnare, 2) * In.kr(gSnare), pc = In.ar(inPerc, 2) * In.kr(gPerc);
		var x = HPF.ar(HPF.ar(((h[0] + h[1]) * 0.5) + ((sn[0] + sn[1]) * 0.3) + ((pc[0] + pc[1]) * 0.4), 240), 240);
		var sig = Mix([f0, f1, f2, f3].collect { |f, i|
			var on = Lag.kr(f > 50, 0.05);
			Pan2.ar(Ringz.ar(x, Lag.kr(f.clip(100, 4000), 0.06), 0.25) * on, [-0.7, 0.5, -0.35, 0.75][i]);
		});
		sig = HPF.ar(HPF.ar(LeakDC.ar(sig, 0.9995), 220), 220);
		sig = (sig * 0.02).tanh * 1.6 * m;
		sig = sig * (1 - (EnvGen.kr(Env([0, 1, 1, 0], [0.005, 0.05, 0.2], [\lin, \lin, \sine]), t_duck) * duckAmt.clip(0, 0.68)));
		PauseSelf.kr(off * (Sweep.kr(off) > 1.5));
		Out.ar(out, sig);
	}).add;

	// The glitch catch (`x_glitch_catch`), across the desk's bus: what is
	// over 180 Hz is kept for two seconds, and on a catch the last `len`
	// seconds of it are played `reps` times in place of what is there
	// (4 ms in and out). `mode` 0: each repeat two semitones higher than
	// the one before (a repeat that gets to the slice's end sooner starts
	// it again: nothing later than the catch is read). 1: left, right, left, and a low-pass that closes
	// from 5 kHz to 700 Hz. 2: every other repeat backwards. 3: as it is.
	// What is under 180 Hz is not touched.
	// (`spare`, `x_glitch_spare`: what the kick's strip and the three bass
	// strips put on the desk is taken out of what is kept and of what is
	// replaced, so the kick's click and the bass's harmonics play on
	// through a catch. Their echoes are caught with the rest.)
	SynthDef(\sdGlitch, { |bus = 0, buf = 0, t_catch = 0, len = 0.125, reps = 4, mode = 0, exBus = 0, spare = 0|
		var in = In.ar(bus, 2), hi = HPF.ar(HPF.ar(in - (In.ar(exBus, 2) * Lag.kr(spare.clip(0, 1), 0.05)), 180), 180), frames = BufFrames.kr(buf);
		var wr = Phasor.ar(0, 1, 0, frames);
		var ln = Latch.kr(len, t_catch).clip(0.01, 0.6), n = Latch.kr(reps, t_catch).clip(1, 16), md = Latch.kr(mode, t_catch).round;
		var env = EnvGen.ar(Env([0, 1, 1, 0], [0.004, ((ln * n) - 0.008).max(0.004), 0.004]), t_catch);
		var start = Latch.ar(wr, T2A.ar(t_catch)) - (ln * SampleRate.ir);
		var el = Sweep.ar(t_catch, 1), k = (el / ln).floor.min(n - 1), ph = el - (k * ln);
		var rate = Select.ar(K2A.ar(md.clip(0, 3)), [2 ** (k / 6), DC.ar(1), DC.ar(1), DC.ar(1)]);
		var at = Select.ar(K2A.ar(md.clip(0, 3)), [(ph * rate) % ln, ph, Select.ar(k % 2, [ph, ln - ph]), ph]);
		var loop = BufRd.ar(2, buf, (start + (at * SampleRate.ir)).wrap(0, frames), 1, 2);
		var side = Select.ar(k % 2, [DC.ar(1), DC.ar(0)]), isPong = (md - 1).abs < 0.5;
		var pong = LPF.ar(loop * [side, 1 - side] * 1.4, (5000 * ((700 / 5000) ** (k / (n - 1).max(1)))).clip(500, 6000));
		BufWr.ar(hi, buf, wr);
		loop = Select.ar(K2A.ar(isPong), [loop, pong]);
		ReplaceOut.ar(bus, in + ((loop - hi) * env));
	}).add;

	// Effects that listen (`x_fx_listen`), in two parts. Ahead of the
	// effects: what the kick and the snare have over 150 Hz goes to the
	// spring's send, 22 dB down at full, as a drum in the room rattles a
	// tank. After them: a loud snare opens a ring modulator (a sine at
	// 420 Hz) on the echo's return for a third of a second; and the bass's
	// level lifts the chamber's return above 3.5 kHz, by up to 4 dB.
	// (Each drum by how open its strip is, as the singing drums have it.)
	SynthDef(\sdListenA, { |inKick = 0, inSnare = 0, out = 0, mix = 0, gKick = 0, gSnare = 0|
		var m = Lag.kr(mix.clip(0, 1), 0.1), off = m <= 0.0001;
		PauseSelf.kr(off * (Sweep.kr(off) > 0.5));
		Out.ar(out, HPF.ar((In.ar(inKick, 2) * In.kr(gKick)) + (In.ar(inSnare, 2) * In.kr(gSnare)), 150) * 0.08 * m);
	}).add;
	// (`throws`, `x_listen_throws`: the flare opens on the conductor's
	// throws into the echo and not on the snare: the sequencer sends
	// `t_flare` as one starts, and it is held for `flareLen`, the echo's
	// time, so that the first repeat of what was thrown is the one that
	// turns to metal.)
	SynthDef(\sdListenB, { |inSnare = 0, inBass = 0, echoBus = 0, chamberBus = 0, mix = 0, gSnare = 0, gBass = 0, throws = 0, t_flare = 0, flareLen = 0.3, ripBus = 0, ripple = 0|
		var m = Lag.kr(mix.clip(0, 1), 0.1), off = m <= 0.0001;
		var sn = In.ar(inSnare, 2) * In.kr(gSnare), bs = In.ar(inBass, 2) * In.kr(gBass), e = In.ar(echoBus, 2), c = In.ar(chamberBus, 2);
		var hit = Amplitude.kr((sn[0] + sn[1]) * 0.5, 0.001, 0.05) > 0.06;
		var flare = (EnvGen.kr(Env([0, 1, 0], [0.02, 0.31], [0, -3]), hit * (throws <= 0.5))
			+ EnvGen.kr(Env([0, 1, 1, 0], [0.02, flareLen.clip(0.03, 2), 0.31], [0, 0, -3]), t_flare)).min(1) * m;
		// (Four high-passes, 48 dB an octave, as `sdRingMod` has: a sine
		// at 420 Hz times what the echo has near 420 Hz leaves their
		// difference, which is in the sub's band.)
		var wet = HPF.ar(HPF.ar(HPF.ar(HPF.ar(e * SinOsc.ar(420) * 1.4, 160), 160), 160), 160);
		var low = Amplitude.kr((bs[0] + bs[1]) * 0.5, 0.015, 0.18);
		PauseSelf.kr(off * (Sweep.kr(off) > 0.5));
		ReplaceOut.ar(echoBus, e + ((wet - e) * flare));
		ReplaceOut.ar(chamberBus, BHiShelf.ar(c, 3500, 1, (low * 14).clip(0, 1) * 4 * m));
		// (`ripple`, `x_listen_ripple`: the same level for the tunnels and
		// the chords' phaser to move by.)
		Out.kr(ripBus, (low * 14).clip(0, 1) * m * ripple.clip(0, 1));
	}).add;

	// The vocoder as an instrument (`x_vocode_inst`, `x_vocode_src`;
	// Eli, 2026-12-31: "what if it was that vocoder as instrument idea"),
	// on the vocoder's strip. The carrier is the riddim's chord, rough: a
	// synced saw and a folded sine on each of its notes. It is heard only
	// through eighteen bands (the vocoder's own, 170 Hz to 7.2 kHz, set
	// a fifth of the way down as a bigger mouth) that something else
	// opens and closes: to a third of `src` the voice as an instrument;
	// to two thirds the hats, the snare and the hand drums; above that a
	// buzz through one of four vowels (oo, ah, ee, aw), which the
	// sequencer steps and gates. Dark (nothing over 4.5 kHz) and nothing
	// under 180 Hz.
	// (`gMic` and the rest: each strip by how open it is, as the singing
	// drums have it. `inVoc` is the voice as an instrument where it is
	// not to be heard itself, `x_vocode_mute`: its notes come here and
	// not to its strip, and only open the bands.)
	SynthDef(\sdVocodeInst, { |inMic = 0, inHat = 0, inSnare = 0, inPerc = 0, out = 0, mix = 0, src = 0, f0 = 0, f1 = 0, f2 = 0, f3 = 0,
			t_step = 0, vowel = 0, stepDur = 0.12, gMic = 0, gHat = 0, gSnare = 0, gPerc = 0, inVoc = 0, hold = 0|
		var m = Lag.kr(mix.clip(0, 1), 0.1), off = m <= 0.0001;
		var bands = Array.geom(18, 170, (7200 / 170) ** (1 / 17));
		var mic = (In.ar(inMic, 2) * In.kr(gMic)) + In.ar(inVoc, 2), h = In.ar(inHat, 2) * In.kr(gHat), sn = In.ar(inSnare, 2) * In.kr(gSnare), pc = In.ar(inPerc, 2) * In.kr(gPerc);
		var which = (src > 0.33) + (src > 0.67);
		var v = vowel.round.clip(0, 3);
		var fa = Lag.kr(Select.kr(v, [300, 730, 270, 570]), 0.03), fb = Lag.kr(Select.kr(v, [870, 1090, 2290, 840]), 0.03),
			fc = Lag.kr(Select.kr(v, [2240, 2440, 3010, 2410]), 0.03);
		var buzz = Saw.ar(110) + (WhiteNoise.ar * 0.1);
		var mouthed = (BPF.ar(buzz, fa, 0.1) + (BPF.ar(buzz, fb, 0.1) * 0.7) + (BPF.ar(buzz, fc, 0.1) * 0.5))
			* EnvGen.ar(Env([0, 1, 0], [0.005, stepDur.clip(0.03, 1) * 1.5], [0, -3]), t_step);
		var mod = Select.ar(K2A.ar(which), [
			HPF.ar((mic[0] + mic[1]) * 0.25, 170),
			HPF.ar(((h[0] + h[1]) * 0.5) + ((sn[0] + sn[1]) * 0.3) + ((pc[0] + pc[1]) * 0.4), 200) * 3,
			mouthed]);
		var car = Mix([f0, f1, f2, f3].collect { |f|
			var ff = f.clip(100, 4000), on = Lag.kr(f > 50, 0.05);
			((SyncSaw.ar(ff, ff * 1.5) * 0.5) + ((SinOsc.ar(ff * 1.003) * 3).fold2(1) * 0.4)) * on;
		}) * 0.3;
		var sig = Mix(bands.collect { |f|
			BPF.ar(car, f * 0.8, 0.16) * Amplitude.ar(BPF.ar(mod, f, 0.16), 0.005, 0.06);
		});
		sig = LPF.ar(HPF.ar(HPF.ar(LeakDC.ar(sig, 0.9995), 180), 180), 4500);
		// (`hold`: it waits while a relay's other voice has its turn,
		// `x_relay_wide`.)
		sig = (sig * 24).tanh * 0.5 * m * (1 - Lag.kr(hold.clip(0, 1), 0.03));
		PauseSelf.kr(off * (Sweep.kr(off) > 0.5));
		Out.ar(out, sig ! 2);
	}).add;

	// One note of the voice as a synth (`x_mic_synth`): a place of a
	// recording where the voice has a pitch, read in grains of about
	// 40 ms (a whole number of that pitch's periods), two at a time under
	// a Hann window, at the speed that makes its pitch the note's. Where
	// the grains are read from moves on through the note and back and
	// forth by 60 ms, so the vowel changes; each start is up to 3 ms off.
	// Driven a little to one side, through a low-pass that the level
	// opens. Nothing under 220 Hz.
	SynthDef(\sdMicSynth, { |out = 0, buf = 0, start = 0, f0 = 220, freq = 440, dur = 0.5, amp = 1, pan = 0, gain = 1|
		var rate = (freq / f0.max(40)).clip(0.25, 4), glen = (0.04 * f0).round.max(1) / f0.max(40);
		var tr = Impulse.ar(2 * rate / glen);
		var at = start + 0.03 + Line.kr(0, 0.05, dur.max(0.05)) + (LFTri.kr(1.3) * 0.06) + TRand.ar(-0.003, 0.003, tr);
		var env = EnvGen.ar(Env.linen(0.02, dur.max(0.05), 0.12, 1, \sine), doneAction: 2);
		var sig = GrainBuf.ar(1, tr, glen / rate, buf, rate * BufRateScale.kr(buf), (at / BufDur.kr(buf)).clip(0, 1), 2, 0, -1, 16);
		var gL = (1 - pan.max(0)).clip(0, 1), gR = (1 + pan.min(0)).clip(0, 1);
		sig = HPF.ar(HPF.ar(LeakDC.ar(sig, 0.9995), 220), 220);
		// (Hard into the soft clip, so that a quiet recording is as loud
		// as a loud one.)
		sig = ((sig * 10) + (0.1 * (sig * 10).squared).min(0.5)).tanh;
		sig = RLPF.ar(sig, (900 + (3600 * amp.clip(0, 1))).clip(500, 6000), 0.6);
		sig = HPF.ar(sig, 220) * env * amp * 0.065 * gain;
		Out.ar(out, [sig * gL, sig * gR]);
	}).add;

	// A slice of a microphone recording. It is high-passed and soft-clipped
	// here, and the strip it plays on is mostly sends: it is meant to be
	// heard in the echo, not as a sample. `tone` shapes it (-1 dark
	// underwater low-pass, 0 unchanged, +1 radio/megaphone bandpass);
	// `pan` places it across the stereo without changing center level.
	// `stretch` (`x_mic_stretch`) is the old sampler's time stretch: the
	// slice is played in grains of `grain` seconds at its own pitch, each
	// begun only `stretch` of a grain after the one before, so it goes by
	// slower and some of every grain is heard twice. A grain fades in and
	// out over 3 ms. At 0 the slice is played as it is.
	// (`snap`, `drive` and `gain` are the voice played as an instrument,
	// `x_mic_inst`: a note that starts in 3 ms and ends as fast, driven
	// harder into the soft clip, and brought up after it. At 0, 0 and 1
	// the slice is as it was.)
	SynthDef(\sdMicPlay, { |out = 0, buf = 0, start = 0, dur = 2, amp = 1, rate = 1, tone = 0, pan = 0, stretch = 0, grain = 0.06,
			drive = 0, snap = 0, gain = 1, sweep = -1, rev = 0, droop = 0, soft = 0|
		// (`rev`, `droop` and `soft` are the collage's and the choir's,
		// `x_mic_collage` and `x_mic_choir`: the slice backwards, from its
		// end; its pitch falling by `droop` semitones over the last four
		// tenths of the note, as a tape stopping; and an attack of 60 ms.)
		var att = Select.kr(soft > 0.5, [Select.kr(snap > 0.5, [Select.kr(dur < 0.6, [0.03, 0.015]), 0.003]), 0.06]);
		var fall = EnvGen.kr(Env([1, 1, 2 ** (droop.clip(0, 12).neg / 12)], [dur * 0.6, dur * 0.4], \exp)) * (1 - (2 * (rev > 0.5)));
		var rel = Select.kr(snap > 0.5, [Select.kr(dur < 0.6, [0.25, (dur * 0.35).clip(0.03, 0.25)]), (dur * 0.25).clip(0.012, 0.06)]);
		var env = EnvGen.ar(Env.linen(att, (dur - att - rel).max(0.03), rel, 1, \sine), doneAction: 2);
		var plain = PlayBuf.ar(1, buf, BufRateScale.kr(buf) * rate * fall, 1, start * BufSampleRate.kr(buf), 0);
		var gr = grain.clip(0.02, 0.2), secs = Sweep.ar(Impulse.ar(0), 1), gj = (secs / gr).floor, gin = secs - (gj * gr);
		var grains = BufRd.ar(1, buf, (start + (rate * ((gj * gr * stretch.clip(0.25, 1)) + gin))) * BufSampleRate.kr(buf), 0, 2)
			* (gin.min(gr - gin) / 0.003).clip(0, 1);
		var sig = Select.ar(stretch > 0, [plain, grains]);
		var radio, dark, tPos = tone.clip(0, 1), tNeg = tone.neg.clip(0, 1);
		// (`sweep`, 0 to 1: a phaser of four stages, its notches from 300 Hz
		// up three and a half octaves. The sequencer moves it from note to
		// note. Under 0 there is none.)
		var apTan = (pi * 300 * (2 ** (sweep.clip(0, 1) * 3.5)) / SampleRate.ir).tan, apc = (apTan - 1) / (apTan + 1), ph;
		var gL = (1 - pan.max(0)).clip(0, 1), gR = (1 + pan.min(0)).clip(0, 1);
		sig = HPF.ar(HPF.ar(sig, 140), 140);
		radio = BPF.ar(sig, 1150, 0.55) * 2.2;
		dark = LPF.ar(sig, 850) * 1.15;
		sig = (sig * (1 - tPos - tNeg).max(0)) + (radio * tPos) + (dark * tNeg);
		ph = sig; 4.do { ph = FOS.ar(ph, apc, 1, apc.neg) };
		// (Six tenths of the phased sound under the plain: "maybe a little
		// less on the effects?")
		sig = Select.ar(sweep >= 0, [sig, (sig + (ph * 0.6)) * 0.7]);
		sig = (sig * env * amp * 0.35 * (1 + (drive.clip(0, 1) * 14))).tanh * gain / ((1 + (drive.clip(0, 1) * 14)) ** 0.75);
		Out.ar(out, [sig * gL, sig * gR]);
	}).add;

	// A spoken line through a channel vocoder. The speech only opens and
	// closes eighteen bands of the carrier, which is the riddim's chord in
	// saws with a little noise for the consonants, so what comes out is the
	// chord talking. None of the speech itself reaches the output.
	// `pulse` opens and closes the carrier in time (`pulseHz`), so the
	// line sits in the riddim's pocket. At 0 it is steady.
	// `start`, `rate` and `pan` allow MC chops, cadence shifts and stereo
	// placement; at 0, 1 and 0 it is identical to the original.
	// Six more, each as first built where it rests:
	// `formant` moves the bands the carrier is heard through against the
	// bands the speech is read in (under 1 a bigger mouth, over 1 a smaller).
	// `att` and `rel` are how fast a band follows the speech: slow smears
	// the words into a choir, fast clips them.
	// `voiced` at 0 leaves the noise alone, so the line is a whisper.
	// `hold` keeps each band at the loudest it has been since the last
	// tick of `holdHz`, so the line moves in held vowels.
	// `tail` seconds are added after the line, with the bands held where
	// the last 0.3 s of speech left them: a sung chord for the echo.
	// `ens` mixes in three slowly moving short delays, as a string machine has.
	SynthDef(\sdNews, { |out = 0, buf = 0, start = 0, dur = 3, amp = 1, rate = 1, breath = 0.3, pulse = 0, pulseHz = 4, pan = 0,
		formant = 1, att = 0.004, rel = 0.03, voiced = 1, hold = 0, holdHz = 4, tail = 0, ens = 0|
		var freqs = \freqs.ir([110, 130.8, 164.8, 196]);
		var whole = dur + tail.max(0);
		var env = EnvGen.ar(Env.linen(0.02, (whole - 0.1).max(0.05), 0.08));
		var mod = HPF.ar(PlayBuf.ar(1, buf, BufRateScale.kr(buf) * rate, 1, start * BufSampleRate.kr(buf), 0), 90);
		var car, sig, wet, bands = Array.geom(18, 170, (7200 / 170) ** (1 / 17));
		var gL = (1 - pan.max(0)).clip(0, 1), gR = (1 + pan.min(0)).clip(0, 1);
		var t = Sweep.ar(0, 1), tAt = (dur - 0.2).max(0.05);
		var tailOn = (tail > 0) * (t >= tAt);
		var tailMix = Lag.ar(tailOn, 0.03);
		var tick = Impulse.ar(holdHz.clip(0.5, 40)) * (1 - tailOn);
		var pre = t >= (tAt - 0.3);
		var fade = 1 - (0.7 * tailOn * ((t - tAt) / (whole - tAt).max(0.05)).clip(0, 1));
		var held = hold.clip(0, 1), mouth = formant.clip(0.5, 1.6);
		var ensD = { |ph| DelayC.ar(sig, 0.03, 0.012 + (SinOsc.kr(0.63, ph) * 0.0032) + (SinOsc.kr(5.9, ph * 1.7) * 0.0006)) };
		// The echo of the ensemble outlasts the envelope by its delay.
		Line.kr(0, 0, whole.max(0.15) + 0.04, doneAction: 2);
		car = Mix(freqs.collect { |f| Mix(Saw.ar(f * [0.5, 1.004, 2.003], [0.7, 1, 0.5])) }) * 0.1 * voiced.clip(0, 1);
		car = car + (WhiteNoise.ar * ((breath * 0.2) + ((1 - voiced.clip(0, 1)) * 0.16)));
		car = car * (1 - (pulse.clip(0, 1) * 0.85 * (0.5 - (SinOsc.kr(pulseHz.clip(0.5, 20), 0.5pi) * 0.5))));
		sig = Mix(bands.collect { |f|
			var a = Amplitude.ar(BPF.ar(mod, f, 0.16), att, rel);
			var h = Lag.ar(RunningMax.ar(a, tick), 0.006);
			var last = RunningMax.ar(a * (1 - tailOn), pre);
			var g = ((a + (((h * 0.5) - a) * held)) * (1 - tailMix)) + (last * 0.5 * tailMix);
			BPF.ar(car, f * mouth, 0.16) * g;
		});
		sig = (sig * env * fade * amp * 24).tanh;
		wet = [ensD.(0), ensD.(2pi / 3), ensD.(4pi / 3)];
		Out.ar(out, [
			((sig * (1 - (ens.clip(0, 1) * 0.4))) + ((wet[0] + (wet[1] * 0.5)) * ens.clip(0, 1) * 0.6)) * gL,
			((sig * (1 - (ens.clip(0, 1) * 0.4))) + ((wet[2] + (wet[1] * 0.5)) * ens.clip(0, 1) * 0.6)) * gR
		]);
	}).add;

	// Development only, speakers unlinked: a sine straight into a strip's
	// input, so scripts/check-safety.py can drive the desk hard.
	if(ctx[\speakersLinked].not) {
		SynthDef(\sdDevIn, { |out = 0, freq = 400, level = 0, gate = 1|
			var env = EnvGen.kr(Env.asr(0.05, 1, 0.05), gate, doneAction: 2);
			Out.ar(out, (SinOsc.ar(freq) * level * env) ! 2);
		}).add;
	};

	(
		// Runs inside the boot routine, after the master exists.
		start: {
			srcGroup = ctx[\srcGroup];
			master = ctx[\master];
			mixBus = ctx[\mixBus];

			tapeBufs = tapePaths.collect { |p| Buffer.read(s, p) };
			// Two seconds for the cloud.
			cloudBuf = Buffer.alloc(s, (s.sampleRate * 2).asInteger, 1);
			s.sync;
			if(tapeBufs.size > 0) {
				tapeDur = tapeBufs.collect { |b| b.numFrames / b.sampleRate }.minItem;
				if(tapeBufs.any { |b| b.numChannels != 2 }) {
					"DESK WARNING: tape files must be stereo. Tape in is off.".postln;
					tapeBufs.do(_.free);
					tapeNames = []; tapeBufs = []; tapeDur = 0;
					stripNames = bandNames ++ extraNames ++ [\room] ++ fxNames;
				};
			};

			stripGroup = Group.after(srcGroup);
			fxGroup = Group.after(stripGroup);
			retGroup = Group.after(fxGroup);
			outGroup = Group.after(retGroup);

			deskBus = Bus.audio(s, 2);
			drumBus = Bus.audio(s, 2);
			inBus = IdentityDictionary.new;
			stripNames.do { |n| inBus[n] = Bus.audio(s, 2) };
			ctx[\inBus] = inBus;
			sendBus = fxNames.collect { Bus.audio(s, 2) };
			// A level for each strip, in the order of the strips.
			levelBus = Bus.control(s, stripNames.size);
			ctx[\levelBus] = levelBus;
			// How open each strip is, for the machines that listen to it;
			// and where the voice goes when only the vocoder is to hear it.
			ctx[\gateBus] = Bus.control(s, stripNames.size);
			ctx[\vocBus] = Bus.audio(s, 2);
			// (Beside the desk: the kick and the bass for the glitch catch to
			// spare, and the bass's level for the ripple.)
			ctx[\exBus] = Bus.audio(s, 2);
			ctx[\ripBus] = Bus.control(s, 1);
			fbBus = fxNames.collect { Bus.audio(s, 2) };

			// One synth plays every tape file from one trigger, so stems
			// stay in step. Stopping and starting ramps the speed, as a
			// tape machine does.
			if(tapeBufs.size > 0) {
				SynthDef(\sdTape, { |run = 0, t_seek = 0, seekPos = 0, trim = 0.5|
					var rate = Lag.kr(run.clip(0, 1), 0.2);
					tapeBufs.do { |b, i|
						var sig = PlayBuf.ar(2, b.bufnum, BufRateScale.kr(b.bufnum) * rate,
							t_seek, seekPos * BufSampleRate.kr(b.bufnum), 1);
						Out.ar(inBus[tapeNames[i]].index, sig * rate * Lag.kr(trim.clip(0, 1), 0.1));
					};
					SendReply.kr(Impulse.kr(4), '/sd/tapepos', [Sweep.kr(t_seek, rate)]);
				}).add;
				s.sync;
				tapeSynth = Synth(\sdTape, [\run, 0], srcGroup);
			};
			room = Synth(\sdRoom, [\out, inBus[\room], \on, 0], srcGroup);

			strips = IdentityDictionary.new;
			stripNames.do { |n, i|
				var isRet = fxNames.includes(n);
				var buses = if(isRet) { fbBus } { sendBus };
				strips[n] = Synth(\sdStrip, [
					\in, inBus[n], \out, if(drumNames.includes(n)) { drumBus } { deskBus },
					\busE, buses[0], \busS, buses[1], \busC, buses[2],
					\lvBus, levelBus.index + i, \gateBus, ctx[\gateBus].index + i,
					\exBus, ctx[\exBus], \ex, if([\kick, \bass, \growl, \mid].includes(n)) { 1 } { 0 }
				], if(isRet) { retGroup } { stripGroup });
			};
			[\stab, \skank, \organ].do { |n| strips[n] !? { |st| st.map(\rip, ctx[\ripBus]) } };
			// The drum bus, after every source strip and before the effects.
			drumSynth = Synth(\sdDrumBus, [\in, drumBus, \out, deskBus], stripGroup, \addToTail);
			// In-place ahead of the kick strip so kick.mute and kick.hpf govern the rumble too.
			rumble = Synth(\sdRumble, [\bus, inBus[\kick]], strips[\kick], \addBefore);
			// The chorus, ahead of each chord strip in the same way.
			choruses = [\stab, \skank, \organ, \melodica].select { |n| strips[n].notNil }
				.collect { |n| Synth(\sdChorus, [\bus, inBus[n]], strips[n], \addBefore) };
			// The gated room, ahead of the snare's strip.
			gateRoom = Synth(\sdGate, [\bus, inBus[\snare]], strips[\snare], \addBefore);
			fx = IdentityDictionary.new;
			fxNames.do { |n, i|
				fx[n] = Synth((echo: \sdEcho, spring: \sdSpring, chamber: \sdChamber)[n], [
					\inBus, sendBus[i], \fbBus, fbBus[i], \out, inBus[n]
				] ++ if(n == \echo) { [\ghostBus, fbBus[2]] } { [] }, fxGroup);
			};
			// After the effects: the cloud first, so that the tunnel on the
			// chamber's return has it too. It reads both sends and feedback
			// (e.g. echo.send_chamber), just as the chamber does.
			// (Ahead of the echo, which since the tape's ghost writes on the
			// chamber's feedback bus: after it, the cloud read only the
			// ghost, and what the returns send on into the chamber, the
			// echo carried into the airlock, never reached the cloud.
			// Ahead of it the cloud reads the cycle before, as the chamber
			// does. Still ahead of the tunnels, which are at the tail.)
			cloud = Synth(\sdCloud, [\inBus, sendBus[2], \fbBus, fbBus[2], \out, inBus[\chamber], \buf, cloudBuf], fx[\echo], \addBefore);
			tunnels = [\echo, \chamber].collect { |n| Synth(\sdTunnel, [\bus, inBus[n]], fxGroup, \addToTail) };
			tunnels.do { |t| t.map(\rip, ctx[\ripBus]) };
			// The ring modulator after the echo's tunnel, so that it has the
			// tunnel's ringing too.
			ring = Synth(\sdRingMod, [\bus, inBus[\echo]], fxGroup, \addToTail);
			deskOut = Synth(\sdDeskOut, [\in, deskBus, \out, mixBus], outGroup);
			gateOf = { |n| ctx[\gateBus].index + stripNames.indexOf(n) };
			// MORE_CREATIVE_SOUNDS.md. On the returns, after the ring
			// modulator: the listening effects, the three bands, the chopper.
			listenB = Synth(\sdListenB, [\inSnare, inBus[\snare], \inBass, inBus[\bass], \echoBus, inBus[\echo], \chamberBus, inBus[\chamber],
				\gSnare, gateOf.(\snare), \gBass, gateOf.(\bass), \ripBus, ctx[\ripBus]], fxGroup, \addToTail);
			specPans = [\echo, \chamber].collect { |n| Synth(\sdSpecPan, [\bus, inBus[n]], fxGroup, \addToTail) };
			chops = [\echo, \chamber].collect { |n| Synth(\sdChop, [\bus, inBus[n]], fxGroup, \addToTail) };
			// Ahead of the effects: the drums into the spring's send.
			listenA = Synth(\sdListenA, [\inKick, inBus[\kick], \inSnare, inBus[\snare], \out, sendBus[fxNames.indexOf(\spring)],
				\gKick, gateOf.(\kick), \gSnare, gateOf.(\snare)], fxGroup, \addToHead);
			// The singing drums, straight to the desk.
			resonator = Synth(\sdResonator, [\inHat, inBus[\hat], \inSnare, inBus[\snare], \inPerc, inBus[\perc], \out, deskBus,
				\gHat, gateOf.(\hat), \gSnare, gateOf.(\snare), \gPerc, gateOf.(\perc)], fxGroup, \addToTail);
			// The vocoder as an instrument, ahead of the strips, into the
			// vocoder's.
			vocodeInst = Synth(\sdVocodeInst, [\inMic, inBus[\mic], \inHat, inBus[\hat], \inSnare, inBus[\snare], \inPerc, inBus[\perc],
				\out, inBus[\news], \gMic, gateOf.(\mic), \gHat, gateOf.(\hat), \gSnare, gateOf.(\snare), \gPerc, gateOf.(\perc),
				\inVoc, ctx[\vocBus]], stripGroup, \addToHead);
			// The glitch catch, across the desk's bus ahead of the way out.
			glitchBuf = Buffer.alloc(s, (s.sampleRate * 2).asInteger, 2);
			glitch = Synth(\sdGlitch, [\bus, deskBus, \buf, glitchBuf, \exBus, ctx[\exBus]], deskOut, \addBefore);
			glitch.run(false);

			// ---- the parameter table -------------------------------------
			// Where the two outside strips start. The microphone is nearly
			// all sends, taken before a low fader: it lives in the echo.
			stripDefs = (
				mic: (fader: -32, hpf: 200, pre: 1, echo: -16, chamber: -20),
				news: (fader: -12, hpf: 180, echo: -10, chamber: -14),
				// The visitors: low in the mix and well into the effects.
				melodica: (fader: -9, hpf: 250, echo: -8, chamber: -12),
				perc: (fader: -4, hpf: 150, spring: -14, chamber: -18),
				sigh: (fader: -12, hpf: 200, chamber: -6, echo: -14),
				siren: (fader: -16, hpf: 300, echo: -4, spring: -14),
				horn: (fader: -8, hpf: 140, echo: -12, chamber: -12),
				drone: (fader: -14, hpf: 180, chamber: -6, echo: -16)
			);
			stripNames.do { |n|
				var st = strips[n], isRet = fxNames.includes(n);
				var k = { |name| (n.asString ++ "." ++ name).asSymbol };
				var own = stripDefs[n] ? ();
				var fad = (echo: 3, spring: -2, chamber: 0)[n] ? (own[\fader] ? 0);
				add.(k.("fader"), -60, if(isRet) { 12 } { 6 }, fad, { |v| st.set(\fader, dbAmp.(v)) });
				add.(k.("mute"), 0, 1, 0, { |v| st.set(\mute, v.round) }, false);
				add.(k.("hpf"), 20, 4000, if(isRet) { 150 } { own[\hpf] ? 20 }, { |v| st.set(\hpf, v) });
				add.(k.("pre"), 0, 1, own[\pre] ? 0, { |v| st.set(\pre, v.round) });
				[[\echo, \sendE, \throwE], [\spring, \sendS, \throwS], [\chamber, \sendC, \throwC]].do { |f|
					add.(k.("send_" ++ f[0]), -60, 6, own[f[0]] ? -60, { |v| st.set(f[1], dbAmp.(v)) });
					add.(k.("throw_" ++ f[0]), 0, 1, 0, { |v| st.set(f[2], v.round) }, false);
					momentary.add(k.("throw_" ++ f[0]));
				};
				// The conductor's own gain on the dry signal, in dB. Not a
				// tuning: it rests at 0. (On the effects' returns it is the
				// breath before a drop, `x_drop_gap`: the room pulled dry.)
				if(bandNames.includes(n) or: { isRet }) {
					add.(k.("ride"), -60, 0, 0, { |v| st.set(\ride, dbAmp.(v)) }, false);
				};
			};
			// The kick ducks the bass (body, character, and house/mid layer) by this much, for a quarter of a second.
			add.(\duck_db, 0, 6, 0, { |v|
				[\bass, \growl, \mid].do { |n| if(strips[n].notNil) { strips[n].set(\duckAmt, 1 - v.neg.dbamp) } };
			});
			// And the kick ducks the space (`x_space_duck`): the three
			// effects' returns and the room tone dip the same way, by up
			// to 9 dB, so the tails breathe with the groove.
			add.(\x_space_duck, 0, 9, 0, { |v|
				[\echo, \spring, \chamber, \room].do { |n| strips[n].set(\duckAmt, 1 - v.neg.dbamp) };
				resonator.set(\duckAmt, 1 - v.neg.dbamp);
			});
			// And the chords (`x_pump`): the stab, the skank, the organ and
			// the visitors that hold notes dip the same way, by up to 9 dB,
			// the pump of a house record's sidechain.
			add.(\x_pump, 0, 9, 0, { |v|
				pumped.do { |n| if(strips[n].notNil) { strips[n].set(\duckAmt, 1 - v.neg.dbamp) } };
			});
			ctx[\duck] = { |when|
				([\bass, \growl, \mid] ++ if(values[\x_space_duck] > 0) { [\echo, \spring, \chamber, \room] } { [] }
						++ if((values[\x_pump] ? 0) > 0) { pumped } { [] }).do { |n|
					if(strips[n].notNil) { s.sendBundle(when.max(0.01), strips[n].setMsg(\t_duck, 1)) };
				};
				if((values[\x_rumble] ? 0) > 0) { s.sendBundle(when.max(0.01), rumble.setMsg(\t_duck, 1)) };
				if((values[\x_space_duck] > 0) and: { (values[\x_resonator] ? 0) > 0 }) { s.sendBundle(when.max(0.01), resonator.setMsg(\t_duck, 1)) };
			};
			// More of the bottom of the bass, ahead of the master: the
			// subsonic filter and both ceilings still hold what comes out.
			add.(\bass_shelf_db, 0, 6, 0, { |v| if(strips[\bass].notNil) { strips[\bass].set(\shelf, v) } });
			add.(\dub_throw_db, -18, 6, 6, { |v| strips.do { |st| st.set(\throwLvl, v.dbamp) } });

			add.(\tape_trim, -24, 0, -6, { |v| if(tapeSynth.notNil) { tapeSynth.set(\trim, v.dbamp) } });
			add.(\tape_bpm, 50, 200, 145, { });

			add.('echo.time', 0.03, 1.5, 0.31, { |v| fx[\echo].set(\time, v) });
			add.('echo.fb', 0, 1.25, 0.55, { |v| fx[\echo].set(\fb, v) });
			add.('echo.runaway', 0, 1, 0, { |v| fx[\echo].set(\runaway, v.round) }, false);
			momentary.add('echo.runaway');
			add.('echo.run_fb', 1, 2, 1.5, { |v| fx[\echo].set(\runFb, v) });
			add.('echo.lo', 40, 1000, 220, { |v| fx[\echo].set(\loHz, v) });
			add.('echo.hi', 500, 8000, 2200, { |v| fx[\echo].set(\hiHz, v) });
			add.('echo.drive', 0, 18, 9, { |v| fx[\echo].set(\drive, v.dbamp) });
			add.('echo.wow', 0, 1, 0.3, { |v| fx[\echo].set(\wow, v) });
			add.('echo.flutter', 0, 1, 0.3, { |v| fx[\echo].set(\flutter, v) });
			add.('echo.smear', 0.02, 2, 0.4, { |v| fx[\echo].set(\smear, v) });
			add.('echo.in_hpf', 20, 1000, 180, { |v| fx[\echo].set(\inHpf, v) });
			add.('echo.width', 0, 1, 0.5, { |v| fx[\echo].set(\width, v) });
			// The second head: how loud, and where (times the first head's
			// time: 1.33 is a quarter note against the dotted eighth).
			add.('echo.head2', 0, 1, 0, { |v| fx[\echo].set(\head2, v) });
			add.('echo.head2_ratio', 0.5, 2, 4 / 3, { |v| fx[\echo].set(\ratio2, v) });
			// The frequency shifter in the loop, in Hertz a repeat.
			add.('echo.shift_hz', -40, 40, 0, { |v| fx[\echo].set(\shift, v) });
			// The strip phaser, on three places, and its speed.
			add.(\x_phase_hat, 0, 1, 0, { |v| if(strips[\hat].notNil) { strips[\hat].set(\phaser, v) } });
			add.(\x_phase_chords, 0, 1, 0, { |v|
				[\stab, \skank, \organ].do { |n| if(strips[n].notNil) { strips[n].set(\phaser, v) } } });
			add.(\x_phase_echo, 0, 1, 0, { |v| strips[\echo].set(\phaser, v) });
			add.(\x_phase_rate, 0.03, 2, 0.18, { |v| strips.do { |st| st.set(\phRate, v) } });
			// Feedback in the strip phaser, for all three places: 1 is a
			// loop gain of 0.7 (see the strip).
			add.(\x_phase_fb, 0, 1, 0, { |v| strips.do { |st| st.set(\phFb, v * 0.7) } });

			add.('spring.decay', 0.3, 8, 2.5, { |v| fx[\spring].set(\decay, v) });
			add.('spring.bright', 0, 1, 0.3, { |v| fx[\spring].set(\bright, v) });
			add.('spring.wobble', 0, 1, 0.5, { |v| fx[\spring].set(\wobble, v) });
			add.('spring.drive', 0, 18, 3, { |v| fx[\spring].set(\drive, v.dbamp) });
			add.('spring.in_hpf', 20, 1000, 200, { |v| fx[\spring].set(\inHpf, v) });
			add.('spring.lpf', 1000, 10000, 5000, { |v| fx[\spring].set(\lpf, v) });
			add.('spring.strike_db', -30, 0, -6, { |v| fx[\spring].set(\strikeLvl, v.dbamp) });

			add.('chamber.time', 0.5, 20, 5, { |v| fx[\chamber].set(\time, v) });
			add.('chamber.damp', 0, 1, 0.7, { |v| fx[\chamber].set(\damp, v) });
			add.('chamber.size', 0.5, 5, 3, { |v| fx[\chamber].set(\size, v) });
			add.('chamber.predelay', 0, 0.2, 0.04, { |v| fx[\chamber].set(\predelay, v) });
			add.('chamber.in_hpf', 20, 1000, 250, { |v| fx[\chamber].set(\inHpf, v) });
			add.('chamber.lpf', 500, 10000, 1900, { |v| fx[\chamber].set(\lpf, v) });

			// The tunnel on the echo's and the chamber's returns, and the
			// cloud beside the chamber. Each synth pauses itself at 0 and
			// is started again here.
			add.(\x_tunnel, 0, 1, 0, { |v| tunnels.do { |t| t.set(\mix, v); if(v > 0.0001) { t.run(true) } } });
			add.(\x_tunnel_tune, 0, 1, 0.35, { |v| tunnels.do { |t| t.set(\tune, v) } });
			// The sequencer says what key the riddim is in.
			ctx[\tunnelRoot] = { |hz| tunnels.do { |t| t.set(\rootHz, hz) }; ring.set(\rootHz, hz) };
			add.(\x_cloud, 0, 1, 0, { |v|
				cloud.set(\level, v);
				if(v > 0.0001) {
					if(cloudAwake.not) { cloudBuf.zero; cloudAwake = true };
					cloud.run(true);
				} { cloudAwake = false };
			});
			add.(\x_cloud_pitch, 0, 1, 0.5, { |v| cloud.set(\pitch, v) });
			// The cloud is frozen while the conductor says so (`cloud.freeze`,
			// its own) or a hand does (`cloud_freeze_now`). Neither is saved.
			freezeSet = { cloud.set(\freeze, (values['cloud.freeze'] ? 0).max(values[\cloud_freeze_now] ? 0).round) };
			add.('cloud.freeze', 0, 1, 0, { freezeSet.() }, false);
			add.(\cloud_freeze_now, 0, 1, 0, { freezeSet.() }, false);
			// The conductor's too: what the cloud holds, moved by so many
			// semitones (the held chord that leads a key change). When it
			// is let go the cloud is emptied: what it held is in the old
			// key at its own pitch. Not saved.
			add.('cloud.shift', -7, 7, 0, { |v|
				cloud.set(\shift, v);
				if((v == 0) and: { cloudShifted }) { cloudBuf.zero };
				cloudShifted = v != 0;
			}, false);
			// Kick rumble: cavernous sidechained low-end techno rumble on the kick strip.
			add.(\x_rumble, 0, 1, 0, { |v| rumble.set(\mix, v); if(v > 0.0001) { rumble.run(true) } });
			// The chorus on the chord strips (stab, skank, organ, melodica),
			// and which of its three kinds: chorus, ensemble (from a third),
			// flanger (from two thirds). Each synth pauses itself at 0.
			add.(\x_chorus, 0, 1, 0, { |v| choruses.do { |c| c.set(\mix, v); if(v > 0.0001) { c.run(true) } } });
			// The spread (`x_spread`; Eli, 2026-12-31: "another thing we
			// havent played with yet very much is stereo separation"; a
			// render of techno had its side 40 dB under its middle): each of
			// the strips that is not the bass or the drums' middle is moved
			// to a place of its own between the speakers, this far at full.
			// The bass, the kick and the snare stay in the middle. (The same
			// places as `SPREAD` in the browser engine's `dsp/engine.rs`.)
			add.(\x_spread, 0, 1, 0, { |v|
				[\hat, 0.8, \stab, -0.7, \skank, 0.7, \organ, -0.4, \melodica, 0.5, \perc, -0.9, \sigh, 0.6, \siren, -0.8,
					\horn, -0.6, \drone, 0.4].pairsDo { |n, off| strips[n] !? { |st| st.set(\bal, off * v) } };
			});
			add.(\x_chorus_kind, 0, 1, 0, { |v| choruses.do { |c| c.set(\kind, v) } });
			// The sequencer says how long a bar is: the flanger's sweep.
			ctx[\chorusBar] = { |secs| choruses.do { |c| c.set(\bar, secs) } };
			// The gated room on the snare's strip. The synth pauses itself at
			// 0. The sequencer opens the gate on a backbeat.
			add.(\x_gate, 0, 1, 0, { |v| gateRoom.set(\mix, v); if(v > 0.0001) { gateRoom.run(true) } });
			ctx[\gateOpen] = { |when|
				if((values[\x_gate] ? 0) > 0) { s.sendBundle(when.max(0.01), gateRoom.setMsg(\t_open, 1)) };
			};
			// The drum bus: one drive and one compressor over the drum strips.
			add.(\x_drum_squash, 0, 1, 0, { |v| drumSynth.set(\squash, v) });
			add.(\x_drum_drive, 0, 1, 0, { |v| drumSynth.set(\drive, v) });
			add.(\x_drum_snap, 0, 1, 0.3, { |v| drumSynth.set(\snap, v) });
			// The melodica mellowed (band.scd reads it as a note starts).
			add.(\x_melodica_mellow, 0, 1, 0, { |v| ctx[\melodicaMellow] = v });
			// The next-generation sounds (NEXT_GEN_SOUNDS.md): band.scd
			// reads each as a note starts. (`x_lead_feel` is the
			// sequencer's.)
			add.(\x_warm_crunch, 0, 1, 0, { |v| ctx[\ngWarm] = v });
			add.(\x_lead_voice, 0, 1, 0, { |v| ctx[\ngLead] = v });
			add.(\x_lead_synth, 0, 1, 0, { |v| ctx[\ngLeadSynth] = v });
			add.(\x_lead_rough, 0, 1, 0, { |v| ctx[\ngLeadRough] = v });
			add.(\x_lead_feel, 0, 1, 0, { });
			// MORE_CREATIVE_SOUNDS.md. The band's, read as a note starts:
			add.(\x_lead_weird, 0, 1, 0, { |v| ctx[\ngLeadWeird] = v });
			add.(\x_lead_style, 0, 1, 0, { });
			// The sequencer's:
			[\x_mic_collage, \x_mic_choir, \x_stereo_story, \x_space_chop, \x_world_rhythm, \x_mutate, \x_exotic_scale,
				\x_wildcard, \x_mic_synth, \x_lead_weird_b, \x_lead_weird_c, \x_lead_style_b, \x_world_rhythm_b, \x_world_rhythm_c, \x_exotic_scale_b].do { |k| add.(k, 0, 1, 0, { }) };
			// (In a function of its own: the one around it is as full of
			// names as sclang lets a function be.)
			{
			// The desk's. Each synth pauses itself at 0 and is started
			// again here.
			add.('echo.pingpong', 0, 1, 0, { |v| fx[\echo].set(\pingpong, v) });
			add.(\x_tape_age, 0, 1, 0, { |v| fx[\echo].set(\age, v) });
			// (Movement, `x_stereo_move`: each of five strips drifts round
			// its place, on a period of its own. The same as `ORBIT` in the
			// browser engine.)
			add.(\x_stereo_move, 0, 1, 0, { |v|
				[\hat, 0.3, 13, \perc, 0.3, 17, \sigh, 0.4, 23, \stab, 0.3, 29, \drone, 0.7, 37].clump(3).do { |e|
					strips[e[0]] !? { |st| st.set(\orbit, e[1] * v, \orbSecs, e[2]) } };
				moveNow = v;
				strips[\organ] !? { |st| st.set(\side, 0.4 * moveNow * sideNow) };
			});
			// Three parts of those dials with a switch of their own, each
			// 1 at rest and nothing while its dial is at 0: the pad's sides
			// breathing, the first repeat on the other side, the backwards
			// ghost before a throw.
			add.(\x_move_side, 0, 1, 1, { |v|
				sideNow = v;
				strips[\organ] !? { |st| st.set(\side, 0.4 * moveNow * sideNow) };
			});
			add.('echo.pingpong_cross', 0, 1, 1, { |v| fx[\echo].set(\cross, v) });
			add.(\x_tape_ghost, 0, 1, 1, { |v| fx[\echo].set(\ghostAmt, v) });
			add.(\x_spectral_pan, 0, 1, 0, { |v| specPans.do { |x| x.set(\mix, v); if(v > 0.0001) { x.run(true) } } });
			add.(\x_resonator, 0, 1, 0, { |v| resonator.set(\mix, v); if(v > 0.0001) { resonator.run(true) } });
			add.(\x_fx_listen, 0, 1, 0, { |v| [listenA, listenB].do { |x| x.set(\mix, v); if(v > 0.0001) { x.run(true) } } });
			add.(\x_vocode_inst, 0, 1, 0, { |v| vocodeInst.set(\mix, v); if(v > 0.0001) { vocodeInst.run(true) } });
			add.(\x_vocode_src, 0, 1, 0, { |v| vocodeInst.set(\src, v) });
			add.(\x_vocode_mute, 0, 1, 1, { });
			add.(\x_relay_sides, 0, 1, 1, { });
			add.(\x_mutate_wide, 0, 1, 1, { });
			add.(\x_scale_wide, 0, 1, 1, { });
			add.(\x_listen_throws, 0, 1, 0, { |v| listenB.set(\throws, v) });
			// (The five the critique's fixes had left, 2027-01-01, each 0 at
			// rest: the bass's level on the tunnels and the chords' phaser;
			// the catch that leaves the kick and the bass; a relay of the
			// acid line or the vocoder; just intonation on the sigh and the
			// swarm; the stereo story on a choir's bloom and the wash.)
			add.(\x_listen_ripple, 0, 1, 0, { |v| listenB.set(\ripple, v) });
			add.(\x_glitch_spare, 0, 1, 0, { |v| glitch.set(\spare, v) });
			[\x_just, \x_stereo_blooms].do { |k| add.(k, 0, 1, 0, { }) };
			ctx[\vocodeHold] = { |on, when = 0.05|
				if(on != holdNow) { holdNow = on; s.sendBundle(when.max(0.01), vocodeInst.setMsg(\hold, if(on) { 1 } { 0 })) };
			};
			ctx[\listenFlare] = { |when = 0.05|
				s.sendBundle(when.max(0.01), listenB.setMsg(\flareLen, values['echo.time'] ? 0.31, \t_flare, 1));
			};
			// (Woken with an empty tape: it sleeps with what it had, and a
			// catch in its first half second played that back.)
			add.(\x_glitch_catch, 0, 1, 0, { |v| var on = v > 0.0001; if(on and: { glitchOn.not }) { glitchBuf.zero }; glitchOn = on; glitch.run(on) });
			// What the sequencer tells these: the returns' gate, the width
			// of what is over 220 Hz, the chord, a catch, a vowel, a snag.
			// Each is sent only when it changes.
			ctx[\spaceChop] = { |g, when = 0.05|
				if((g - chopNow).abs > 0.0001) { chopNow = g; chops.do { |x| x.run(true); s.sendBundle(when.max(0.01), x.setMsg(\gain, g)) } };
			};
			ctx[\stereoWidth] = { |w, when = 0.05|
				if((w - widthNow).abs > 0.0001) { widthNow = w; s.sendBundle(when.max(0.01), deskOut.setMsg(\width, w)) };
			};
			ctx[\chordTones] = { |freqs|
				var f = (freqs ++ [0, 0, 0, 0]).keep(4);
				if(f != tonesNow) {
					tonesNow = f;
					[resonator, vocodeInst].do { |x| x.set(\f0, f[0], \f1, f[1], \f2, f[2], \f3, f[3]) };
				};
			};
			ctx[\glitchCatch] = { |len, reps, mode, when = 0.05|
				s.sendBundle(when.max(0.01), glitch.setMsg(\len, len, \reps, reps, \mode, mode, \t_catch, 1));
			};
			ctx[\vocodeStep] = { |vowel, stepDur, when = 0.05|
				s.sendBundle(when.max(0.01), vocodeInst.setMsg(\vowel, vowel, \stepDur, stepDur, \t_step, 1));
			};
			ctx[\tapeSnag] = { |secs, when = 0.05|
				s.sendBundle(when.max(0.01), fx[\echo].setMsg(\snagAmt, secs, \t_snag, 1));
			};
			ctx[\tapeGhost] = { |secs, when = 0.05|
				s.sendBundle(when.max(0.01), fx[\echo].setMsg(\ghostLen, secs, \t_ghost, 1));
			};
			}.value;
			// The ring modulator on the echo's return, and its sine's pitch:
			// fixed under a half, tuned to the key from a half. The synth
			// pauses itself at 0 and is started again here.
			add.(\x_ring, 0, 1, 0, { |v| ring.set(\mix, v); if(v > 0.0001) { ring.run(true) } });
			add.(\x_ring_tune, 0, 1, 0, { |v| ring.set(\tune, v) });

			add.(\bus_sweep, 20, 4000, 20, { |v| deskOut.set(\sweep, v) }, false);
			add.(\bus_drive, 0, 18, 6, { |v| deskOut.set(\drive, v.dbamp) });
			add.(\bus_makeup, 0, 6, 0, { |v| deskOut.set(\makeup, v.dbamp) });
			// The preamp ahead of the bus drive, pushed.
			add.(\x_console, 0, 1, 0, { |v| deskOut.set(\console, v) });

			add.(\glue_on, 0, 1, 1, { |v| ctx[\setGlue].(v.round) });
			add.(\glue_thresh, -30, 0, -12, { |v| master.set(\glueThresh, v.dbamp) });
			add.(\glue_ratio, 1, 6, 2, { |v| master.set(\glueSlope, 1 / v) });
			add.(\glue_makeup, 0, 9, 2, { |v| master.set(\glueMakeup, v.dbamp) });
			// The glue listens above 120 Hz only, so the bass does not
			// make it work and the drums do not pull the bass down.
			add.(\glue_sc_hpf, 0, 1, 0, { |v| master.set(\glueScHpf, v.round) });

			// How many of the recordings' slices play at tape speed: five
			// in nine of those at half speed, the rest down a fifth.
			add.(\x_varispeed, 0, 1, 0.45, { });
			// How many of the recordings' slices play backwards, and how
			// deeply the spoken lines pulse in time.
			add.(\x_reverse, 0, 1, 0, { });
			add.(\x_news_pulse, 0, 1, 0, { });
			// Voice and MC variety: at 0 both sound exactly as before.
			add.(\x_news_vary, 0, 1, 0, { });
			// The vocoder's own colours, each a share of the lines: a bigger
			// or smaller mouth, slow or fast bands, one note or a whisper
			// for the chord, held vowels and a held last one, another
			// speaker. And the ensemble, which is an amount.
			add.(\x_news_formant, 0, 1, 0, { });
			add.(\x_news_smear, 0, 1, 0, { });
			add.(\x_news_carrier, 0, 1, 0, { });
			add.(\x_news_freeze, 0, 1, 0, { });
			add.(\x_news_ensemble, 0, 1, 0, { });
			add.(\x_news_voices, 0, 1, 0, { });
			add.(\x_mic_vary, 0, 1, 0, { });
			add.(\x_mic_stretch, 0, 1, 0, { });
			add.(\x_mic_inst, 0, 1, 0, { });
			add.(\x_mic_brazil, 0, 1, 0, { });
			add.(\mic_on, 0, 1, 1, { });
			add.(\news_on, 0, 1, 1, { });
			add.(\room_on, 0, 1, 0, { |v| room.set(\on, v.round) }, false);
			add.(\room_hum, -80, -30, -48, { |v| room.set(\hum, v.dbamp) });
			add.(\room_air, -80, -30, -40, { |v| room.set(\air, v.dbamp) });
			// -46 at first. Once the main volume became the volume it was
			// a hiss far above any record's (a floor of -53 dBFS above
			// 10 kHz, measured), and Eli heard it.
			add.(\room_hiss, -80, -30, -70, { |v| room.set(\hiss, v.dbamp) });
			// -14 at first, a guess. Eli heard it as a fault once the hiss
			// was gone, so it is off until he asks for some.
			add.(\room_crackle, -80, 0, -80, { |v| room.set(\crackle, if(v <= -79.5) { 0 } { v.dbamp }) });

			s.sync;
			order.do { |key| params[key][\func].(values[key]) };
			s.sync;

			// ---- out to the panel ------------------------------------------
			// In chunks: one OSC packet with everything would be large.
			sendDesk = { |keys|
				(keys ? order).asArray.clump(40).do { |chunk|
					panelAddr.sendMsg('/sd/desk',
						*chunk.collect { |key| [key.asString, values[key].asFloat] }.flatten);
				};
			};
			sendSpec = {
				panelAddr.sendMsg('/sd/strips', *stripNames.collect(_.asString));
				order.asArray.clump(30).do { |chunk|
					panelAddr.sendMsg('/sd/spec', *chunk.collect { |key|
						[key.asString, params[key][\lo].asFloat, params[key][\hi].asFloat]
					}.flatten);
				};
				sendKinds !? { |f| f.value };
			};
			sendTape = {
				panelAddr.sendMsg('/sd/tape', tapeNames.size,
					if(tapeSynth.notNil and: { tapeRun == 1 }) { 1 } { 0 },
					tapePos.asFloat, tapeDur.asFloat);
			};

			release = {
				momentary.do { |key|
					// Only what a hand holds: a throw or a runaway of the
					// conductor's own plays on when a phone goes away.
					if(((ctx[\condHolds] !? { |f| f.(key) }) ? false).not) {
						if(values[key] != 0) { set.(key, 0) };
						ctx[\onManual] !? { |f| f.(key, 0) };
					};
				};
				sendDesk.(momentary);
			};

			// Every dial as a tuning: name -> value.
			tuning = {
				var out = Dictionary.new;
				// What the conductor is playing at this moment is a gesture
				// and not a tuning: those keep what was saved before.
				var held = (ctx[\condHeld] !? { |fn| fn.value }) ? [];
				preset.keysValuesDo { |k, v| out[k.asString] = v.asFloat };
				order.do { |key|
					if(noSave.includes(key).not) {
						// A dial that leans on this riddim (Between tracks)
						// is saved where the hand left it.
						if(leanMap[key].notNil) { out[key.asString] = leanMap[key] } {
						if(held.includes(key)) {
							// A control the conductor has borrowed is saved
							// where the hand left it.
							var b = ctx[\condBase] !? { |fn| fn.(key) };
							if(b.notNil) { out[key.asString] = b } {
								if(out[key.asString].isNil) { out[key.asString] = params[key][\def] };
							};
						} { out[key.asString] = (ctx[\condResting] !? { |fn| fn.(key) }) ? values[key] } };
					};
				};
				out;
			};
			writeTuning = { |path, out, head|
				var f = File(path, "w"), ok = f.isOpen;
				if(ok) {
					f.write(head);
					out.keys.asArray.sort.do { |k| f.write("%: %\n".format(k, out[k].round(0.0001))) };
					f.close;
				} { "DESK could not write %".format(path).postln };
				ok;
			};
			save = {
				var out = tuning.();
				if(writeTuning.(presetPath, out, "# The desk's saved tuning. Written by the engine when \"Save tuning\" is\n"
						++ "# pressed in the panel, read when the engine starts. Commit it when it is\n"
						++ "# good. Unknown names are kept; out-of-range values are clipped.\n")) {
					preset = out;
					("DESK saved " ++ presetPath).postln;
					panelAddr.sendMsg('/sd/saved', 1);
				};
			};

			// ---- presets -----------------------------------------------------
			// A name is lower-case letters, digits, spaces, - and _, at
			// most 24 of them: it becomes a file name.
			cleanName = { |n|
				n.asString.toLower.select { |c| c.isAlphaNum or: { "-_ ".includes(c) } }.keep(24).stripWhiteSpace;
			};
			sendPreset = { panelAddr.sendMsg('/sd/preset', presetName, if(presetDirty) { 1 } { 0 }) };
			// Load one: every dial goes where the file has it, and a dial
			// the file does not name goes to its built-in value, so a
			// preset from before a control existed plays as it did then.
			// What the hand left is forgotten, and Reset comes back here:
			// the next start is this preset as its file then has it, and
			// over it what is moved from here on. (Every dial used to be
			// written down as if a hand had set it, so a preset changed
			// in the repo was not heard where that preset was the one
			// loaded: the old numbers came back over the new file at
			// every start, until the preset was chosen again.)
			loadPreset = { |name|
				var path = presetDir +/+ name ++ ".yaml", y;
				if(File.exists(path)) { y = path.parseYAMLFile };
				if(y.isKindOf(Dictionary)) {
					var out = Dictionary.new;
					turned.(y).keysValuesDo { |k, v| out[k] = v.asFloat };
					leanForget.();
					last = Dictionary.new;
					order.do { |key|
						if(noSave.includes(key).not) {
							set.(key, out[key.asString] ? params[key][\def]);
						};
					};
					preset = out;
					lastDirty = true;
					presetName = name; presetDirty = false;
					File.mkdir(root +/+ "state");
					File.use(presetNamePath, "w", { |f| f.write(name) });
					ctx[\onReset] !? { |f| f.value };
					// The desk's tempo is the riddim's while the band plays,
					// and not the one the preset was saved under.
					ctx[\bandTempo] !? { |f| f.value };
					sendDesk.();
					"DESK preset % loaded".format(name).postln;
				} { "DESK no preset %".format(name).postln };
				sendPreset.();
			};
			// ---- the station ------------------------------------------------
			// Two presets and the clock. Every dial a preset holds sits
			// between the day preset's value and the night preset's: wholly
			// the night's at three in the morning, wholly the day's at three
			// in the afternoon, half way at nine. (The same curve the
			// conductor's "night" follows.) Switches, which have no half
			// way, change over at nine.
			//
			// The dials move when a riddim starts and at no other time, to
			// where the clock had the mix at that moment. So a riddim is
			// written and scripted once, nothing changes under a note, and
			// joining half way through gives the same desk as having been
			// there. The dials that write the notes and set the tempo are
			// read by the clock for each riddim as it lays out the day
			// (`stationFeel`), so the timetable never jumps either.
			//
			// A dial moved by hand is the hand's until the next riddim
			// starts, except those note-writing dials, which are the
			// station's while it is on. Off, every dial goes back to where
			// the hand last left it. Loading a preset by hand, or Reset,
			// turns the station off.
			stSkip = IdentitySet[\band_hand, \cond_auto, \tape_bpm, 'echo.time'];
			// What kind of dial each one is (2026-12-29), for the pages'
			// marking and for the conductor, which wanders only on dials
			// of sound. The timetable's deal another riddim, so the music
			// jumps; the riddim's write what is played, so the pattern
			// changes under the listener; every other dial is sound, or
			// what the conductor does with it. Which is which is in
			// `config/dials.tsv` (`time`, `riddim`).
			kindTime = IdentitySet.new; kindRiddim = IdentitySet.new;
			dialTable.keysValuesDo { |k, t|
				if(t[\kind] == 2) { kindTime.add(k) };
				if(t[\kind] == 1) { kindRiddim.add(k) };
			};
			ctx[\dialKind] = { |key| if(kindTime.includes(key)) { 2 } { if(kindRiddim.includes(key)) { 1 } { 0 } } };
			// To the panel: how many of the riddim's, those, then the timetable's.
			sendKinds = {
				var rd = kindRiddim.asArray.select { |k| params[k].notNil }.sort, tt = kindTime.asArray.select { |k| params[k].notNil }.sort;
				panelAddr.sendMsg('/sd/kinds', rd.size, *((rd ++ tt).collect(_.asString)));
			};
			// A switch or a choice (`snap` in `config/dials.tsv`): the
			// station takes one side or the other.
			stSnap = IdentitySet.new;
			dialTable.keysValuesDo { |k, t| if(t[\snap]) { stSnap.add(k) } };
			stFeel = (slow: \feel_slow, sparse: \feel_sparse, static: \feel_melodic, bass: \feel_bass,
				restless: \feel_restless, phrygian: \x_phrygian, offbeat: \x_offbeat, phrase4: \x_phrase4, poly: \x_poly,
				fourFloor: \x_four_floor, fast: \x_fast, dancehall: \x_dancehall, short: \feel_short, subject: \x_subject, gap: \feel_gap,
				houseBpm: \x_house_bpm, major: \x_major, steppers: \x_steppers, ab: \x_grime_ab,
				unlock: \x_bass_unlock, notes: \x_bass_notes, notesKind: \x_bass_notes_kind, turn: \x_bass_turn, chords: \x_chords_more,
				bassB: \feel_bass_b, bassC: \feel_bass_c, bassD: \feel_bass_d, within: \x_bass_within, join: \x_bass_join);
			stRead = { |name|
				var path = presetDir +/+ name ++ ".yaml", y, out;
				if(name.notEmpty and: { File.exists(path) }) { y = path.parseYAMLFile };
				if(y.isKindOf(Dictionary)) {
					out = Dictionary.new;
					turned.(y).keysValuesDo { |k, v| out[k] = v.asFloat };
				};
				out;
			};
			// How long one turn from day to night and back takes, in
			// seconds: a day unless the panel asks for one of the shorter
			// ones.
			stPeriodOf = { |v|
				var p = (v ? 86400).asFloat.round.asInteger;
				if([1200, 3600, 7200, 14400, 28800].includes(p)) { p } { 86400 };
			};
			// How much of the night there is at a moment: 0 to 1. A turn
			// shorter than a day starts all day and is all night half way
			// through: with an hour, day on the hour and night at half past.
			// The turns are counted from local midnight.
			stNightAt = { |t|
				var local = t + (ctx[\tzOffset] ? 0);
				if(stPeriod >= 86400) {
					var hour = (local % 86400) / 3600;
					(((hour - 3) * 2pi / 24).cos * 0.5) + 0.5;
				} {
					0.5 - ((((local % stPeriod) / stPeriod) * 2pi).cos * 0.5);
				};
			};
			// One dial, `x` of the way from the day preset to the night one.
			// A dial a preset does not name is at its built-in value there,
			// as it is when that preset is loaded.
			stMix = { |key, x|
				var p = params[key];
				var a = (stA[key.asString] ? p[\def]).clip(p[\lo], p[\hi]), b = (stB[key.asString] ? p[\def]).clip(p[\lo], p[\hi]);
				if(stSnap.includes(key) or: { key.asString.endsWith(".pre") }) { if(x < 0.5) { a } { b } } { a + ((b - a) * x) };
			};
			// Put every saved dial where `want` has it. What the conductor
			// is playing at this moment is left to it; what it has borrowed
			// is told where the control now rests.
			stSetAll = { |want|
				var held = (ctx[\condHeld] !? { |fn| fn.value }) ? [], moved = List.new;
				order.do { |key|
					if(noSave.includes(key).not and: { stSkip.includes(key).not }) {
						var v = want.(key);
						if(held.includes(key)) {
							(ctx[\condRebase] !? { |fn| fn.(key, v) });
						} {
							ctx[\condForget] !? { |fn| fn.(key) };
							if((values[key] - v).abs > 0.000001) { set.(key, v); moved.add(key) };
						};
					};
				};
				if(moved.notEmpty) { sendDesk.(moved) };
				moved.size;
			};
			// `t` is when the riddim in play started.
			stApply = { |t|
				if(stOn and: { stA.notNil } and: { stB.notNil }) {
					var x = stNightAt.(t), n = stSetAll.({ |key| stMix.(key, x) });
					if((x - stX).abs > 0.0005) {
						"DESK station: % of the way from % to %, % dials moved".format(x.round(0.001), stDay, stNight, n).postln;
					};
					stX = x;
					sendStation.();
				};
			};
			// (And over the mix, the lean of the riddim in play where the band
			// is playing: "between tracks", below.)
			stNow = { ctx[\seq] !? { |sq| riddimDials.(ctx[\schedule].(sq.now), sq.running, true) } };
			// Off: back to where the hand last left each dial, which is
			// where the engine would start with them.
			stRestore = {
				stSetAll.({ |key|
					var p = params[key], v = last[key.asString] ? preset[key.asString];
					(if(v.notNil) { v.asFloat } { p[\def] }).clip(p[\lo], p[\hi]);
				});
			};
			stWrite = {
				File.mkdir(root +/+ "state");
				File.use(stationPath, "w", { |f| f.write("%\n%\n%\n%\n".format(if(stOn) { 1 } { 0 }, stDay, stNight, stPeriod)) });
			};
			// A preset was loaded by hand, or the desk reset: the dials are
			// already where they should be.
			stOff = { if(stOn) { stOn = false; stX = -1; stWrite.(); sendStation.() } };
			sendStation = {
				panelAddr.sendMsg('/sd/station', if(stOn) { 1 } { 0 }, stDay, stNight,
					(if(stOn and: { stX >= 0 }) { stX } { stNightAt.(Date.getDate.rawSeconds) }).asFloat, stPeriod);
			};
			// For the clock: the note-writing dials for a riddim starting
			// at `t`, or nil with the station off; and what the day's
			// timetable then depends on.
			ctx[\stationFeel] = { |t|
				if(stOn and: { stA.notNil } and: { stB.notNil }) {
					var x = stNightAt.(t), out = ();
					stFeel.keysValuesDo { |name, key|
						out[name] = if(params[key].isNil) { ctx[\feelDefault][name] } {
							(if(name == \static) { ctx[\feelFlip].(stMix.(key, x)) } { stMix.(key, x) }).round(if([\bass, \fourFloor, \dancehall, \houseBpm, \bassB, \bassC, \bassD].includes(name)) { 1 } { 0.05 }) };
					};
					// (A tempo pin rides in House tempo's slot, as `feelNow` has it.)
					if(params[\x_tempo_pin].notNil and: { stMix.(\x_tempo_pin, x) >= 60 }) { out[\houseBpm] = stMix.(\x_tempo_pin, x).round };
					// (The bass from track to track, as `feelNow` has it.)
					out[\free] = if(params[\x_bass_free].notNil) { stMix.(\x_bass_free, x).round(0.05) } { 0 };
					out[\wander] = if(params[\x_wander].notNil) { stMix.(\x_wander, x).round(0.05) } { 0 };
					out;
				} { nil };
			};
			ctx[\stationKey] = { if(stOn) { [stDay, stNight, stRev, stPeriod] } { nil } };
			// (For the clock: the catalog of classic basslines goes by it.)
			ctx[\presetName] = { presetName };
			ctx[\stationApply] = { |t| stApply.(t) };
			// ---- between tracks -------------------------------------------
			// One dial, Between tracks (`x_between`, the conductor adds it):
			// each riddim leans a few of the preset's dials when it starts,
			// and they stay there until the next riddim, which leans a
			// different few. The same code is in `music/lean.rs`.
			//
			// Three rules keep the preset the preset. A dial at the bottom
			// of its range is not moved, and one that is up never reaches
			// the bottom: a track gains no part and loses none. A few dials
			// a track (2 at a touch of the dial, 4 at half, 6 at full), and
			// never more than half of those that are up. And only the dials
			// on this list lean: the tempo, the scale, the pickers, the
			// switches, the levels and whatever else reaches the sub are
			// the preset's alone.
			//
			// The lean is a function of the day, the riddim's place in it
			// and where the dials stand, and of nothing remembered. The
			// first seven write the notes by way of the clock's feel: those
			// are leant as the day is laid out (`leanFeel`), from the feel
			// alone, so that the timetable is still a function of the time.
			// The others are set on the desk when the riddim starts
			// (`riddimDials`). Where the hand left a dial is kept
			// (`leanMap`): that is what is saved, what a preset holds and
			// what the next lean is taken around.
			//
			// Each: the dial, how much of the lean it takes, a dial that
			// must be up for it to be heard at all, and what "This track:"
			// says when it leans up, and down. The order is the order the
			// random numbers are dealt in: a new one goes at the end, in
			// both engines.
			leanKeys = [
				[\feel_sparse, 0.5, nil, "sparser", "busier"],
				[\feel_restless, 0.5, nil, "more restless", "calmer"],
				[\feel_melodic, 0.5, nil, "more melodic", "less melodic"],
				[\x_subject, 1, nil, "more of the bass's subject", "less of the bass's subject"],
				[\x_offbeat, 1, nil, "more phrases off the one", "fewer phrases off the one"],
				[\x_phrase4, 1, nil, "more four-bar phrases", "fewer four-bar phrases"],
				[\x_poly, 1, nil, "more odd cycles", "fewer odd cycles"],
				[\x_octave, 1, nil, "more octave drops", "fewer octave drops"],
				[\x_voicing, 1, nil, "wider voicings", "closer voicings"],
				[\x_ext9, 1, nil, "more ninths and elevenths", "fewer ninths and elevenths"],
				[\x_riff_busy, 1, \x_house_chords, "a busier riff", "a simpler riff"],
				[\x_pad, 1, nil, "more pad", "less pad"],
				[\x_arp, 1, nil, "more arpeggio", "less arpeggio"],
				[\x_ghosts, 1, nil, "more ghost notes", "fewer ghost notes"],
				[\x_pocket, 1, nil, "a deeper pocket", "a straighter pocket"],
				[\x_shuffle, 1, nil, "more shuffle", "less shuffle"],
				[\x_drive_hat, 1, nil, "more driving hats", "fewer driving hats"],
				[\x_shaker, 1, nil, "more shaker", "less shaker"],
				[\x_congas, 1, nil, "more congas", "fewer congas"],
				[\x_break_chop, 1, \x_break, "a break chopped more", "a break chopped less"],
				[\x_break_swing, 1, \x_break, "more swing in the break", "less swing in the break"],
				[\x_triplets, 1, nil, "more triplets", "fewer triplets"],
				[\x_stutter, 1, nil, "more rolls", "fewer rolls"],
				[\feel_crunch, 1, nil, "crunchier", "cleaner"],
				[\feel_deep, 1, nil, "deeper", "lighter"],
				[\feel_synth, 1, nil, "more synth", "more struck and plucked"],
				[\x_drift, 1, nil, "more drift", "steadier"],
				[\x_chord_fm, 1, nil, "more metal in the chords", "less metal in the chords"],
				[\x_squelch, 1, nil, "more squelch", "less squelch"],
				[\bass_presence, 1, nil, "more bass presence", "a barer bass"],
				[\feel_wander, 1, nil, "a bass that roams more", "a bass that roams less"],
				[\x_persona, 1, nil, "one bass character at a time", "the bass's characters blended"],
				[\x_fold, 1, nil, "more fold in the bass", "less fold in the bass"],
				[\x_tail, 1, nil, "more sinking tails", "fewer sinking tails"],
				[\x_reese_move, 1, \x_bass_layer, "more reese movement", "less reese movement"],
				[\x_kick_punch, 1, nil, "a punchier kick", "a rounder kick"],
				[\x_kit, 1, nil, "more machine in the drums", "less machine in the drums"],
				[\x_gate, 1, nil, "more gated room", "less gated room"],
				[\x_break_grit, 1, \x_break, "a grittier break", "a cleaner break"],
				[\x_break_squash, 1, \x_break, "a break squashed more", "a break squashed less"],
				[\x_strip_sweep, 1, nil, "more strip sweeps", "fewer strip sweeps"],
				[\x_recede, 1, nil, "voices recede more", "voices recede less"],
				[\x_bass_throw, 1, nil, "more bass throws", "fewer bass throws"],
				[\x_kick_throw, 1, nil, "more kick throws", "fewer kick throws"],
				[\x_brake, 1, nil, "more tape brakes", "fewer tape brakes"],
				[\x_aux_catch, 1, nil, "more catch and hold", "less catch and hold"],
				[\x_melodica, 1, nil, "more melodica", "less melodica"],
				[\x_horn, 1, nil, "more horn", "less horn"],
				[\x_perc, 1, nil, "more hand drums", "fewer hand drums"],
				[\x_sigh, 1, nil, "more sighs", "fewer sighs"],
				[\x_siren, 1, nil, "more siren", "less siren"],
				[\x_drone, 1, nil, "more drone", "less drone"],
				[\x_breakdown, 1, nil, "more breakdowns", "fewer breakdowns"],
				[\x_rewind, 1, nil, "more rewinds", "fewer rewinds"]
			];
			leanUp = { |v, p| (v - p[\lo]) > (0.0005 * (p[\hi] - p[\lo])) };
			// The two numbers of each dial for a riddim: one for the
			// shuffle, one for how far.
			leanDraws = { |day, k|
				var mix = ctx[\seedMix], f = ctx[\rngMake].(mix.(mix.(mix.(day, 4242), k + 1), 7919));
				leanKeys.collect { var a = f.value, b = f.value; [a, b] };
			};
			// How many of each class lean: of the clock's seven, of the desk's.
			leanCounts = { |x, up|
				var n = (2 + (4 * x)).round.asInteger, upsF = up.keep(7).count { |u| u }, upsD = up.drop(7).count { |u| u };
				var nf = if(upsF == 0) { 0 } { min(if(n >= 4) { 2 } { 1 }, max(upsF div: 2, 1)) };
				[nf, if(upsD == 0) { 0 } { min(n - nf, max(upsD div: 2, 1)) }];
			};
			// Which dials of a class lean on the k-th riddim of a day: those
			// that are up, shuffled by the riddim's numbers, the first few
			// taken. The ones the riddim before would have drawn are left
			// out where there are others, so that two tracks in a row do
			// not differ in the same thing.
			leanChoose = { |day, k, x, feelClass, up|
				var cn = leanCounts.(x, up), nf = cn[0], n = if(feelClass) { cn[0] } { cn[1] }, taken = [];
				if(n > 0) {
					var range = if(feelClass) { (0..6) } { (7..(leanKeys.size - 1)) };
					var order = { |kk|
						var dr = leanDraws.(day, kk);
						range.select { |i| up[i] }.sort { |a, b| if(dr[a][0] == dr[b][0]) { a < b } { dr[a][0] < dr[b][0] } };
					};
					var now = order.(k), prev = if(k > 0) { order.(k - 1).keep(n) } { [] };
					var list = now.reject { |i| prev.includes(i) } ++ now.select { |i| prev.includes(i) };
					taken = list.keep(n);
					// A track differs in how it sounds and in what it plays,
					// where the preset has a dial of each up.
					if(feelClass.not and: { n >= 2 }) {
						var rid = { |i| kindRiddim.includes(leanKeys[i][0]) };
						if(taken.any { |i| rid.(i).not }.not) {
							var s = list.detect { |i| rid.(i).not };
							if(s.notNil) { taken[n - 1] = s };
						};
						if((nf == 0) and: { taken.any(rid).not }) {
							var r = list.detect(rid);
							if(r.notNil) { taken[n - 2] = r };
						};
					};
				};
				taken;
			};
			// How far one dial leans. `room` is how far it is from the
			// nearer end, and no more than three tenths of its range: a dial
			// near either end hardly moves, one in the middle moves most,
			// and nothing reaches an end. (`step`: the clock's seven go in
			// twentieths, as the clock rounds them. Rounded to the bottom or
			// the top, it stays a step inside, or where it was.)
			leanValue = { |v, lo, hi, x, w, u, step|
				var room = min(min(v - lo, hi - v), 0.3 * (hi - lo)).max(0);
				(v + (x * w * room * ((2 * u) - 1))).round(step).clip(min(v, lo + step), max(v, hi - step));
			};
			// The dial itself, in twentieths, as the clock's key has it.
			leanX = { ((values[\x_between] ? 0)).round(0.05) };
			// What a hand has taken of the clock's seven on a riddim.
			leanSkip = { |day, k| if(leanHandAt == [day, k]) { leanHand.asArray.select { |i| (i < 7) or: { i == bassAt.() } }.sort } { [] } };
			// Where the hand left a dial: its own value unless it leans.
			// (A dial the conductor has borrowed is where it will be put
			// back, not where the gesture has it: a wildcard's plot twist
			// had the chopped space up in its second act, the track's
			// wander was worked out again, took that for the hand's and
			// kept the chopper for the rest of the track. 2027-01-01.)
			leanCentre = { |key|
				leanMap[key] ? (if(((ctx[\condHeld] !? { |fn| fn.value }) ? []).includes(key)) {
					(ctx[\condBase] !? { |fn| fn.(key) }) ? values[key] } { (ctx[\condResting] !? { |fn| fn.(key) }) ? values[key] });
			};
			ctx[\deskCentre] = leanCentre;
			// For the clock's key: the dial, and what a hand holds of the
			// seven on which riddim.
			ctx[\leanState] = {
				var x = leanX.(), sk = if(leanHandAt.notNil) { leanSkip.(leanHandAt[0], leanHandAt[1]) } { [] };
				var on = (x >= 0.025) or: { (values[\x_bass_free] ? 0) > 0 } or: { (values[\x_wander] ? 0) >= 0.025 };
				if(on and: { sk.notEmpty }) { [x, leanHandAt[0], leanHandAt[1], sk] } { [x, nil, nil, []] };
			};
			// The bass from track to track (Eli, 2027-01-01, q293 to q305:
			// "c is cool but this should all also wander between tracks",
			// "wander to 40 max"). Free bass (`x_bass_free`): a track
			// takes a place between the preset's bass and a free one
			// (Restless and Melodic full, no subject), as far along as the
			// dial times the track's number. Wander (`x_wander`): Unlock
			// and More notes are ceilings, and a track takes a place
			// between nothing and where the hand left each. A hand that
			// moves one of `bassKeys` on a riddim has that riddim's bass
			// as the dials say. `bass_wander` in lean.rs.
			bassAt = { leanKeys.size + wandKeys.size + wildKeys.size + poolKeys.size };
			bassKeys = [\feel_restless, \feel_melodic, \x_subject, \x_bass_unlock, \x_bass_notes, \x_bass_turn];
			bassWander = { |day, k, feel, ls|
				var free = feel[\free] ? 0, w = feel[\wander] ? 0, out = feel;
				var skip = if((ls[1] == day) and: { ls[2] == k }) { ls[3] } { [] };
				if(skip.includes(bassAt.()).not and: { (free > 0) or: { w >= 0.025 } }) {
					var mix = ctx[\seedMix], f = ctx[\rngMake].(mix.(mix.(mix.(day, 4242), k + 1), 86028121));
					var u0 = f.value, u1 = f.value, u2 = f.value, u3 = f.value;
					out = feel.copy;
					if(free > 0) {
						var a = free.clip(0, 1) * u0;
						out[\restless] = (feel[\restless] + (a * (1 - feel[\restless]))).round(0.05);
						out[\static] = (feel[\static] * (1 - a)).round(0.05);
						out[\subject] = (feel[\subject] * (1 - a)).round(0.05);
					};
					if(w >= 0.025) {
						w = w.clip(0, 1);
						out[\unlock] = ((feel[\unlock] ? 0) * (1 - (w * (1 - u1)))).round(0.05);
						out[\notes] = ((feel[\notes] ? 0) * (1 - (w * (1 - u2)))).round(0.05);
						// (The turnaround bar does not scale: one track in
						// three is without it.)
						if(u3 < (w / 3)) { out[\turn] = 0 };
					};
				};
				out;
			};
			// The feel of the k-th riddim of a day with its lean in.
			ctx[\leanFeel] = { |day, k, feel, ls|
				var x = ls[0], out = feel;
				if(x >= 0.025) {
					var flip = ctx[\feelFlip], dr = leanDraws.(day, k), up = Array.fill(leanKeys.size, false);
					var v = [feel[\sparse], feel[\restless], flip.(feel[\static]), feel[\subject], feel[\offbeat], feel[\phrase4], feel[\poly]];
					var skip = if((ls[1] == day) and: { ls[2] == k }) { ls[3] } { [] };
					7.do { |i| up[i] = v[i] > 0.0005 };
					leanChoose.(day, k, x, true, up).do { |i|
						if(skip.includes(i).not) { v[i] = leanValue.(v[i], 0, 1, x, leanKeys[i][1], dr[i][1], 0.05) };
					};
					out = feel.copy;
					out[\sparse] = v[0]; out[\restless] = v[1]; out[\static] = flip.(v[2]).round(0.05);
					out[\subject] = v[3]; out[\offbeat] = v[4]; out[\phrase4] = v[5]; out[\poly] = v[6];
				};
				bassWander.(day, k, out, ls);
			};
			// ---- wander (`x_wander`, `x_wander_move`) ----
			// Eli, 2026-12-30 (ab/THESES.md, T15): on the dials of tone he
			// would rather have a range than a value, and wants both a new
			// place on the dial for each track and the dial moving while
			// the track plays. `music/lean.rs` has the same code and says
			// what each number is for. Each: the dial, a dial that must be
			// up for it to be heard, the highest place a track takes (a
			// share of the range), bars there and back, and the words.
			wandKeys = [
				[\x_kit, nil, 1.0, 32, "more machine in the drums", "less machine in the drums"],
				[\x_squelch, nil, 0.9, 16, "more squelch", "less squelch"],
				[\x_reese_move, \x_bass_layer, 0.8, 16, "more reese movement", "less reese movement"],
				[\feel_crunch, nil, 0.8, 32, "crunchier", "cleaner"],
				[\x_warm_crunch, nil, 1.0, 32, "warmer grit", "a harder crunch"],
				[\x_break_grit, \x_break, 0.8, 16, "a grittier break", "a cleaner break"],
				[\x_chord_fm, nil, 0.8, 16, "more metal in the chords", "less metal in the chords"],
				// (Eli, 2026-12-31, q116 to q120. After the seven, so the
				// seven's numbers are the ones they had.)
				[\x_gate, nil, 0.5, 32, "more gated room", "less gated room"],
				[\bass_presence, nil, 0.8, 16, "more bass presence", "a barer bass"],
				[\x_super, nil, 1.0, 16, "more supersaw", "less supersaw"],
				// (Eli, 2026-12-31 evening, q250 to q258: each of these has
				// a range of its own, the lowest place a track takes as the
				// seventh number, and the movement keeps to it (the ninth);
				// the eighth is the share of tracks that have it at all.)
				['echo.pingpong', nil, 0.8, 16, "more ping-pong", "less ping-pong", 0.5, 1, true],
				[\x_space_chop, nil, 0.5, 16, "space chopped harder", "space chopped softer", 0.25, 1, true, true],
				[\x_fx_listen, nil, 0.4, 32, "the effects listen more", "the effects listen less", 0.25, 0.5, true],
				[\x_resonator, nil, 0.6, 32, "the drums sing more", "the drums sing less", 0.25, 0.5, true]
			];
			// Whether a riddim has the `j`th of them at all.
			wandSome = { |day, k, j|
				var mix = ctx[\seedMix], sh = wandKeys[j][7] ? 1;
				(sh >= 1) or: { ctx[\rngMake].(mix.(mix.(mix.(mix.(day, 4242), k + 1), 32452843), j)).value < sh };
			};
			// A riddim's two numbers for each: where on the dial, and
			// whether it moves on this track.
			wandDraws = { |day, k|
				var mix = ctx[\seedMix], f = ctx[\rngMake].(mix.(mix.(mix.(day, 4242), k + 1), 104729));
				wandKeys.collect { var a = f.value, b = f.value; [a, b] };
			};
			// A track's place on a dial the hand left at `c`.
			wandPlace = { |c, lo, hi, top, x, u, floor = 0.08|
				var r = hi - lo;
				var loT = min(c, max(lo + (floor * r), c - (0.45 * r)));
				var hiT = max(c, min(lo + (top * r), c + (0.25 * r)));
				var t = if(u < 0.5) { c - ((c - loT) * (1 - (2 * u))) } { c + ((hiT - c) * ((2 * u) - 1)) };
				(c + (x * (t - c))).round(0.001 * r);
			};
			// Where a moving dial is at a bar of its track: at its place,
			// or on the way out and back within one stretch of `len` bars.
			// (With `rest`, the chopper's: a stretch that goes down goes
			// `x` of the way to the bottom of the dial, whatever `within`
			// is, and is there for the middle two fifths of the
			// stretch. Eli, 2027-01-01, q356: "off, in to 50, and off
			// again" over a steady 40.)
			wandAt = { |place, lo, hi, x, len, bar, day, k, j, within, rest = false|
				var r = hi - lo, b = max(bar, 0) / len, block = b.floor, ph = b - block;
				var mix = ctx[\seedMix], f = ctx[\rngMake].(mix.(mix.(mix.(mix.(day, 4242), k + 1), 15485863 + j), block + 1));
				var still = f.value, depth = f.value, dir = f.value;
				if(still >= 0.5) { place } { if(rest and: { dir < 0.5 }) {
					var t = place + (x * (lo - place));
					(place + ((t - place) * (0.8 * (1 - cos(2pi * ph))).min(1))).round(0.01 * r);
				} {
					var low = if(within.isNil) { lo } { min(within[0], place) }, high = if(within.isNil) { hi } { max(within[1], place) };
					var down = max(low, place - (0.45 * r)), up = min(high, place + (0.45 * r));
					var end = if(((dir < 0.5) and: { (place - down) >= (0.1 * r) }) or: { (up - place) < (0.1 * r) }) { down } { up };
					var t = place + (x * (0.5 + (0.5 * depth)) * (end - place));
					(place + ((t - place) * 0.5 * (1 - cos(2pi * ph)))).round(0.01 * r);
				} };
			};
			wandX = { [(values[\x_wander] ? 0).round(0.05), (values[\x_wander_move] ? 0).round(0.05)] };
			// The wander of a riddim: for each dial of the list that is up,
			// its place for the track (where the hand left it when only the
			// movement is on) and its place in the list, after the lean's.
			wandCompute = { |day, k|
				var xs = wandX.(), x = xs[0], xm = xs[1], out = List.new;
				if((x >= 0.025) or: { xm >= 0.025 }) {
					var hand = (leanHandAt == [day, k]), dr = wandDraws.(day, k);
					wandKeys.do { |w, j|
						var p = params[w[0]], g = w[1];
						if(p.notNil) {
							var c = leanCentre.(w[0]);
							var gate = g.isNil or: { params[g].notNil and: { leanUp.(leanCentre.(g), params[g]) } };
							var taken = hand and: { leanHand.includes(leanKeys.size + j) };
							if(leanUp.(c, p) and: { gate } and: { taken.not }) {
								out.add([w[0], if(wandSome.(day, k, j).not) { p[\lo] } {
									if(x < 0.025) { c } { wandPlace.(c, p[\lo], p[\hi], w[2], x, dr[j][0], w[6] ? 0.08) } }, leanKeys.size + j]);
							};
						};
					};
				};
				out.asArray;
			};
			// The wildcard (`x_wildcard`; MORE_CREATIVE_SOUNDS.md, 6D): the
			// dial is the odds that a riddim has one guest, and which is the
			// riddim's own number. A guest is what "This track:" says and
			// the dials the track is given; it is drawn only where the hand
			// has its first dial at 0 (and the voice as a synth only where
			// there is a recording). The same list as `WILD` in
			// `music/lean.rs`.
			wildKeys = [
				["singing drums", [[\x_resonator, 0.4]]],
				["a ping-pong echo", [['echo.pingpong', 0.65]]],
				["glitch catches", [[\x_glitch_catch, 0.55]]],
				["chopped space", [[\x_space_chop, 0.4]]],
				["a relay", [[\x_relay, 0.75]]],
				["the drums talk", [[\x_vocode_inst, 0.25], [\x_vocode_src, 0.5]]],
				["a spectral pan", [[\x_spectral_pan, 0.5]]],
				["a plot twist", [[\x_plot_twist, 1.0]]],
				["the voice as a synth", [[\x_mic_synth, 0.4]]],
				["effects that listen", [[\x_fx_listen, 0.33]]],
				["an evolving cell", [[\x_mutate, 0.5]]]
			];
			// Pools (Eli, 2026-12-31 evening, q229 to q242: "could wander",
			// "wander between", "can wander between all"): a dial that picks
			// one of several things, and the dials that hold its other
			// choices. A track draws one of them, the dial's own counting
			// twice; a choice at 0 is not in the draw. The same as `POOL`
			// and `pool_word` in `music/lean.rs`.
			poolKeys = [
				[\x_lead_weird, [\x_lead_weird_b, \x_lead_weird_c]],
				[\x_lead_style, [\x_lead_style_b]],
				[\x_world_rhythm, [\x_world_rhythm_b, \x_world_rhythm_c]],
				[\x_exotic_scale, [\x_exotic_scale_b]]
			];
			poolWord = { |j, v|
				switch(j,
					0, { ["the chaos horn leads", "bowed metal leads", "the throat leads", "the subharmonium leads", "the eski zap leads", "the swarm leads"][(v * 6).floor.asInteger.min(5)] },
					1, { if(v < 0.125) { "the lead plays its hook" } { if(v < 0.4) { "the lead on an ostinato" } { if(v < 0.7) { "the lead in fog calls" } { "the lead in sparks" } } } },
					2, { ["the figures as written", "Brazil's figures", "West African bells", "a Gnawa lope", "broken-beat figures", "Euclid's figures"][(v * 5).round.asInteger.min(5)] },
					{ ["the riddim's own scale", "the Hijaz scale", "the double harmonic scale", "whole tones before the drops"][(v * 3).round.asInteger.min(3)] });
			};
			poolCompute = { |day, k|
				var mix = ctx[\seedMix], out = List.new, hand = (leanHandAt == [day, k]);
				poolKeys.do { |pk, j|
					var at = leanKeys.size + wandKeys.size + wildKeys.size + j;
					var alts = pk[1].collect { |a| leanCentre.(a) ? 0 }.select { |v| v > 0 };
					if(params[pk[0]].notNil and: { alts.notEmpty } and: { (hand and: { leanHand.includes(at) }).not }) {
						var u = ctx[\rngMake].(mix.(mix.(mix.(mix.(day, 4242), k + 1), 49979687), j)).value;
						var n = alts.size + 2, i = (u * n).floor.asInteger.min(n - 1);
						if(i >= 2) { out.add([pk[0], alts[i - 2], at]) };
					};
				};
				out.asArray;
			};
			wildCompute = { |day, k|
				var x = leanCentre.(\x_wildcard) ? 0, out = [];
				if(x > 0) {
					var mix = ctx[\seedMix], f = ctx[\rngMake].(mix.(mix.(mix.(day, 4242), k + 1), 5623));
					var u0 = f.value, u1 = f.value;
					if(u0 < x) {
						var ok = (0..(wildKeys.size - 1)).select { |j|
							var key = wildKeys[j][1][0][0], p = params[key];
							// (And where most lines have no drums, `x_beatless`
							// at a half or more, none of the three guests that
							// are made of the drums: the singing drums, the
							// glitch catches, the drums that talk.)
							p.notNil and: { leanUp.(leanCentre.(key), p).not } and: { (j != 8) or: { clips[\mic].size > 0 } }
								and: { ((leanCentre.(\x_beatless) ? 0) < 0.5) or: { [0, 2, 5].includes(j).not } };
						};
						if(ok.notEmpty) {
							var j = ok[(u1 * ok.size).floor.asInteger.min(ok.size - 1)];
							out = wildKeys[j][1].collect { |e| [e[0], e[1], leanKeys.size + wandKeys.size + j] };
						};
					};
				};
				out;
			};
			// The moving dials at this moment of the track.
			wandTick = {
				var xm = wandX.()[1], sq = ctx[\seq];
				if((xm >= 0.025) and: { leanCur.notNil } and: { wandMap.notEmpty } and: { sq.notNil } and: { sq.running }) {
					var bar = sq.barPos;
					leanMoved = List.new;
					wandMap.keysValuesDo { |key, e|
						if(e[2]) {
							var p = params[key];
							var w = wandKeys[e[0]], r = p[\hi] - p[\lo];
							leanPut.(key, wandAt.(e[1], p[\lo], p[\hi], xm, w[3], bar, leanCur[0], leanCur[1], e[0],
								if(w[8] ? false) { [p[\lo] + (w[6] * r), p[\lo] + (w[2] * r)] } { nil }, w[9] ? false));
						};
					};
					if(leanMoved.notEmpty) { sendDesk.(leanMoved.asArray) };
				};
			};
			// A hand moved a dial: it is the hand's until the next riddim
			// starts, and its new place is what the next lean is taken around.
			leanTook = { |key|
				var i = leanKeys.detectIndex { |lk| lk[0] == key };
				var wj = wandKeys.detectIndex { |w| w[0] == key };
				var pj = poolKeys.detectIndex { |pk| pk[0] == key };
				leanMap.removeAt(key);
				wandMap.removeAt(key);
				[i, wj !? { |j| leanKeys.size + j }, pj !? { |j| leanKeys.size + wandKeys.size + wildKeys.size + j }, if(bassKeys.includes(key)) { bassAt.() } { nil }].do { |ix|
					if(ix.notNil and: { leanCur.notNil }) {
						if(leanHandAt != leanCur) { leanHandAt = leanCur; leanHand = IdentitySet.new };
						leanHand.add(ix);
					};
				};
				if((key == \x_between) or: { key == \x_wildcard } or: { key == \x_wander } or: { key == \x_wander_move }
					or: { poolKeys.any { |pk| pk[1].includes(key) } }
					or: { wandKeys.any { |w| w[1] == key } } or: { leanKeys.any { |lk| lk[2] == key } }) { leanDirty = true };
			};
			// The lean of a riddim: for each dial, where it goes and its
			// place in the list. Worked out from where the hand left every
			// dial. (`dk`: the riddim's day and its place in it.)
			leanCompute = { |dk, start|
				var x = leanX.(), out = List.new, wander = if(dk.notNil) { wandCompute.(dk[0], dk[1]) } { [] };
				if(dk.notNil and: { x >= 0.025 }) {
					var day = dk[0], k = dk[1], flip = ctx[\feelFlip];
					var feel = (ctx[\stationFeel].(start)) ? ctx[\feelNow].value;
					var fd = [feel[\sparse], feel[\restless], flip.(feel[\static]), feel[\subject], feel[\offbeat], feel[\phrase4], feel[\poly]];
					var n = leanKeys.size, up = Array.fill(n, false), val = Array.fill(n, 0);
					var skip = if(leanHandAt == [day, k]) { leanHand } { [] }, dr = leanDraws.(day, k);
					n.do { |i|
						var lk = leanKeys[i], p = params[lk[0]], g = lk[2];
						if(p.notNil) {
							val[i] = if(i < 7) { fd[i] } { leanCentre.(lk[0]) };
							up[i] = leanUp.(val[i], p) and: { g.isNil or: { params[g].notNil and: { leanUp.(leanCentre.(g), params[g]) } } };
						};
					};
					[true, false].do { |fc|
						leanChoose.(day, k, x, fc, up).do { |i|
							if(skip.includes(i).not) {
								var p = params[leanKeys[i][0]];
								var v = leanValue.(val[i], p[\lo], p[\hi], x, leanKeys[i][1], dr[i][1], if(fc) { 0.05 } { 0.001 * (p[\hi] - p[\lo]) });
								// (A dial that wanders on this track is the wander's.)
								if(((v - val[i]).abs > 1e-9) and: { wander.any { |w| w[0] == leanKeys[i][0] }.not }) { out.add([leanKeys[i][0], v, i]) };
							};
						};
					};
				};
				out.asArray ++ wander ++ if(dk.notNil) { wildCompute.(dk[0], dk[1]) ++ poolCompute.(dk[0], dk[1]) } { [] };
			};
			// (What the conductor has borrowed is told where it now rests.)
			leanPut = { |key, v|
				if(((ctx[\condHeld] !? { |fn| fn.value }) ? []).includes(key)) {
					(ctx[\condRebase] !? { |fn| fn.(key, v) });
				} {
					ctx[\condForget] !? { |fn| fn.(key) };
					if((values[key] - v).abs > 0.000001) { set.(key, v); leanMoved.add(key) };
				};
			};
			// The dials of the riddim that is starting: the station's mix
			// (`station`: it is a riddim starting, and not the lean worked
			// out again in the middle of one), and over it this riddim's
			// lean (`lean`: the band is playing).
			riddimDials = { |pick, lean = true, station = true|
				var new, words, wdr;
				if(station and: { stOn }) {
					// (The station sets every dial: nothing leans from before.)
					leanMap = IdentityDictionary.new;
					wandMap = IdentityDictionary.new;
					stApply.(pick[\start]);
				};
				leanCur = if(lean) { pick[\dk] } { nil };
				new = if(lean) { leanCompute.(pick[\dk], pick[\start]) } { [] };
				leanMoved = List.new;
				leanMap.keys.asArray.do { |key|
					if(new.any { |e| e[0] == key }.not) {
						var c = leanMap[key];
						leanMap.removeAt(key);
						leanPut.(key, c);
					};
				};
				wandMap = IdentityDictionary.new;
				wdr = pick[\dk] !? { |dk| wandDraws.(dk[0], dk[1]) };
				words = new.collect { |e|
					var key = e[0], v = e[1], wj = e[2] - leanKeys.size;
					var held = ((ctx[\condHeld] !? { |fn| fn.value }) ? []).includes(key);
					var c = leanMap[key] ? (if(held) { (ctx[\condBase] !? { |fn| fn.(key) }) ? values[key] } { (ctx[\condResting] !? { |fn| fn.(key) }) ? values[key] });
					leanMap[key] = c;
					leanPut.(key, v);
					if(wj >= (wandKeys.size + wildKeys.size)) {
						// (A pool's draw.)
						poolWord.(wj - wandKeys.size - wildKeys.size, v);
					} { if(wj >= wandKeys.size) {
						// (The wildcard's guest: said once, below.)
						wildKeys[wj - wandKeys.size][0];
					} { if(wj >= 0) {
						// (The dial, its place for the track, whether it moves.)
						wandMap[key] = [wj, v, wdr.notNil and: { wdr[wj][1] < 0.6 } and: { wandSome.(pick[\dk][0], pick[\dk][1], wj) }];
						if((v - c).abs > 1e-9) { if(v > c) { wandKeys[wj][4] } { wandKeys[wj][5] } } { nil };
					} {
						var lk = leanKeys[e[2]];
						if(v > c) { lk[3] } { lk[4] };
					} } };
				}.reject(_.isNil);
				// (The bass's own wander, from the riddim as it was written.)
				if(lean and: { pick[\dk].notNil } and: { pick[\riddim].notNil } and: { pick[\riddim][\feel].notNil }) {
					var f = pick[\riddim][\feel], base = (ctx[\stationFeel] !? { |fn| fn.(pick[\start]) }) ? ctx[\feelNow].value;
					if(((base[\free] ? 0) > 0) and: { f[4] >= (base[\restless] + 0.25) }) { words = words.add("a freer bass") };
					if(((base[\wander] ? 0) >= 0.025) and: { (base[\unlock] ? 0) > 0 }) {
						words = words.add(if(f[19] > 0) { "the bass unlocks" } { "the bass stays locked" }) };
					if(((base[\wander] ? 0) >= 0.025) and: { (base[\notes] ? 0) > 0 }) {
						words = words.add(if(f[20] > 0) { "extra bass notes" } { "no extra bass notes" }) };
				};
				words = words.inject([], { |acc, w| if(acc.includes(w)) { acc } { acc ++ [w] } });
				if(lean and: { words.notEmpty } and: { words.join(", ") != leanText }) {
					"DESK this track: % dials lean".format(words.size).postln;
				};
				leanText = words.join(", ");
				if(leanMoved.notEmpty) { sendDesk.(leanMoved.asArray) };
			};
			// Work the lean out again for the riddim in play: a preset was
			// loaded, or the dial itself moved.
			leanNow = {
				ctx[\seq] !? { |sq|
					if(sq.running) { riddimDials.(ctx[\schedule].(sq.now), true, false) } {
						if(leanMap.notEmpty or: { leanText.notEmpty }) { leanClear.() };
					};
				};
			};
			// Every dial back where the hand left it.
			leanClear = {
				var old = leanMap;
				leanMap = IdentityDictionary.new;
				wandMap = IdentityDictionary.new;
				leanMoved = List.new;
				old.keysValuesDo { |key, c| leanPut.(key, c) };
				leanCur = nil;
				leanText = "";
				if(leanMoved.notEmpty) { sendDesk.(leanMoved.asArray) };
			};
			// The dials were all set from a preset or the saved tuning:
			// nothing leans, nothing is a hand's, and the lean is worked
			// out afresh.
			leanForget = { leanMap = IdentityDictionary.new; wandMap = IdentityDictionary.new; leanHand = IdentitySet.new; leanHandAt = nil; leanDirty = true };
			ctx[\riddimDials] = riddimDials;
			ctx[\leanClear] = { leanClear.() };
			// For a dump: the dials that lean now, in the list's order, and where.
			// (And after them the dials that wander and are not on that list.)
			ctx[\leanList] = {
				(leanKeys.collect(_[0]) ++ wandKeys.collect(_[0]).reject { |key| leanKeys.any { |lk| lk[0] == key } })
					.select { |key| leanMap[key].notNil }.collect { |key| [key, values[key]] };
			};
			// For the conductor's report: which dials lean, and how, in words.
			ctx[\leanInfo] = { [leanMap.keys.asArray.collect(_.asString).sort.join(","), leanText] };
			SystemClock.sched(1, { if(leanDirty) { leanDirty = false; leanNow.() }; 0.05 });
			SystemClock.sched(1, { wandTick.(); 0.25 });

			if(File.exists(stationPath)) {
				var lines = File.readAllString(stationPath).split($\n);
				stDay = cleanName.(lines[1] ? ""); stNight = cleanName.(lines[2] ? "");
				stPeriod = stPeriodOf.(if((lines[3] ? "").isEmpty) { nil } { lines[3].asFloat });
				stA = stRead.(stDay); stB = stRead.(stNight);
				stOn = ((lines[0] ? "0").asInteger == 1) and: { stA.notNil } and: { stB.notNil };
			};
			// Once the sequencer and the conductor have added their dials.
			SystemClock.sched(2.5, { if(stOn) { stNow.() }; nil });
			SystemClock.sched(1, { sendStation.(); 2 });

			// Has anything moved since it was loaded? Compare every dial
			// with its file, once the sequencer and the conductor have added
			// theirs. A dial the file does not name should be at its
			// built-in value, as it is after loading.
			SystemClock.sched(3, {
				var path = presetDir +/+ presetName ++ ".yaml", y;
				var held = (ctx[\condHeld] !? { |fn| fn.value }) ? [];
				if(File.exists(path)) { y = path.parseYAMLFile };
				if(y.isKindOf(Dictionary)) { y = turned.(y) };
				presetDirty = y.isKindOf(Dictionary).not or: {
					order.any { |key|
						var want = y[key.asString];
						want = if(want.notNil) { want.asFloat.clip(params[key][\lo], params[key][\hi]) } { params[key][\def] };
						noSave.includes(key).not and: { held.includes(key).not } and: { (values[key] - want).abs > 0.002 } } };
				// (With the station on the dials are meant to be elsewhere.)
				if(stOn) { presetDirty = false };
				sendPreset.();
				nil;
			});

			// ---- OSC in ----------------------------------------------------
			onDesk = { |path, func|
				OSCFunc({ |msg, time, addr|
					if(local.(addr)) {
						try { func.(msg) } { |err|
							("OSC handler error on " ++ path ++ ": " ++ err.errorString).postln;
						};
					};
				}, path, recvPort: enginePort);
			};

			// For the sequencer and the conductor.
			ctx[\onDesk] = onDesk;
			ctx[\deskSet] = { |key, v| if(params[key].notNil) { set.(key, v); sendDesk.([key]) } };
			ctx[\deskGet] = { |key| values[key] };
			// Add a parameter after the desk has started (the conductor's).
			ctx[\deskAdd] = { |key, lo, hi, def, func, keep = true|
				add.(key, lo, hi, def, func, keep);
				func.(values[key]);
			};
			ctx[\deskHello] = { sendSpec.(); sendDesk.() };
			ctx[\strike] = { fx[\spring].set(\t_strike, 1) };
			ctx[\tapeStop] = {
				if(tapeSynth.notNil) { tapeRun = 0; tapeSynth.set(\run, 0); sendTape.() };
			};

			// ---- outside sound: recordings and spoken lines -----------------
			// /sd/mic/set and /sd/news/set give the whole list of files. The
			// panel owns the files; the engine only holds them in memory.
			clipDur = { |b| b.numFrames / b.sampleRate.max(1) };
			// Where a recording is loudest: up to six places, the loudest
			// first, 0.3 s apart or more and half a second or more before
			// the end (the level of each 50 ms). The voice as an instrument
			// (`x_mic_inst`) starts its slice at one of them, and not in a
			// breath between words. Read in the language, a little at a
			// time, so that the clock is not held up. (`mic_spots` in the
			// browser engine's `dsp/engine.rs` is the same sum.)
			spotsOf = { |buf|
				{
					var f = SoundFile.openRead(buf.path);
					if(f.notNil) {
						var sr = f.sampleRate, win = (0.05 * sr).asInteger, n = f.numFrames div: win, rms = Array.newClear(n);
						var d = FloatArray.newClear(win * f.numChannels), out = [], lim = (f.numFrames / sr) - 0.5;
						n.do { |i|
							var a = 0;
							f.readData(d);
							win.do { |j| var x = d[j * f.numChannels]; a = a + (x * x) };
							rms[i] = a;
							if((i % 20) == 19) { 0.005.wait };
						};
						f.close;
						(0..n - 1).sort { |a, b| (rms[a] > rms[b]) or: { (rms[a] == rms[b]) and: { a < b } } }.do { |i|
							var tm = i * win / sr;
							if((out.size < 6) and: { tm <= lim } and: { out.every { |o| (o - tm).abs >= 0.3 } }) { out = out.add(tm) };
						};
						out = out.collect { |tm| (tm - 0.01).max(0) };
						// And the pitch of the recording at each of them, in Hz
						// (0 where it has none), which the voice is tuned by:
						// every fourth sample of 80 ms (the mean of four), the
						// lag from 1/500 s to 1/90 s at which it is most like
						// itself, taken only where that is half or more of its
						// level. (`mic_f0` in the browser engine.)
						f = SoundFile.openRead(buf.path);
						clipF0[buf.bufnum] = out.collect { |tm|
							var i0 = (tm * sr).asInteger, nn = ((0.08 * sr).asInteger.min(f.numFrames - i0)) div: 4;
							var srd = sr / 4, lmin = (srd / 500).asInteger, lmax = (srd / 90).asInteger, hz = 0;
							if((nn >= (lmax + 100)) and: { lmin >= 2 }) {
								var raw = FloatArray.newClear(nn * 4 * f.numChannels), y, mean, m = nn - lmax - 1, r, r0, best = -inf, at = 0;
								f.seek(i0); f.readData(raw);
								y = nn.collect { |k| var a = 0; 4.do { |j| a = a + raw[((k * 4) + j) * f.numChannels] }; a * 0.25 };
								mean = y.sum / nn; y = y - mean;
								r = { |l| var a = 0; m.do { |i| a = a + (y[i] * y[i + l]) }; a };
								r0 = r.(0);
								if(r0 > 1e-9) {
									(lmin..lmax).do { |l| var v = r.(l); if(v > best) { best = v; at = l }; if((l % 8) == 0) { 0.002.wait } };
									if((best / r0) >= 0.5) {
										var a = r.(at - 1), d = r.(at + 1), den = a - (2 * best) + d;
										hz = srd / (at + if(den.abs > 1e-12) { 0.5 * (a - d) / den } { 0 });
									};
								};
							};
							hz;
						};
						f.close;
						clipSpots[buf.bufnum] = out;
						("mic recording: " ++ out.size ++ " loud places, their pitches (Hz) " ++ clipF0[buf.bufnum].round(1)).postln;
					};
				}.fork(AppClock);
			};
			setClips = { |which, paths|
				paths = paths.collect(_.asString).select { |p| p.endsWith(".wav") }.keep(16);
				if(paths != clipPaths[which]) {
					var new = paths.collect { |p| Buffer.read(s, p) };
					clipPaths[which] = paths;
					// The old ones stay in play until the new have loaded.
					SystemClock.sched(1.5, {
						if(clipPaths[which] == paths) {
							var old = clips[which], good = new.select { |b|
								b.numFrames.notNil and: { b.numFrames > 9600 } and: { b.numChannels == 1 } };
							clips[which] = good;
							if(which == \mic) { good.do { |b| if(clipSpots[b.bufnum].isNil) { spotsOf.(b) } } };
							new.reject { |b| good.includes(b) }.do(_.free);
							// Anything still playing from the old ones has
							// finished by then.
							SystemClock.sched(20, { old.do(_.free); nil });
						} {
							// Another list came in meanwhile: these were never used.
							new.do(_.free);
						};
						nil;
					});
				};
			};
			ctx[\clipCount] = { |which| clips[which].size };
			// A slice of one recording: `a` picks which, `b` where and how long.
			// (`maxDur`: no longer than this, and once only. For the voice in
			// the breath before a drop, which stops at the drop.)
			ctx[\micPlay] = { |a, b, when = 0.05, maxDur = nil|
				var list = clips[\mic];
				if((list.size > 0) and: { values[\mic_on] > 0.5 }) {
					var buf = list[(a * list.size).floor.asInteger.clip(0, list.size - 1)];
					var h = (b * 13.37) % 1, vs = values[\x_varispeed] ? 0.45;
					var rate = if(h < (vs * 5 / 9)) { 0.5 } { if(h < vs) { 2 / 3 } { 1 } };
					var len = clipDur.(buf), dur, start, tone = 0, pan = 0, reps = 1, gap = 0.25;
					var mv = values[\x_mic_vary] ? 0;
					var h1 = ((b * 17.31) + (a * 3.17)) % 1;
					var h2 = ((b * 23.71) + (a * 5.29)) % 1;
					var h3 = ((b * 31.19) + (a * 7.43)) % 1;
					var h4 = ((b * 41.03) + (a * 11.13)) % 1;
					var stepDur = 60 / (values[\tape_bpm] ? 120).max(40) / 4;
					var h5 = 0, stretch = 0, grain = 0.06;
					if(mv > 0.001) {
						if(h1 < (mv * 0.65)) {
							rate = [0.5, 2 / 3, 0.75, 1.0, 4 / 3, 1.5, 2.0][(h1 * 10.76).floor.asInteger.clip(0, 6)];
						};
						if(h3 < (mv * 0.75)) {
							tone = if(((h3 * 13.7) % 1) < 0.6) { 0.55 + (((h3 * 29.1) % 1) * 0.4) } { -0.45 - (((h3 * 29.1) % 1) * 0.4) };
						};
						pan = ((h4 * 2) - 1) * 0.72 * mv;
					};
					dur = if((mv > 0.001) and: { h2 < (mv * 0.55) }) {
						(0.35 + (((h2 * 19.3) % 1) * 0.85)).min(len / rate);
					} {
						(1.5 + (b * 2.5)).min(len / rate);
					};
					// Rhythmic stutter repeats on short chops when variety is up.
					if((mv > 0.001) and: { h2 < (mv * 0.35) }) {
						reps = 2 + ((h2 * 27.3).floor.asInteger % 3);
						gap = stepDur * if(((h2 * 43.1) % 1) < 0.5) { 2 } { 3 };
						// (Never longer than the recording: the place and the
						// backwards slice below are worked out from the length
						// that is played.)
						dur = dur.min(gap * 0.95).max(0.18).min(len / rate);
					};
					if(maxDur.notNil) { reps = 1; dur = dur.min(maxDur) };
					start = ((b * 7.13) % 1) * (len - (dur * rate)).max(0);
					// Backwards (`x_reverse`): the same slice from its end.
					if(((b * 29.77) % 1) < (values[\x_reverse] ? 0)) { start = start + (dur * rate); rate = rate.neg };
					// The stretch (`x_mic_stretch`): a share of the recordings go
					// by at half to seven tenths of their speed, at their own
					// pitch, in grains of 40 to 90 ms that repeat.
					h5 = ((b * 47.57) + (a * 13.19)) % 1;
					if(h5 < (values[\x_mic_stretch] ? 0)) { stretch = 0.5 + (0.2 * ((h5 * 17.9) % 1)); grain = 0.04 + (0.05 * ((h5 * 29.3) % 1)) };
					reps.do { |k|
						var p = if(reps > 1) { (pan + ((k - ((reps - 1) * 0.5)) * 0.25)).clip(-0.8, 0.8) } { pan };
						var amp = 0.82 ** k;
						s.sendBundle((when + (k * gap)).max(0.01), Synth.basicNew(\sdMicPlay, s).newMsg(srcGroup,
							[\out, inBus[\mic].index, \buf, buf.bufnum, \start, start, \dur, dur, \amp, amp,
								\rate, rate, \tone, tone, \pan, p, \stretch, stretch, \grain, grain],
							\addToHead));
					};
				};
			};
			// One note of the voice as an instrument (`x_mic_inst`; the
			// sequencer writes the figure): the recording `a` picks, from
			// `pos` of the way through it, at `rate`, for `dur`.
			ctx[\micNote] = { |a, pos, rate, dur, amp, tone, pan, drive, sweep, rootHz = 0, when = 0.05, rev = 0, droop = 0, soft = 0|
				var list = clips[\mic];
				if((list.size > 0) and: { values[\mic_on] > 0.5 }) {
					var buf = list[(a * list.size).floor.asInteger.clip(0, list.size - 1)];
					var spots = clipSpots[buf.bufnum] ? [];
					var which = if(spots.size > 0) { (pos * spots.size).floor.asInteger.clip(0, spots.size - 1) };
					var start = if(which.notNil) { spots[which] } { pos * (clipDur.(buf) - (dur * rate)).max(0) };
					// (In tune: faster or slower, by half an octave at the
					// most, so that the slice's own pitch is a root.)
					var f0 = if(which.notNil) { (clipF0[buf.bufnum] ? [])[which] ? 0 } { 0 };
					// (Where the voice plays the vocoder, `x_vocode_src` to a
					// third, and `x_vocode_mute` is up, its own sound goes to
					// the vocoder only and not to its strip.)
					var toVoc = ((values[\x_vocode_inst] ? 0) > 0.0001) and: { (values[\x_vocode_src] ? 0) <= 0.33 } and: { (values[\x_vocode_mute] ? 1) > 0.5 };
					if((rootHz > 0) and: { f0 > 0 }) {
						var q = rootHz / f0;
						while { q > 2.sqrt } { q = q * 0.5 };
						while { q < 0.5.sqrt } { q = q * 2 };
						rate = rate * q;
					};
					// (Backwards: from the slice's end.)
					if(rev > 0.5) { start = start + (dur * rate) };
					s.sendBundle(when.max(0.01), Synth.basicNew(\sdMicPlay, s).newMsg(srcGroup,
						[\out, if(toVoc) { ctx[\vocBus].index } { inBus[\mic].index }, \buf, buf.bufnum, \start, start, \dur, dur, \amp, amp, \rev, rev, \droop, droop, \soft, soft,
							\rate, rate, \tone, tone, \pan, pan, \stretch, 0, \grain, 0.06, \drive, drive, \snap, 1, \sweep, sweep,
							// (As loud on every preset: the strip's fader is set for the
							// voice in the echo, from -32 dB to -10, and is taken back out.)
							\gain, 5 * (-22 - (values['mic.fader'.asSymbol] ? -22)).clip(-14, 14).dbamp],
						\addToHead));
				};
			};
			// One note of the voice as a synth (`x_mic_synth`): `a` picks the
			// recording and `pos` one of its loud places; the first place
			// from there on that has a pitch is the one played (and with
			// none, the place itself, taken for 220 Hz). False where there
			// is no recording to play.
			ctx[\micSynth] = { |a, pos, freq, dur, amp, pan, when = 0.05|
				var list = clips[\mic];
				if((list.size > 0) and: { values[\mic_on] > 0.5 }) {
					var buf = list[(a * list.size).floor.asInteger.clip(0, list.size - 1)];
					var spots = clipSpots[buf.bufnum] ? [], f0s = clipF0[buf.bufnum] ? [];
					var k0 = if(spots.size > 0) { (pos * spots.size).floor.asInteger.clip(0, spots.size - 1) } { 0 };
					var k = (0..(spots.size - 1).max(0)).collect { |j| (k0 + j) % spots.size.max(1) }.detect { |j| (f0s[j] ? 0) > 0 } ? k0;
					var start = if(spots.size > 0) { spots[k] } { pos * (clipDur.(buf) - 0.3).max(0) };
					var f0 = if((f0s[k] ? 0) > 0) { f0s[k] } { 220 };
					s.sendBundle(when.max(0.01), Synth.basicNew(\sdMicSynth, s).newMsg(srcGroup,
						// (On the lead's strip: it is the lead, and has its fader
						// and its sends.)
						[\out, inBus[\melodica].index, \buf, buf.bufnum, \start, start, \f0, f0, \freq, freq, \dur, dur, \amp, amp, \pan, pan],
						\addToHead));
					true;
				} { false };
			};
			// One spoken line (or chopped/varied MC phrase), on the chord given.
			// (`maxDur`: no longer than this, and no held last vowel.)
			ctx[\newsPlay] = { |a, freqs, when = 0.05, b = -1, maxDur = nil|
				var list = clips[\news];
				if((list.size > 0) and: { values[\news_on] > 0.5 }) {
					var at = (a * list.size).floor.asInteger.clip(0, list.size - 1);
					var sv = if(b >= 0) { b } { (a * 19.73) % 1 };
					// Another speaker (`x_news_voices`): the same line as the
					// panel had a second voice say it.
					var alt = clips[\newsAlt];
					var h9 = ((sv * 97.43) + (a * 37.19)) % 1;
					var buf = if((h9 < (values[\x_news_voices] ? 0)) and: { alt.size == list.size }) { alt[at] } { list[at] };
					var len = clipDur.(buf), start = 0, dur = len, rate = 1, breath = 0.3, pan = 0;
					var fs = freqs.keep(4), bpm = values[\tape_bpm] ? 120, pHz = bpm / 30;
					var nv = values[\x_news_vary] ? 0;
					// (The MC's fast cadence by itself, `x_mc_fast`: a share of
					// the lines are toasted as the dembow has every one.)
					var dh = ((values[\x_dancehall] ? 0) > 0.5) or: { (((sv * 91.73) + (a * 37.31)) % 1) < (values[\x_mc_fast] ? 0) };
					var xf = values[\x_news_formant] ? 0, xe = values[\x_news_smear] ? 0;
					var xc = values[\x_news_carrier] ? 0, xz = values[\x_news_freeze] ? 0;
					var h5 = ((sv * 53.11) + (a * 19.37)) % 1;
					var h6 = ((sv * 61.73) + (a * 23.71)) % 1;
					var h7 = ((sv * 71.39) + (a * 29.53)) % 1;
					var h8 = ((sv * 83.17) + (a * 31.91)) % 1;
					var formant = 1, att = 0.004, rel = 0.03, voiced = 1, hold = 0, holdHz = bpm / 30, tail = 0;
					var h1 = ((sv * 13.37) + (a * 5.11)) % 1;
					var h2 = ((sv * 23.19) + (a * 7.73)) % 1;
					var h3 = ((sv * 31.41) + (a * 11.17)) % 1;
					var h4 = ((sv * 43.27) + (a * 17.31)) % 1;
					if((nv > 0.001) or: { dh }) {
						if(dh) {
							// Dancehall toasting: rapid-fire Jamaican DJ cadence.
							rate = [1.32, 1.44, 1.55, 1.64, 1.72][(h1 * 5).floor.asInteger.clip(0, 4)];
							if(len > 1.0) {
								dur = (0.55 + (((h2 * 13.7) % 1) * 0.95)).min(len / rate);
								start = ((h2 * 7.13) % 1) * (len - (dur * rate)).max(0);
							} {
								dur = (len / rate).max(0.18);
							};
						} {
							if(h1 < (nv * 0.75)) {
								rate = [0.75, 0.88, 1.0, 1.15, 1.32][(h1 * 6.67).floor.asInteger.clip(0, 4)];
							};
							if((h2 < (nv * 0.65)) and: { len > 1.4 }) {
								dur = (0.85 + (((h2 * 13.7) % 1) * 1.45)).min(len / rate);
								start = ((h2 * 7.13) % 1) * (len - (dur * rate)).max(0);
							} {
								dur = (len / rate).max(0.2);
							};
							if(h1 < (nv * 0.18)) {
								start = (start + (dur * rate)).min(len);
								rate = rate.neg;
							};
						};
						if(nv > 0.001) {
							if(h3 < (nv * 0.32)) {
								fs = fs.collect { |f| (f * 0.5).max(65) };
							} {
								if(h3 < (nv * 0.64)) { fs = fs.collect { |f| f * 2 } };
							};
							breath = (0.18 + (((h3 * 17.3) % 1) * 0.62 * nv) + (0.12 * (1 - nv))).clip(0.15, 0.85);
							if(h4 < (nv * 0.65)) {
								pHz = pHz * if(dh) { [1.0, 1.5, 2.0, 2.0][(h4 * 6.15).floor.asInteger.clip(0, 3)] }
									{ [0.5, 1.0, 1.3333, 2.0][(h4 * 6.15).floor.asInteger.clip(0, 3)] };
							};
							pan = ((((h4 * 29.3) % 1) * 2) - 1) * 0.62 * nv;
						};
					};
					// A bigger or a smaller mouth.
					if(h5 < xf) {
						formant = [0.72, 0.82, 1.2, 1.38][((h5 / xf) * 4).floor.asInteger.clip(0, 3)] ** (0.5 + (0.5 * xf));
					};
					// Slow bands (seven in ten) or fast ones.
					if(h6 < (xe * 0.85)) {
						var u = h6 / (xe * 0.85);
						if(u < 0.7) {
							att = 0.012; rel = 0.09 + ((u / 0.7) * 0.26 * (0.4 + (0.6 * xe)));
						} {
							att = 0.001; rel = 0.008;
						};
					};
					// One note in octaves (six in ten) or no note at all.
					if(h7 < xc) {
						if((h7 / xc) < 0.6) {
							var f0 = fs.minItem ? 110;
							fs = [f0, f0 * 1.006, f0 * 2, f0 * 0.994];
						} {
							voiced = 0;
						};
					};
					// Held vowels, on the eighths or the sixteenths, and a
					// held last one, a beat or two long.
					if(h8 < (xz * 0.7)) {
						hold = 1;
						if((h8 / (xz * 0.7)) >= 0.6) { holdHz = holdHz * 2 };
					};
					if(((h8 * 7.31) % 1) < (xz * 0.6)) {
						tail = (60 / bpm.max(30)) * if(((h8 * 13.9) % 1) < 0.5) { 1 } { 2 };
					};
					if(maxDur.notNil) { dur = dur.min(maxDur); tail = 0 };
					s.sendBundle(when.max(0.01), Synth.basicNew(\sdNews, s).newMsg(srcGroup,
						[\out, inBus[\news].index, \buf, buf.bufnum, \start, start, \dur, dur, \rate, rate,
							\freqs, fs, \breath, breath, \pulse, values[\x_news_pulse] ? 0, \pulseHz, pHz, \pan, pan,
							\formant, formant, \att, att, \rel, rel, \voiced, voiced, \hold, hold, \holdHz, holdHz,
							\tail, tail, \ens, values[\x_news_ensemble] ? 0],
						\addToHead));
				};
			};
			onDesk.('/sd/mic/set', { |msg| setClips.(\mic, msg.drop(1)) });
			onDesk.('/sd/news/set', { |msg| setClips.(\news, msg.drop(1)) });
			// The same lines in the same order, each by another speaker.
			onDesk.('/sd/news/alt', { |msg| setClips.(\newsAlt, msg.drop(1)) });
			// Play one now, for trying them from the panel.
			// With an argument of 1 it is the newest recording (the first in the list).
			// A second argument picks one: its place in the list, from 0 to 1.
			onDesk.('/sd/mic/play', { |msg|
				ctx[\micPlay].(if(msg[2].notNil) { msg[2].asFloat.clip(0, 0.9999) } { if((msg[1] ? 0).asFloat > 0.5) { 0 } { 1.0.rand } }, 1.0.rand);
			});
			onDesk.('/sd/news/play', { ctx[\newsPlay].(1.0.rand, ctx[\chordNow].(55, 4), 0.05, 1.0.rand) });

			// /sd/p key value
			onDesk.('/sd/p', { |msg|
				var key = msg[1].asSymbol;
				// With the station on, the dials that write the notes are
				// its own: the clock has already laid the day out by them.
				if(stOn and: { stFeel.includes(key) or: { key == \x_tempo_pin } }) { sendDesk.([key]); key = nil };
				if(params[key].notNil) {
					set.(key, msg[2].asFloat);
					// (Between tracks: it is the hand's until the next riddim.)
					leanTook.(key);
					sendDesk.([key]);
					ctx[\onManual] !? { |f| f.(key, values[key]) };
					// Remember it for the next start. Only what the panel
					// set: the conductor's own moves are not settings.
					if(noSave.includes(key).not) {
						last[key.asString] = values[key]; lastDirty = true;
						if(presetDirty.not) { presetDirty = true; sendPreset.() };
					};
				};
			});
			SystemClock.sched(3, { if(lastDirty) { lastDirty = false; writeLast.() }; 3 });

			// /sd/desk/reset: every dial back to the saved tuning, or to
			// the built-in value where nothing is saved, and forget what
			// was remembered.
			onDesk.('/sd/desk/reset', {
				leanForget.();
				order.do { |key|
					if(noSave.includes(key).not) {
						var v = preset[key.asString];
						set.(key, if(v.notNil) { v.asFloat } { params[key][\def] });
					};
				};
				last = Dictionary.new;
				lastDirty = false;
				writeLast.();
				// The conductor starts again from the reset desk.
				ctx[\onReset] !? { |f| f.value };
				ctx[\bandTempo] !? { |f| f.value };
				sendDesk.();
				presetDirty = false;
				sendPreset.();
				stOff.();
				"DESK reset".postln;
			});

			// /sd/tape op [seconds]
			onDesk.('/sd/tape', { |msg|
				if(tapeSynth.notNil) {
					switch(msg[1].asSymbol,
						\play, { tapeRun = 1; tapeSynth.set(\run, 1) },
						\stop, { tapeRun = 0; tapeSynth.set(\run, 0) },
						\seek, {
							tapeSeek = (msg[2] ? 0).asFloat.clip(0, (tapeDur - 0.5).max(0));
							tapePos = tapeSeek;
							tapeSeekAt = Main.elapsedTime;
							tapeSynth.set(\seekPos, tapeSeek, \t_seek, 1);
						}
					);
					sendTape.();
				};
			});

			onDesk.('/sd/strike', { fx[\spring].set(\t_strike, 1) });
			onDesk.('/sd/release', { release.() });
			onDesk.('/sd/desk/save', { save.() });
			onDesk.('/sd/desk/hello', { sendSpec.(); sendDesk.(); sendTape.(); sendPreset.(); sendStation.() });
			// One dial of "Totally random" (`r` and `r2` are 0 to 1; `base` is
			// where config/desk.yaml has it). What makes a mix a mix stays
			// near `base`; what gives the music its character is thrown
			// across its whole range. The rules, one by one, are written out
			// over `deal_dial` in the browser engine's controller.rs: this
			// is the same.
			dealDial = { |key, lo, hi, base, r, r2|
				var k = key.asString, dot = k.indexOf($.), v;
				var strip = if(dot.notNil) { k.copyRange(0, dot - 1) } { "" };
				var what = if(dot.notNil) { k.copyToEnd(dot + 1) } { k };
				var low = ["bass", "growl", "mid", "kick"].includesEqual(strip);
				var isFx = ["echo", "spring", "chamber"].includesEqual(strip);
				v = case
				{ ["band_hand", "cond_auto", "mic_on", "news_on", "lean_on", "feel_short", "feel_gap", "band_trim", "tape_trim", "tape_bpm",
						"bus_makeup", "dub_throw_db", "echo.run_fb", "x_tempo_pin"].includesEqual(k)
					or: { k.beginsWith("glue_") } or: { k.beginsWith("room") }
					or: { ["tape", "tdrums", "tbass", "tvocals", "tother"].includesEqual(strip) }
					or: { what == "pre" }
					or: { ["mic", "news"].includesEqual(strip) and: { (what == "fader") or: { what == "hpf" } } }
					or: { low and: { what == "hpf" } } } { base }
				{ what == "fader" } { if(isFx) { base + (r * 10) - 6 } { base + (r * 8) - 5 } }
				{ what == "hpf" } { base * (2 ** ((r * 2) - 0.5)) }
				{ what.beginsWith("send_") } {
					if(isFx) {
						if(what.copyToEnd(5) == strip) { base } { if(r < 0.7) { -60 } { -40 + (r2 * 16) } }
					} {
						if(low) { if(r < 0.8) { -60 } { -36 + (r2 * 18) } } { if(r < 0.5) { -60 } { -30 + (r2 * 24) } }
					}
				}
				{ k == "echo.fb" } { 0.25 + (r * 0.6) }
				{ k == "echo.time" } { 0.08 * ((0.7 / 0.08) ** r) }
				{ k == "echo.shift_hz" } { if(r < 0.7) { 0 } { ((r2 * 2) - 1) * 25 } }
				{ k == "bus_drive" } { 2 + (r * 10) }
				{ k == "feel_bass" } { (r * 21).floor }
				{ k.beginsWith("feel_bass_") } { 0 }
				{ k.beginsWith("cond_") } { (r - 0.5) * 0.7 }
				{ ["x_bass_kind", "x_chorus_kind", "x_arp_rate", "x_arp_span"].includesEqual(k) } { (r * 3).floor * 0.5 }
				{ k == "x_ring_tune" } { if(r < 0.5) { 0.25 } { 0.75 } }
				{ k == "x_arp_shape" } { (r * 4).floor * 0.3 }
				{ ["x_four_floor", "x_house_bpm", "x_dancehall", "x_mono_bass", "x_tight_drops", "x_causal", "x_news_drops", "x_break_double", "x_rave", "x_break_set", "x_grime_ab"].includesEqual(k) } {
					if(r < 0.3) { 1 } { 0 } }
				{ (k.beginsWith("x_") or: { k == "echo.head2" } or: { k == "duck_db" }) and: { base <= lo } } {
					if(r < 0.45) { lo } { lo + ((0.15 + (0.85 * r2)) * (hi - lo)) } }
				{ (lo > 0) and: { (hi / lo) >= 8 } } { lo * ((hi / lo) ** r) }
				{ lo + (r * (hi - lo)) };
				v.clip(lo, hi);
			};
			// /sd/preset/random: every dial dealt afresh into the preset
			// "random", which is then loaded. Sent again, it is dealt again.
			// It is a preset like any other from then on (its file is not in
			// the repo: .gitignore), so A/B flips to and from it and saving
			// under a name keeps it.
			onDesk.('/sd/preset/random', {
				var out = Dictionary.new, home = Dictionary.new;
				if(File.exists(presetPath)) {
					var y = presetPath.parseYAMLFile;
					if(y.isKindOf(Dictionary)) { home = turned.(y) };
				};
				order.do { |key|
					if(noSave.includes(key).not) {
						var p = params[key];
						var base = ((home[key.asString] !? _.asFloat) ? p[\def]).clip(p[\lo], p[\hi]);
						out[key.asString] = dealDial.(key, p[\lo], p[\hi], base, 1.0.rand, 1.0.rand).asFloat;
					};
				};
				File.mkdir(presetDir);
				if(writeTuning.(presetDir +/+ "random.yaml", out, "# A spacedub preset: every dial, dealt at random.\n")) {
					stOff.(); loadPreset.("random");
				} { sendPreset.() };
			});
			// /sd/preset/save name, /sd/preset/load name
			onDesk.('/sd/preset/save', { |msg|
				var name = cleanName.(msg[1] ? "");
				if(name.notEmpty) {
					var out = tuning.();
					File.mkdir(presetDir);
					if(writeTuning.(presetDir +/+ name ++ ".yaml", out,
							"# A spacedub preset: every dial, saved from the panel.\n")) {
						// Reset comes back to what was just saved.
						preset = out;
						presetName = name; presetDirty = false;
						File.mkdir(root +/+ "state");
						File.use(presetNamePath, "w", { |f| f.write(name) });
						// The station plays it as saved, from the next riddim.
						if(stDay == name) { stA = stRead.(name) ? stA; stRev = stRev + 1 };
						if(stNight == name) { stB = stRead.(name) ? stB; stRev = stRev + 1 };
						"DESK preset % saved".format(name).postln;
					};
				};
				sendPreset.();
			});
			// The panel deleted a preset's file. If it was the one loaded,
			// the dials stay and are no longer anything saved.
			onDesk.('/sd/preset/gone', { |msg|
				if(cleanName.(msg[1] ? "") == presetName) { presetDirty = true };
				sendPreset.();
			});
			// /sd/preset/changes: what a save would change in the loaded
			// preset, for the panel's list. Answered with the preset's name,
			// how many dials differ, and for each (at most 80) its name,
			// where it is now and where the preset has it. The tempo and
			// the echo's time are the riddim's and are left out.
			changes = {
				var now = tuning.(), out = List.new;
				order.do { |key|
					if(noSave.includes(key).not and: { key != \tape_bpm } and: { key != 'echo.time' }) {
						var k = key.asString, was = preset[k], v = now[k];
						was = if(was.notNil) { was.asFloat.clip(params[key][\lo], params[key][\hi]) } { params[key][\def].asFloat };
						if(v.notNil and: { (v.asFloat - was).abs > 0.002 }) { out.add([k, v.asFloat, was]) };
					};
				};
				out;
			};
			onDesk.('/sd/preset/changes', {
				var list = changes.();
				panelAddr.sendMsg('/sd/preset/changes', presetName, list.size, *list.asArray.keep(80).flatten);
			});
			onDesk.('/sd/preset/load', { |msg|
				var name = cleanName.(msg[1] ? "");
				if(name.notEmpty) { stOff.(); loadPreset.(name) };
			});
			// /sd/station/set on day night period: the station's switch, its
			// two presets and how long a turn takes in seconds (a day when
			// left out). It stays off unless both presets can be read.
			onDesk.('/sd/station/set', { |msg|
				var was = stOn, d = cleanName.(msg[2] ? ""), n = cleanName.(msg[3] ? "");
				var a = stRead.(d), b = stRead.(n);
				stDay = d; stNight = n; stA = a; stB = b; stRev = stRev + 1;
				stPeriod = stPeriodOf.(msg[4]);
				stOn = ((msg[1] ? 0).asFloat > 0.5) and: { a.notNil } and: { b.notNil };
				stX = -1;
				stWrite.();
				if(stOn) { stNow.() } { if(was) { leanForget.(); stRestore.() } };
				sendStation.();
				"DESK station % (% by day, % by night, a turn of % s)".format(if(stOn) { "on" } { "off" }, d, n, stPeriod).postln;
			});
			SystemClock.sched(1, { sendPreset.(); 2 });

			if(ctx[\speakersLinked].not) {
				var dev;
				// The whole table as the engine has it, one dial a line, in
				// the words of `spacedub-cli dials`, and then whatever
				// config/dials.tsv names that no file added.
				onDesk.('/sd/dev/dials', {
					order.do { |key|
						var p = params[key], flags = List.new;
						if(noSave.includes(key)) { flags.add("nosave") };
						if(kindRiddim.includes(key)) { flags.add("riddim") };
						if(kindTime.includes(key)) { flags.add("time") };
						if(stSnap.includes(key)) { flags.add("snap") };
						"DIAL\t%\t%\t%\t%\t%".format(key, p[\lo].asFloat.asStringPrec(17), p[\hi].asFloat.asStringPrec(17), p[\def].asFloat.asStringPrec(17),
							if(flags.isEmpty) { "-" } { flags.join(",") }).postln;
					};
					dialTable.keys.asArray.sort.do { |key|
						if(params[key].isNil) { "DIALS: % is in config/dials.tsv and no file adds it".format(key).postln };
					};
					"DIALS END".postln;
				});
				// /sd/dev/rest name value: where a dial rests, for this run
				// of the dev engine. (The station gives a dial that neither
				// of its presets names its resting value, and the parity
				// fixtures are posted with `feel_gap` at 1.)
				onDesk.('/sd/dev/rest', { |msg|
					var key = msg[1].asSymbol, p = params[key];
					if(p.notNil and: { msg[2].isNumber }) { p[\def] = msg[2].asFloat.clip(p[\lo], p[\hi]); "REST % %".format(key, p[\def]).postln };
				});
				// /sd/dev/in strip freq db. db below -100 stops it.
				onDesk.('/sd/dev/in', { |msg|
					var n = msg[1].asSymbol;
					if(dev.notNil) { dev.set(\gate, 0); dev = nil };
					if((msg[3].asFloat > -100) and: { inBus[n].notNil }) {
						dev = Synth(\sdDevIn, [\out, inBus[n], \freq, msg[2].asFloat,
							\level, msg[3].asFloat.dbamp], srcGroup);
					};
				});
			};

			OSCFunc({ |msg|
				// A reply already on its way when a seek is asked for still
				// counts from the old place: skip those.
				if(tapeSynth.notNil and: { msg[1] == tapeSynth.nodeID } and: { tapeDur > 0 }
						and: { (Main.elapsedTime - tapeSeekAt) > 0.4 }) {
					tapePos = (tapeSeek + msg[3]) % tapeDur;
				};
			}, '/sd/tapepos', s.addr);

			SystemClock.sched(0, { sendTape.(); 0.5 });
			SystemClock.sched(0, { sendDesk.(); 2 });
			sendSpec.();

			"DESK READY strips=% spring=%".format(stripNames, if(hasSpring) { "faust" } { "stand-in" }).postln;
		}
	);
}
