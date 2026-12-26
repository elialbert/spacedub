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
	var epoch = 1798761600;  // 2027-01-01 00:00 UTC. Fixed for ever: never change it.
	var running = false, riddim, riddimStart = 0, stepDur = 0.1, nextStep = 0;
	var wall0 = 0, logical0 = 0, lastBass = nil, offset = 0;
	var wallNow, setRiddim, playStep, tick, start, stop, sendBand, chordHz, at;
	var lookahead = 0.15, noteNames = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
	var hooks = List.new;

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

	at = { |pattern, bar| if(pattern.isNil or: { pattern.isEmpty }) { [] } { pattern[bar % pattern.size] } };

	setRiddim = { |r, startTime|
		riddim = r;
		riddimStart = startTime;
		stepDur = 60 / r[\bpm] / 4;
		lastBass = nil;
		// The echo is in time with the riddim: three sixteenths.
		ctx[\deskSet].(\tape_bpm, r[\bpm]);
		ctx[\deskSet].('echo.time', stepDur * 3);
	};

	// Schedule everything that happens on one step. n counts sixteenths
	// from the start of the riddim; `when` is seconds from now.
	playStep = { |n, when|
		var bar = n div: 16, step = n % 16, p = riddim[\patterns];
		var chord = riddim[\chords][riddim[\chordBars][bar % riddim[\chordBars].size]];
		var swing = if(step.odd) { riddim[\swing] * stepDur } { 0 };
		var t = when + swing, td = t + riddim[\lag];

		hooks.do { |h| h.(riddim, n, t) };

		at.(p[\bass], bar).do { |e|
			if(e[0] == step) {
				var hz = band.safeHz((riddim[\root] + e[1]).midicps);
				band.note(\bass, t, [\freq, hz, \from, if((e[4] > 0) and: { lastBass.notNil }) { lastBass } { hz },
					\slide, 0.07, \dur, e[2] * stepDur, \amp, e[3]]);
				lastBass = hz;
			};
		};
		at.(p[\kick], bar).do { |e| if(e[0] == step) { band.note(\kick, td, [\amp, e[1]]) } };
		at.(p[\snare], bar).do { |e| if(e[0] == step) { band.note(\snare, td, [\amp, e[1], \tone, e[2]]) } };
		at.(p[\hat], bar).do { |e| if(e[0] == step) { band.note(\hat, td, [\amp, e[1], \decay, e[2]]) } };
		at.(p[\stab], bar).do { |e|
			if(e[0] == step) {
				band.note(\stab, t, [\amp, e[1], \decay, e[2] * stepDur * 1.2, \freqs, chordHz.(chord, 55, 4)]);
			};
		};
		at.(p[\skank], bar).do { |e|
			if(e[0] == step) { band.note(\skank, t, [\amp, e[1], \freqs, chordHz.(chord, 60, 4)]) };
		};
		at.(p[\organ], bar).do { |e|
			if(e[0] == step) {
				band.note(\organ, t, [\amp, e[1], \dur, e[2] * stepDur * 0.6, \freqs, chordHz.(chord, 53, 3)]);
			};
		};
	};

	tick = {
		var now = wallNow.(), horizon, stepTime;
		if(running) {
			var pick = ctx[\schedule].(now);
			if(pick[\riddim][\seed] != riddim[\seed] or: { pick[\start] != riddimStart }) {
				setRiddim.(pick[\riddim], pick[\start]);
				nextStep = ((now - riddimStart) / stepDur).ceil.asInteger.max(0);
			};
			horizon = now + lookahead;
			stepTime = riddimStart + (nextStep * stepDur);
			while { stepTime < horizon } {
				playStep.(nextStep, stepTime - now + 0.05);
				nextStep = nextStep + 1;
				stepTime = riddimStart + (nextStep * stepDur);
			};
		};
	};

	sendBand = {
		var bar = 0, r = riddim;
		if(r.notNil) {
			if(running) { bar = ((wallNow.() - riddimStart) / (stepDur * 16)).floor.asInteger };
			panelAddr.sendMsg('/sd/band', if(running) { 1 } { 0 }, bar, r[\bars], r[\bpm].asFloat,
				noteNames[r[\root] % 12] ++ " minor", r[\skeleton].asString, r[\name].asString, r[\seed]);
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

	// Until the generator and the day's schedule exist (milestone 4), the
	// schedule is one riddim that began at the epoch and loops.
	if(ctx[\schedule].isNil) {
		var hand = ctx[\riddims].hand;
		ctx[\schedule] = { |now|
			var barDur = 60 / hand[\bpm] * 4;
			var life = hand[\bars] * barDur;
			(riddim: hand, start: epoch + (((now - epoch) / life).floor * life));
		};
	};

	(
		epoch: epoch,
		running: { running },
		riddim: { riddim },
		now: { wallNow.() },
		// A hook is called for every step as hook.(riddim, n, when), with
		// n nil when the band starts and \stop when it stops.
		addHook: { |self, func| hooks.add(func) },
		setOffset: { |self, seconds| offset = seconds },

		begin: {
			var pick = ctx[\schedule].(Date.getDate.rawSeconds);
			riddim = pick[\riddim];
			riddimStart = pick[\start];
			stepDur = 60 / riddim[\bpm] / 4;

			// /sd/band play | stop
			ctx[\onDesk].('/sd/band', { |msg|
				if(msg[1].asSymbol == \play) { start.() } { stop.() };
			});
			SystemClock.sched(0, { tick.(); 0.03 });
			SystemClock.sched(0, { sendBand.(); 0.5 });
		}
	);
}
