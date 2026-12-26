// spacedub sequencer: plays a riddim on the band, in step with the clock.
//
// Where the music is, is a function of the time and nothing else. A bar
// number is (now - the riddim's start) / the length of a bar, so starting
// the band joins the riddim wherever it has got to. Notes are sent to the
// server a little ahead, stamped with the moment they should sound, so the
// language's own timing does not matter.
//
// The band is stopped when the engine starts.
{ |ctx|
	var band = ctx[\band], panelAddr = ctx[\panelAddr];
	var running = false, riddim, riddimStart = 0, stepDur = 0.1, nextStep = 0;
	var wall0 = 0, logical0 = 0, lastBass = nil, offset = 0;
	var wallNow, setRiddim, playStep, tick, start, stop, sendBand, chordHz, at;
	var lookahead = 0.15, noteNames = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
	var hooks = List.new, json, sendRiddim, sentKey = nil, drift, blockAt, character, persons, personKeys, lastMid = nil;
	var personWeights;

	// Smooth noise over the bars, 0 to 1: a random value every `period`
	// bars, eased between.
	drift = { |seed, chan, bar, period|
		var k = (bar / period).floor, x = (bar / period) - k;
		var u = { |i| ctx[\rngMake].((seed * 13.0) + (chan * 2003.0) + (i * 6007.0)).value };
		var a = u.(k), b = u.(k + 1);
		x = x * x * (3 - (2 * x));
		a + ((b - a) * x);
	};
	// The plan's entry for a bar (see riddim.scd), or nil for a riddim
	// without a plan.
	blockAt = { |r, bar|
		var plan = r[\plan];
		if(plan.isNil) { nil } { plan[(bar div: 8).clip(0, plan.size - 1)] };
	};

	// The bass's character. It has five personalities, each a setting of
	// the character synth (band.scd), and is always somewhere between
	// them: each has a weight that rises and falls over a minute or three,
	// on a period of its own. The weights are raised to a high power, so
	// whichever is ahead mostly has the bass to itself and the others are
	// heard in the crossings (at the third power it sat in the middle of
	// all five nearly all the time). `x_persona` is the power: 0 is the
	// third, its default (two thirds) the seventh, and from there it
	// climbs steeply to the fortieth at 1, where the one ahead has the
	// bass to itself nearly all the time. The
	// plan can lean it toward one. Wander is how far from the middle of
	// all five it is allowed to go.
	//          level shape open  res   grit  pulse pluck string inharm tremor swell bloom ghost attack glide
	persons = [
		[0.06, 0,    0.1,  0,    0,    0,    0,    0,    0,    0,    0,    0,    0,    0.6,  0.3],   // abyssal
		[0.5,  0.25, 0.45, 0.85, 0,    0,    0.1,  0,    0,    0.3,  0.6,  0.2,  0.1,  0.6,  1],     // liquid
		[0.7,  0.8,  0.5,  0.2,  0.9,  0.8,  0,    0,    0,    0.1,  0,    0.7,  0,    0,    0.1],   // mechanical
		[0.6,  0.15, 0.6,  0.2,  0,    0,    0.9,  0.85, 0,    0,    0,    0,    0.3,  0,    0.3],   // organic
		[0.55, 0.3,  0.7,  0.5,  0.1,  0.1,  0,    0,    0.9,  0.7,  0.4,  0.4,  0.9,  0.3,  0.6]    // extraterrestrial
	];
	personKeys = [\level, \shape, \open, \res, \grit, \pulse, \pluck, \string, \inharm, \tremor, \swell, \bloom,
		\ghost, \attack, \glide];
	// How much of the bass each personality has at a bar: five shares
	// that add up to one.
	personWeights = { |r, pos, lean|
		var seed = r[\seed] ? 0;
		var x = (ctx[\deskGet].(\x_persona) ? (2 / 3)).clip(0, 1);
		var power = if(x <= 0.667) { (3 + (6 * x)).round(0.1) } { 7 * ((40 / 7) ** ((x - 0.667) * 3)) };
		var w = persons.collect { |p, i| drift.(seed, 20 + i, pos, [41, 53, 67, 47, 59][i]) };
		// Above the seventh power the weights are measured against the
		// one ahead: raised that high by themselves they would all be
		// too small to divide by.
		w = if(power <= 7) { w ** power } { (w / w.maxItem.max(0.0001)) ** power };
		if(lean >= 0) { w[lean] = w[lean] + 0.5 };
		w / w.sum.max(0.001);
	};
	character = { |r, pos, lean, wander, crunch, deep|
		var mean = persons.sum / persons.size;
		var w = personWeights.(r, pos, lean);
		var v, out = ();
		v = (persons * w).sum;
		v = mean + ((v - mean) * (wander / 0.7).clip(0, 1.5));
		personKeys.do { |k, i| out[k] = v[i].clip(0, 1) };
		// The dials still count: Crunchier is more grit and more of the
		// character, Deeper closes it and pulls it back.
		out[\grit] = (out[\grit] + ((crunch - 0.5) * 0.6)).clip(0, 1);
		out[\open] = (out[\open] - ((deep - 0.65) * 0.4)).clip(0, 1);
		out[\level] = (out[\level] * (0.55 + (crunch * 0.9)) * (1.25 - (deep * 0.4))).clip(0, 1.2);
		out[\args] = [\shape, \open, \res, \grit, \pulse, \pluck, \string, \inharm, \tremor, \swell, \bloom]
			.collect { |k| [k, out[k]] }.flatten;
		out;
	};

	// A clock that follows the language's logical time exactly, set from
	// the wall clock when the band starts, so notes keep sample-exact
	// spacing. `offset` shifts it, for rendering another moment.
	wallNow = { wall0 + (thisThread.seconds - logical0) + offset };

	chordHz = { |chord, lowMidi, count|
		// Each chord note, moved into the octave starting at lowMidi.
		var notes = chord.collect { |semi|
			var m = riddim[\root] + semi;
			while { m < lowMidi } { m = m + 12 };
			while { m >= (lowMidi + 12) } { m = m - 12 };
			m;
		}.sort;
		notes.keep(count).collect(_.midicps);
	};

	// The chord sounding now, for anything outside the band that wants to
	// be in key (the vocoder).
	ctx[\chordNow] = { |lowMidi = 55, count = 4|
		if(riddim.isNil) { [110, 130.8, 164.8, 196] } {
			var bar = ((wallNow.() - riddimStart) / (stepDur * 16)).floor.asInteger.max(0);
			chordHz.(riddim[\chords][riddim[\chordBars][bar % riddim[\chordBars].size]], lowMidi, count);
		};
	};
	ctx[\chordHz] = { |chord, lowMidi, count| chordHz.(chord, lowMidi, count) };

	at = { |pattern, bar| if(pattern.isNil or: { pattern.isEmpty }) { [] } { pattern[bar % pattern.size] } };

	// A riddim record as JSON, for the panel's marks.
	json = { |x|
		case
		{ x.isKindOf(Dictionary) } {
			"{" ++ x.keys.asArray.sort.collect { |k| k.asString.quote ++ ":" ++ json.(x[k]) }.join(",") ++ "}"
		}
		{ x.isKindOf(String) or: { x.isKindOf(Symbol) } } { x.asString.quote }
		{ x.isKindOf(SequenceableCollection) } { "[" ++ x.collect { |y| json.(y) }.join(",") ++ "]" }
		{ x.isNumber } { if(x.isInteger) { x.asString } { x.round(0.0001).asString } }
		{ "null" };
	};
	// The plan and its phrases are left out: they are long, and the seed
	// and the dials (`feel`) give them back.
	sendRiddim = {
		if(riddim.notNil) {
			var r = riddim.copy, bar = ((wallNow.() - riddimStart) / (stepDur * 16)).floor.asInteger.max(0);
			var blk = blockAt.(riddim, bar);
			// With a plan, the bass plays the phrase of the block it is
			// in, and not the riddim's first sketch: a mark should hold
			// what was heard.
			if(blk.notNil and: { riddim[\bassPhrases].notNil }) {
				r[\patterns] = r[\patterns].copy;
				r[\patterns][\bass] = riddim[\bassPhrases][blk[\bass]];
				r[\block] = blk[\label].asString;
			};
			sentKey = [riddim[\seed], riddim[\feel], riddim[\bars], bar div: 8];
			[\plan, \bassPhrases, \midPhrases].do { |k| r.removeAt(k) };
			panelAddr.sendMsg('/sd/riddim', json.(r));
		};
	};

	setRiddim = { |r, startTime, force = false|
		// A riddim written again under a character dial keeps its tempo:
		// then the echo time is left alone, in case a hand has moved it.
		var moved = force or: { riddim.isNil } or: { riddim[\seed] != r[\seed] } or: { riddim[\bpm] != r[\bpm] };
		var changed = riddim.isNil or: { riddim[\seed] != r[\seed] } or: { riddim[\bars] != r[\bars] }
			or: { riddim[\feel] != r[\feel] };
		riddim = r;
		riddimStart = startTime;
		stepDur = 60 / r[\bpm] / 4;
		lastBass = nil;
		lastMid = nil;
		// The echo is in time with the riddim: three sixteenths.
		if(moved) {
			ctx[\deskSet].(\tape_bpm, r[\bpm]);
			ctx[\deskSet].('echo.time', stepDur * 3);
		};
		if(changed) { sendRiddim.() };
	};

	// Schedule everything that happens on one step. n counts sixteenths
	// from the start of the riddim; `when` is seconds from now.
	playStep = { |n, when|
		var bar = n div: 16, step = n % 16, p = riddim[\patterns];
		var chord = riddim[\chords][riddim[\chordBars][bar % riddim[\chordBars].size]];
		var swing = if(step.odd) { riddim[\swing] * stepDur } { 0 };
		var trim = ctx[\deskGet].(\band_trim).dbamp;
		var t = when + swing, td = t + riddim[\lag];
		// The character dials for the sound, read at every step so that
		// they are heard on the next note.
		var get = ctx[\deskGet], crunch = get.(\feel_crunch) ? 0, deep = get.(\feel_deep) ? 0;
		var organic = get.(\feel_organic) ? 0;
		var tone = [\crunch, crunch, \deep, deep], chordTone = tone ++ [\organic, organic];
		// Less synth: the chord voices also sit further back, to -5 dB.
		var back = trim * (1 - (organic * 0.44));
		// Wander: every voice's tone drifts slowly as the bars go by. Each
		// drift is a function of the seed and the bar, so it is the same
		// on every hearing.
		var wander = get.(\feel_wander) ? 0, seed = riddim[\seed] ? 0, pos = bar + (step / 16);
		var dr = { |chan, period, span| (drift.(seed, chan, pos, period) - 0.5) * 2 * span * wander };
		// The stab's filter, the hat's length and the snare's tone drift by
		// a dial of their own (`x_drift`; they were Wander's at first).
		var xDrift = get.(\x_drift) ? 0.7;
		var dr2 = { |chan, period, span| (drift.(seed, chan, pos, period) - 0.5) * 2 * span * xDrift };
		var mono = (get.(\x_mono_bass) ? 0) > 0.5, phaser = get.(\x_phaser) ? 0;
		var blk = blockAt.(riddim, bar), off = [], bassPat = p[\bass], midPat = nil, dyn = 1;
		var ch = character.(riddim, pos, if(blk.notNil) { blk[\lean] } { -1 }, wander, crunch, deep);
		if(blk.notNil) {
			off = blk[\off];
			dyn = blk[\dyn];
			bassPat = riddim[\bassPhrases][blk[\bass]];
			if(blk[\mid] > 0) { midPat = riddim[\midPhrases][blk[\bass]] };
			// Instruments the plan has sitting this block out.
			if(off.notEmpty) { p = p.copy; off.do { |v| p.removeAt(v) } };
		};
		crunch = (crunch + dr.(7, 21, 0.25)).clip(0, 1);
		deep = (deep + dr.(8, 31, 0.2)).clip(0, 1);
		organic = (organic + dr.(9, 27, 0.3)).clip(0, 1);
		tone = [\crunch, crunch, \deep, deep];
		chordTone = tone ++ [\organic, organic];

		hooks.do { |h| h.(riddim, n, when) };

		// The last bars of a riddim are the airlock: the band is silent.
		if(bar >= (riddim[\bars] - (riddim[\airlock] ? 0))) { p = (); bassPat = nil; midPat = nil };

		// The bass is two synths a note: the body, a clean fundamental,
		// and the character, everything above it. They share the pitch
		// and nothing else, and sit on two strips (bass and growl).
		at.(bassPat, bar).do { |e|
			if(e[0] == step) {
				var hz = band.safeHz((riddim[\root] + e[1]).midicps);
				var rn = ctx[\rngMake].((seed * 3.0) + (n * 7919.0) + 17), soft = rn.value < ch[\attack];
				var attack = if(soft) { 0.03 + (rn.value * 0.09) } { 0.004 };
				var from = if((e[4] > 0) and: { lastBass.notNil }) { lastBass } { hz };
				var slide = (e[4] * stepDur * 0.45 * (0.4 + (ch[\glide] * 2.2))).max(0.03);
				var dur = e[2] * stepDur, bodyDur = dur, rel = -1;
				// One bass note at a time (`x_mono_bass`): a note that would
				// still be sounding when the next begins, its release
				// included, is cut to end there instead.
				if(mono) {
					var here = at.(bassPat, bar).select { |x| x[0] > e[0] }.collect { |x| x[0] };
					var next = at.(bassPat, bar + 1).collect { |x| x[0] + 16 };
					var gap = (((here ++ next).minItem ? 64) - e[0]) * stepDur;
					if((attack + dur + 0.08 + (deep * 0.14)) > gap) {
						rel = 0.03;
						bodyDur = (gap - attack - rel).max(0.02);
					};
				};
				band.note(\bass, t, [\freq, hz, \from, from, \slide, slide, \dur, bodyDur, \amp, e[3] * trim * dyn,
					\deep, deep, \attack, attack, \pres, get.(\bass_presence) ? 0, \tone, 0.2 + (ch[\shape] * 0.5), \shape, ch[\shape] * 0.5,
					\rel, rel]);
				band.note(\growl, t, [\freq, hz, \from, from, \slide, slide, \dur, dur,
					\amp, e[3] * trim * dyn * ch[\level], \attack, attack, \pulseHz, 1 / stepDur,
					// A ghost is left behind by about one note in three.
					\ghost, if(rn.value < 0.35) { ch[\ghost] } { 0 }] ++ ch[\args]);
				lastBass = hz;
			};
		};
		// The second bass, when the plan has one: the same character an
		// octave up, with a fundamental of its own and no sub.
		at.(midPat, bar).do { |e|
			if(e[0] == step) {
				var hz = (riddim[\root] + e[1]).midicps;
				band.note(\mid, t, [\freq, hz, \from, if((e[4] > 0) and: { lastMid.notNil }) { lastMid } { hz },
					\slide, (e[4] * stepDur * 0.6).max(0.03), \dur, e[2] * stepDur,
					\amp, e[3] * trim * 0.6 * (0.5 + (ch[\level] * 0.5)), \attack, 0.006, \pulseHz, 1 / stepDur,
					\fund, 0.6, \ghost, 0] ++ ch[\args]);
				lastMid = hz;
			};
		};
		at.(p[\kick], bar).do { |e|
			if(e[0] == step) {
				band.note(\kick, td, [\amp, e[1] * trim] ++ tone);
				// The kick ducks the bass (`duck_db`), unless it is cut.
				if(((get.(\duck_db) ? 0) > 0) and: { (get.('kick.mute') ? 0) < 0.5 }) { ctx[\duck].(td) };
			};
		};
		at.(p[\snare], bar).do { |e| if(e[0] == step) { band.note(\snare, td, [\amp, e[1] * trim, \tone, (e[2] + dr2.(13, 29, 0.3)).clip(0, 1)] ++ tone) } };
		// The hat's phaser (`x_phaser`): its notches move over six bars,
		// against the eight of everything else.
		at.(p[\hat], bar).do { |e| if(e[0] == step) { band.note(\hat, td, [\amp, e[1] * trim, \decay, e[2] * (1 + dr2.(12, 23, 0.5)),
			\phaser, phaser, \phHz, 2200 * (2 ** (1.1 + (1.1 * (pos * 2pi / 6).sin)))] ++ chordTone) } };
		at.(p[\stab], bar).do { |e|
			if(e[0] == step) {
				// The stab's filter opens and closes over some thirty bars.
				band.note(\stab, t, [\amp, e[1] * back, \decay, e[2] * stepDur * 1.2, \freqs, chordHz.(chord, 55, 4),
					\cutoff, 1300 * (2 ** dr2.(11, 32, 1.1))] ++ chordTone);
			};
		};
		at.(p[\skank], bar).do { |e|
			if(e[0] == step) { band.note(\skank, t, [\amp, e[1] * back, \freqs, chordHz.(chord, 60, 4)] ++ chordTone) };
		};
		at.(p[\organ], bar).do { |e|
			if(e[0] == step) {
				band.note(\organ, t, [\amp, e[1] * back, \dur, e[2] * stepDur * 0.6, \freqs, chordHz.(chord, 53, 3)] ++ chordTone);
			};
		};
	};

	tick = {
		var now = wallNow.(), horizon, stepTime;
		if(running) {
			var pick = ctx[\schedule].(now);
			// (Or the same riddim written again, after a character dial moved.)
			var fresh = (pick[\riddim][\seed] != riddim[\seed]) or: { pick[\start] != riddimStart };
			if(fresh) {
				// A new riddim, which begins in the quiet of the airlock:
				// the moment to set this clock by the wall clock again.
				wall0 = Date.getDate.rawSeconds;
				logical0 = thisThread.seconds;
				now = wallNow.();
				pick = ctx[\schedule].(now);
				setRiddim.(pick[\riddim], pick[\start]);
				nextStep = ((now - riddimStart) / stepDur).ceil.asInteger.max(0);
			} {
				// The same riddim written again in place: the steps already
				// sent stay sent, or they would sound twice.
				if(pick[\riddim][\feel] != riddim[\feel]) { setRiddim.(pick[\riddim], pick[\start]) };
			};
			horizon = now + lookahead;
			stepTime = riddimStart + (nextStep * stepDur);
			// The clock has jumped ahead (a moved clock, or the machine
			// was asleep): start again from now. Playing every step in
			// between at once would flood the server.
			if(stepTime < (now - 1)) {
				nextStep = ((now - riddimStart) / stepDur).ceil.asInteger.max(0);
				stepTime = riddimStart + (nextStep * stepDur);
			};
			while { stepTime < horizon } {
				playStep.(nextStep, stepTime - now + 0.05);
				nextStep = nextStep + 1;
				stepTime = riddimStart + (nextStep * stepDur);
			};
		};
	};

	sendBand = {
		var bar = 0, r;
		if(running.not) {
			// Stopped: still show what the broadcast has reached.
			var pick = ctx[\schedule].(wallNow.());
			riddim = pick[\riddim];
			riddimStart = pick[\start];
			stepDur = 60 / riddim[\bpm] / 4;
		};
		r = riddim;
		if(r.notNil) {
			bar = ((wallNow.() - riddimStart) / (stepDur * 16)).floor.asInteger;
			// The riddim's record follows the riddim, stopped or playing,
			// and the plan's block.
			if(sentKey != [r[\seed], r[\feel], r[\bars], bar.max(0) div: 8]) { sendRiddim.() };
			panelAddr.sendMsg('/sd/band', if(running) { 1 } { 0 }, bar, r[\bars], r[\bpm].asFloat,
				noteNames[r[\root] % 12] ++ if(r[\mode] == \phrygian) { " phrygian" } { " minor" }, r[\skeleton].asString,
				r[\name].asString ++ if(r[\plan].notNil) { ", " ++ blockAt.(r, bar.max(0))[\label] } { "" },
				r[\seed].asInteger.asString,
				if(ctx[\clock].held) { 1 } { 0 }, offset.asFloat);
		};
	};

	start = {
		var pick;
		if(running.not) {
			wall0 = Date.getDate.rawSeconds;
			logical0 = thisThread.seconds;
			pick = ctx[\schedule].(wallNow.());
			setRiddim.(pick[\riddim], pick[\start], true);
			nextStep = ((wallNow.() - riddimStart) / stepDur).ceil.asInteger.max(0);
			running = true;
			hooks.do { |h| h.(riddim, nil, 0) };
		};
		sendBand.();
	};

	stop = {
		running = false;
		hooks.do { |h| h.(riddim, \stop, 0) };
		sendBand.();
	};

	(
		running: { running },
		riddim: { riddim },
		now: { wallNow.() },
		// When the riddim in play began, as the sequencer has it.
		riddimStart: { riddimStart },
		// A hook is called for every step as hook.(riddim, n, when), with
		// n nil when the band starts and \stop when it stops.
		addHook: { |self, func| hooks.add(func) },
		setOffset: { |self, seconds| offset = seconds },

		begin: {
			var pick;
			wall0 = Date.getDate.rawSeconds;
			logical0 = thisThread.seconds;
			// Headroom for the whole band, so the limiter is not always working.
			ctx[\deskAdd].(\band_trim, -24, 0, -8, { });
			pick = ctx[\schedule].(wallNow.());
			riddim = pick[\riddim];
			riddimStart = pick[\start];
			stepDur = 60 / riddim[\bpm] / 4;

			// /sd/band play | stop | skip | hold | unhold | broadcast
			ctx[\onDesk].('/sd/band', { |msg|
				var clock = ctx[\clock];
				switch(msg[1].asSymbol,
					\play, { start.() },
					\stop, { stop.() },
					// Skip: move this engine's clock to the next riddim.
					\skip, { clock.hold(wallNow.(), false); offset = offset + (clock.endOf(wallNow.()) - wallNow.()) + 0.2 },
					\hold, { clock.hold(wallNow.(), true) },
					\unhold, { clock.hold(wallNow.(), false) },
					// Back to the broadcast as everyone would hear it.
					\broadcast, { clock.hold(wallNow.(), false); offset = 0 }
				);
				sendBand.();
			});
			// /sd/show start | stop: the whole machine from one button. Start
			// is the band with the conductor on. Stop is everything that
			// makes sound.
			ctx[\onDesk].('/sd/show', { |msg|
				switch(msg[1].asSymbol,
					\start, { ctx[\deskSet].(\cond_auto, 1); start.() },
					\stop, {
						stop.();
						ctx[\tapeStop].value;
						ctx[\deskSet].(\room_on, 0);
					}
				);
				sendBand.();
			});
			if(ctx[\speakersLinked].not) {
				// /sd/dev/clock seconds: shift the clock, to visit another moment.
				ctx[\onDesk].('/sd/dev/clock', { |msg| offset = msg[1].asFloat });
				// /sd/dev/day: post today's riddims. /sd/dev/gen n: make n
				// riddims and post the lowest bass note of any of them.
				ctx[\onDesk].('/sd/dev/day', {
					var list = ctx[\clock].dayList(wallNow.());
					"DAY % riddims".format(list.size).postln;
					list.do { |e, i|
						var r = e[\riddim];
						"DAY % +%min % bpm % bars % seed %".format(i, ((e[\start] - list[0][\start]) / 60).round(0.1),
							r[\bpm], r[\bars], r[\name], r[\seed].asInteger).postln;
					};
				});
				ctx[\onDesk].('/sd/dev/gen', { |msg|
					var lowHz = 1000, hiHz = 0, n = msg[1].asInteger, skel = IdentityDictionary.new;
					n.do { |i|
						var r = ctx[\riddims][\make].(nil, ctx[\seedMix].(i, 777));
						skel[r[\skeleton]] = (skel[r[\skeleton]] ? 0) + 1;
						// Every phrase the plan may play, and the first sketch.
						((r[\bassPhrases] ? []) ++ [r[\patterns][\bass]]).do { |ph| ph.do { |bar| bar.do { |e|
							var hz = (r[\root] + e[1]).midicps;
							lowHz = lowHz.min(hz); hiHz = hiHz.max(hz);
						} } };
					};
					"GEN % riddims, bass from % to % Hz, %".format(n, lowHz.round(0.1), hiHz.round(0.1), skel).postln;
				});
				// /sd/dev/plan: post the playing riddim's plan, block by block.
				ctx[\onDesk].('/sd/dev/plan', {
					var r = ctx[\schedule].(wallNow.())[\riddim];
					(r[\plan] ? []).do { |b, k|
						"PLAN % % dyn % lean % off % | %".format(k, b[\label], b[\dyn], b[\lean], b[\off],
							r[\bassPhrases][b[\bass]].collect { |bar|
								bar.collect { |e| "%:%".format(e[0], e[1]) }.join(" ") }.join(" / ")).postln;
					};
				});
				// /sd/dev/persona: post how much of the bass its leading
				// personality has, over the playing riddim, at the dial's
				// present setting.
				ctx[\onDesk].('/sd/dev/persona', {
					var r = ctx[\schedule].(wallNow.())[\riddim], n = (r[\bars] div: 4).max(1);
					var tops = n.collect { |i| personWeights.(r, i * 4, -1).maxItem };
					"PERSONA x_persona % leader's share: mean % least % most %, above 0.8 for % of the riddim".format(
						ctx[\deskGet].(\x_persona).round(0.01), tops.mean.round(0.01), tops.minItem.round(0.01),
						tops.maxItem.round(0.01), (tops.count { |x| x > 0.8 } / n).round(0.01)).postln;
				});
				// /sd/dev/goto bar: shift the clock so that the riddim is at this bar.
				ctx[\onDesk].('/sd/dev/goto', { |msg|
					var pos = (wallNow.() - offset) - ctx[\schedule].(wallNow.() - offset)[\start];
					offset = (msg[1].asFloat * stepDur * 16) - pos;
				});
			};
			SystemClock.sched(0, { tick.(); 0.03 });
			SystemClock.sched(0, { sendBand.(); 0.5 });
			ctx[\onDesk].('/sd/desk/hello', { sendRiddim.() });
			sendRiddim.();
		}
	);
}
