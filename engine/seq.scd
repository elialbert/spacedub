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
	var hooks = List.new, json, sendRiddim, drift, styleAt;

	// Smooth noise over the bars, 0 to 1: a random value every `period`
	// bars, eased between.
	drift = { |seed, chan, bar, period|
		var k = (bar / period).floor, x = (bar / period) - k;
		var u = { |i| ctx[\rngMake].((seed * 13.0) + (chan * 2003.0) + (i * 6007.0)).value };
		var a = u.(k), b = u.(k + 1);
		x = x * x * (3 - (2 * x));
		a + ((b - a) * x);
	};
	// The bass style a riddim has at a bar.
	styleAt = { |r, bar|
		var plan = r[\bassPlan];
		plan[(bar div: 8).clip(0, plan.size - 1)];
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
	sendRiddim = { if(riddim.notNil) { panelAddr.sendMsg('/sd/riddim', json.(riddim)) } };

	setRiddim = { |r, startTime|
		var changed = riddim.isNil or: { riddim[\seed] != r[\seed] } or: { riddim[\bars] != r[\bars] }
			or: { riddim[\feel] != r[\feel] };
		riddim = r;
		riddimStart = startTime;
		stepDur = 60 / r[\bpm] / 4;
		lastBass = nil;
		// The echo is in time with the riddim: three sixteenths.
		ctx[\deskSet].(\tape_bpm, r[\bpm]);
		ctx[\deskSet].('echo.time', stepDur * 3);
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
		// Wander: every voice's tone drifts slowly as the bars go by, the
		// bass's most of all. Each drift is a function of the seed and
		// the bar, so it is the same on every hearing.
		var wander = get.(\feel_wander) ? 0, seed = riddim[\seed] ? 0;
		var dr = { |chan, period, span| (drift.(seed, chan, bar + (step / 16), period) - 0.5) * 2 * span * wander };
		var bassTone = [\crunch, (crunch + dr.(1, 13, 0.5)).clip(0, 1), \deep, (deep + dr.(2, 29, 0.3)).clip(0, 1),
			\tone, (0.5 + dr.(3, 17, 0.5)).clip(0, 1), \shape, (0.3 + dr.(4, 11, 0.45)).clip(0, 1),
			\open, (0.35 + dr.(5, 19, 0.45)).clip(0, 1), \pluck, (0.3 + dr.(6, 23, 0.4)).clip(0, 1)];
		var bassPat = p[\bass];
		if(riddim[\bassPlan].notNil) { bassPat = riddim[\bassStyles][styleAt.(riddim, bar) - 1] };
		crunch = (crunch + dr.(7, 21, 0.25)).clip(0, 1);
		deep = (deep + dr.(8, 31, 0.2)).clip(0, 1);
		organic = (organic + dr.(9, 27, 0.3)).clip(0, 1);
		tone = [\crunch, crunch, \deep, deep];
		chordTone = tone ++ [\organic, organic];

		hooks.do { |h| h.(riddim, n, when) };

		// The last bars of a riddim are the airlock: the band is silent.
		if(bar >= (riddim[\bars] - (riddim[\airlock] ? 0))) { p = (); bassPat = nil };

		at.(bassPat, bar).do { |e|
			if(e[0] == step) {
				var hz = band.safeHz((riddim[\root] + e[1]).midicps);
				band.note(\bass, t, [\freq, hz, \from, if((e[4] > 0) and: { lastBass.notNil }) { lastBass } { hz },
					\slide, (e[4] * stepDur * 0.45).max(0.03), \dur, e[2] * stepDur, \amp, e[3] * trim] ++ bassTone);
				lastBass = hz;
			};
		};
		at.(p[\kick], bar).do { |e| if(e[0] == step) { band.note(\kick, td, [\amp, e[1] * trim] ++ tone) } };
		at.(p[\snare], bar).do { |e| if(e[0] == step) { band.note(\snare, td, [\amp, e[1] * trim, \tone, e[2]] ++ tone) } };
		at.(p[\hat], bar).do { |e| if(e[0] == step) { band.note(\hat, td, [\amp, e[1] * trim, \decay, e[2]] ++ chordTone) } };
		at.(p[\stab], bar).do { |e|
			if(e[0] == step) {
				band.note(\stab, t, [\amp, e[1] * back, \decay, e[2] * stepDur * 1.2, \freqs, chordHz.(chord, 55, 4)] ++ chordTone);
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
			if(pick[\riddim][\seed] != riddim[\seed] or: { pick[\start] != riddimStart }
					or: { pick[\riddim][\feel] != riddim[\feel] }) {
				// A new riddim, which begins in the quiet of the airlock:
				// the moment to set this clock by the wall clock again.
				wall0 = Date.getDate.rawSeconds;
				logical0 = thisThread.seconds;
				now = wallNow.();
				pick = ctx[\schedule].(now);
				setRiddim.(pick[\riddim], pick[\start]);
				nextStep = ((now - riddimStart) / stepDur).ceil.asInteger.max(0);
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
			panelAddr.sendMsg('/sd/band', if(running) { 1 } { 0 }, bar, r[\bars], r[\bpm].asFloat,
				noteNames[r[\root] % 12] ++ " minor", r[\skeleton].asString,
				r[\name].asString ++ if(r[\bassPlan].notNil) { ", " ++ r[\bassNames][styleAt.(r, bar.max(0)) - 1] ++ " bass" } { "" },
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
			setRiddim.(pick[\riddim], pick[\start]);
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
			// makes sound, and the speaker volume back where the engine
			// starts it, so the next Start is never loud.
			ctx[\onDesk].('/sd/show', { |msg|
				switch(msg[1].asSymbol,
					\start, { ctx[\deskSet].(\cond_auto, 1); start.() },
					\stop, {
						stop.();
						ctx[\tapeStop].value;
						ctx[\deskSet].(\room_on, 0);
						ctx[\volReset].value;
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
						r[\patterns][\bass].do { |bar| bar.do { |e|
							var hz = (r[\root] + e[1]).midicps;
							lowHz = lowHz.min(hz); hiHz = hiHz.max(hz);
						} };
					};
					"GEN % riddims, bass from % to % Hz, %".format(n, lowHz.round(0.1), hiHz.round(0.1), skel).postln;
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
