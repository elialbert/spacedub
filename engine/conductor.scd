// spacedub conductor: plays the desk. It does not write notes.
//
// When a riddim starts the conductor writes the whole script for it: a list
// of gestures, each with a start and an end in sixteenths. The script comes
// from the riddim's seed through a small random generator of its own, so
// the same riddim always gets the same script.
//
// What the desk should be doing at any step is then a function of the
// script and the step: the resting values, changed by whichever gestures
// are active. Nothing is remembered from step to step, so joining a riddim
// half way through lands on the same desk as having been there all along.
//
// Three slow variables shape the script: density (how much of the band
// plays), wetness (how much goes to the effects) and tension (how often
// the big gestures come). Each wanders with the bars, leans on the hour of
// the day, and can be pushed from the panel.
//
// A control touched by hand belongs to the hand until it is given back.
{ |ctx|
	var seq = ctx[\seq], set = ctx[\deskSet], get = ctx[\deskGet], panelAddr = ctx[\panelAddr];
	var voices = ctx[\bandNames];
	var modulus = 2147483647.0;
	var script = [], scriptKey = nil, applied = IdentityDictionary.new, overrides = IdentitySet.new;
	var owned = IdentitySet.new, epoch = 0, lastVars = (d: 0.5, w: 0.5, t: 0.5, version: 0), lastActive = [];
	var tzOffset, rngMake, noise, varsAt, makeScript, desired, hook, apply, sendCond, ensure;
	var sendKeys, throwKeys, isAuto, stp, hitStep, lerp;
	// The lean from outside, as it stood when the script was written.
	var leanSnap = (d: 0, w: 0, t: 0);

	// A random generator that depends on nothing outside itself: the
	// Park-Miller sequence, in floats, which are exact at this size.
	rngMake = { |seed|
		var st = (seed.abs % (modulus - 1)) + 1;
		3.do { st = (st * 48271.0) % modulus };
		{ st = (st * 48271.0) % modulus; st / modulus };
	};

	// Smooth noise over the bars: a random value every 16 bars, eased
	// between. `chan` picks which of the slow variables.
	noise = { |seed, chan, bar|
		var k = bar div: 16, x = (bar % 16) / 16;
		var u = { |i| rngMake.((seed * 31.0) + (chan * 1009.0) + (i * 7919.0)).value };
		var a = u.(k), b = u.(k + 1);
		x = x * x * (3 - (2 * x));
		a + ((b - a) * x);
	};

	// Seconds to add to a UTC time to get local time.
	tzOffset = {
		var d = Date.getDate;
		var localSecs = (d.hour * 3600) + (d.minute * 60) + d.second;
		var utcSecs = d.rawSeconds % 86400;
		var off = (localSecs - utcSecs).round(900);
		if(off > 43200) { off = off - 86400 };
		if(off < -43200) { off = off + 86400 };
		off;
	}.value;
	ctx[\tzOffset] = tzOffset;

	lerp = { |a, b, x| a + ((b - a) * x.clip(0, 1)) };
	stp = { |bar, step| (bar * 16) + step };

	// The slow variables at a bar of a riddim that started at `start`.
	varsAt = { |riddim, start, bar|
		var total = riddim[\bars] - (riddim[\airlock] ? 0);
		var version = ((bar * 3) div: total.max(1)).clip(0, 2);
		var hour = ((start + (bar * 240 / riddim[\bpm]) + tzOffset) % 86400) / 3600;
		// 1 in the small hours, 0 in the afternoon.
		var night = ((hour - 3) * 2pi / 24).cos * 0.5 + 0.5;
		var seed = riddim[\scriptSeed] ? riddim[\seed];
		(
			// The Sparser dial also keeps more of the band out.
			d: (lerp.(0.68, 0.45, night) - (0.22 * (get.(\feel_sparse) ? 0)) + [0.08, -0.05, -0.15][version]
				+ ((noise.(seed, 1, bar) - 0.5) * 0.4) + get.(\cond_density) + leanSnap[\d]).clip(0, 1),
			w: (lerp.(0.4, 0.55, night) + [0, 0.08, 0.18][version]
				+ ((noise.(seed, 2, bar) - 0.5) * 0.4) + get.(\cond_wetness) + leanSnap[\w]).clip(0, 1),
			t: (0.4 + [0, 0.05, 0.12][version]
				+ ((noise.(seed, 3, bar) - 0.5) * 0.6) + get.(\cond_tension) + leanSnap[\t]).clip(0, 1),
			version: version
		);
	};

	// The step in a bar where a voice's main hit falls, for throws.
	hitStep = { |riddim, voice, bar|
		var pat = riddim[\patterns][voice], evs;
		if(pat.isNil or: { pat.isEmpty }) { nil } {
			evs = pat[bar % pat.size];
			if(evs.isEmpty) { nil } {
				// The loudest event; the first of them if there are several.
				evs.inject(evs[0], { |best, e| if(e[1] > best[1]) { e } { best } })[0];
			};
		};
	};

	makeScript = { |riddim, start|
		var out = List.new, rnd = rngMake.(((riddim[\scriptSeed] ? riddim[\seed]) * 7.0) + 101);
		var total = riddim[\bars] - (riddim[\airlock] ? 0);
		var washBars = 8.min(total div: 4), washStart = total - washBars;
		var dropEnd = 0, cool = (strike: 0, runaway: 0, smear: 0, sweep: 0);
		var chords = [\stab, \skank, \organ], drums = [\kick, \snare, \hat];
		// For choices added later: a generator of its own, so the older
		// gestures stay where they were.
		var rnd3 = rngMake.(((riddim[\scriptSeed] ? riddim[\seed]) * 13.0) + 707);
		// The bass is three strips: the body, its character, the second bass.
		var basses = [\bass, \growl, \mid];
		var bar0 = 0, pick;

		pick = { |list| list[(rnd.value * list.size).floor.asInteger.min(list.size - 1)] };

		// Arrive: the echo of the riddim before is still turning. Let it
		// down over the first bars.
		out.add((type: \arrive, name: \arrive, from: 0, to: stp.(4.min(washStart), 0)));

		while { bar0 < washStart } {
			var v = varsAt.(riddim, start, bar0);
			var phraseEnd = (bar0 + 4).min(washStart);

			// Arrangement: take part of the band away, and bring it back.
			// Never two drops without four full bars between, and never
			// full for too long.
			if((bar0 >= dropEnd) and: { bar0 > 0 }) {
				var fullBars = bar0 - dropEnd;
				var maxFull = 8 + (24 * v[\d]);
				var want = (fullBars >= 4) and: {
					(rnd.value < (0.2 + (0.5 * (1 - v[\d])))) or: { fullBars >= maxFull } };
				if(want) {
					var type = pick.([\bassdrop, \subout, \subout, \drumsonly, \bassroom, \chordsout, \chordsout, \drumsbass]);
					var len = pick.([2, 4, 4, 8]), from = bar0, who;
					if(len == 2) { from = bar0 + 2 };
					if(type == \bassroom) { len = len.max(4); from = bar0 };
					// Sub out: the fundamental goes and its character stays.
					// It is kept away a bar or two past the phrase, longer
					// than the ear expects.
					if(type == \subout) { from = bar0; len = pick.([5, 6, 6, 9, 10]) };
					who = switch(type,
						\bassdrop, { basses },
						\subout, { [\bass] },
						\drumsonly, { basses ++ chords },
						\bassroom, { drums ++ pick.([[], chords, [\organ]]) },
						\chordsout, { chords },
						\drumsbass, { chords ++ [\hat] }
					);
					dropEnd = (from + len).min(washStart);
					out.add((type: \mute, name: type, from: stp.(from, 0), to: stp.(dropEnd, 0), voices: who));
					// And it comes back alone and clean: its character
					// waits two bars more.
					if((type == \subout) and: { (dropEnd + 2) <= washStart }) {
						out.add((type: \mute, name: \clearsub, from: stp.(dropEnd, 0), to: stp.(dropEnd + 2, 0),
							voices: [\growl, \mid]));
					};
					// The payoff: mark the return.
					if((rnd.value < 0.45) and: { dropEnd < washStart }) {
						out.add((type: \strike, name: \strike, from: stp.(dropEnd, 0), to: stp.(dropEnd, 1)));
						cool[\strike] = dropEnd + 8;
					};
				};
			};

			// Throws: open a send for one hit.
			2.do {
				var toBass = rnd3.value < 0.14;
				if(rnd.value < (0.2 + (0.5 * v[\w]))) {
					var voice = pick.([\snare, \snare, \stab, \stab, \skank, \hat]);
					var bar = bar0 + (rnd.value * 4).floor.asInteger.min(3);
					var fx = pick.([\echo, \echo, \echo, \spring, \chamber]);
					var hit;
					// Now and then it is the bass's character that is
					// thrown: one note of it, from the downbeat.
					if(toBass) { voice = \growl };
					hit = if(toBass) { 0 } { hitStep.(riddim, voice, bar) };
					if(hit.notNil and: { bar < washStart }) {
						out.add((type: \throw, name: (voice ++ " to " ++ fx).asSymbol,
							key: (voice ++ ".throw_" ++ fx).asSymbol,
							from: stp.(bar, hit) - 1, to: stp.(bar, hit) + 2));
					};
				};
			};

			if((rnd.value < (0.05 + (0.2 * v[\t]))) and: { bar0 >= cool[\strike] }) {
				var bar = bar0 + pick.([0, 2]);
				out.add((type: \strike, name: \strike, from: stp.(bar, 0), to: stp.(bar, 1)));
				cool[\strike] = bar0 + 8;
			};

			// Runaway: feed the echo a hit, push it past unity for a bar or
			// two, and catch it on the next downbeat.
			if((rnd.value < (0.04 + (0.3 * v[\t] * v[\w]))) and: { bar0 >= cool[\runaway] }
					and: { (bar0 + 4) <= washStart }) {
				var len = pick.([1, 1, 2]), from = bar0 + 4 - len;
				out.add((type: \throw, name: \feed, key: 'snare.throw_echo', from: stp.(from, 0), to: stp.(from, 11)));
				out.add((type: \runaway, name: \runaway, from: stp.(from, 8), to: stp.(bar0 + 4, 0)));
				cool[\runaway] = bar0 + 24;
			};

			// Time smear: move the echo time while the loop is full.
			if((rnd.value < (0.04 + (0.14 * v[\w]))) and: { bar0 >= cool[\smear] }) {
				var bar = bar0 + pick.([1, 3]);
				if(bar < washStart) {
					out.add((type: \smear, name: \smear, from: stp.(bar, 0), to: stp.(bar + 1, 0),
						factor: pick.([2 / 3, 4 / 3, 0.5, 2 / 3])));
					cool[\smear] = bar0 + 16;
				};
			};

			// Sweep: the high-pass rides up the whole mix, then drops.
			if((rnd.value < (0.05 + (0.2 * v[\t]))) and: { bar0 >= cool[\sweep] }
					and: { (bar0 + 4) <= washStart }) {
				var len = pick.([2, 2, 4]);
				out.add((type: \sweep, name: \sweep, from: stp.(bar0 + 4 - len, 0), to: stp.(bar0 + 4, 0),
					top: 700 * (4 ** rnd.value)));
				cool[\sweep] = bar0 + 16;
			};

			bar0 = bar0 + 4;
		};

		// Outside sound: a slice of a microphone recording, or a spoken
		// line through the vocoder. These have a random generator of their
		// own, so the gestures above are the same with or without them.
		// What plays is whatever the engine holds at that moment; with
		// nothing held, nothing happens.
		{
			var rnd2 = rngMake.(((riddim[\scriptSeed] ? riddim[\seed]) * 11.0) + 303);
			var b = 0, coolMic = 4, coolNews = 8, a1, a2, a3, a4, a5;
			while { b < washStart } {
				var v = varsAt.(riddim, start, b);
				// Always the same number of draws a phrase.
				a1 = rnd2.value; a2 = rnd2.value; a3 = rnd2.value; a4 = rnd2.value; a5 = rnd2.value;
				if((a1 < (0.06 + (0.1 * v[\w]))) and: { b >= coolMic }) {
					var from = stp.(b + (a2 * 4).floor.asInteger.min(3), [0, 6, 8][(a3 * 3).floor.asInteger.min(2)]);
					out.add((type: \mic, name: \recording, from: from, to: from + 24, a: a2, b: a3));
					coolMic = b + 16;
				};
				if((a4 < (0.05 + (0.1 * v[\w]))) and: { b >= coolNews } and: { (b + 4) <= washStart }) {
					out.add((type: \news, name: \headline, from: stp.(b + 1, 0), to: stp.(b + 4, 0), a: a5));
					coolNews = b + 40;
				};
				b = b + 4;
			};
		}.value;

		// Wash out, then the airlock: the band is gone and the echo is left
		// turning until the next riddim comes in under it.
		out.add((type: \wash, name: \washout, from: stp.(washStart, 0), to: stp.(total, 0)));
		out.add((type: \airlock, name: \airlock, from: stp.(total, 0), to: stp.(riddim[\bars], 0)));
		out.asArray;
	};

	sendKeys = [
		// key, dry, wet (dB), by wetness
		['snare.send_echo', -40, -18], ['stab.send_echo', -34, -14], ['skank.send_spring', -40, -18],
		['organ.send_chamber', -40, -20], ['hat.send_spring', -50, -28], ['stab.send_chamber', -44, -24],
		['echo.send_spring', -46, -24], ['echo.send_chamber', -40, -20],
		['growl.send_chamber', -40, -22], ['mid.send_echo', -32, -16]
	];
	throwKeys = [\snare, \stab, \skank, \hat, \growl].collect { |v|
		[\echo, \spring, \chamber].collect { |f| (v ++ ".throw_" ++ f).asSymbol }
	}.flatten;

	// Every control the conductor plays, and what it should be at step n.
	desired = { |riddim, start, n|
		var out = IdentityDictionary.new, stepDur = 60 / riddim[\bpm] / 4;
		var v = varsAt.(riddim, start, n div: 16), active = List.new;
		lastVars = v;
		voices.do { |vc| out[(vc ++ ".mute").asSymbol] = 0 };
		throwKeys.do { |k| out[k] = 0 };
		sendKeys.do { |sk| out[sk[0]] = lerp.(sk[1], sk[2], v[\w]).round(1) };
		out['echo.fb'] = lerp.(0.42, 0.72, v[\w]).round(0.02);
		out['echo.runaway'] = 0;
		out['echo.time'] = stepDur * 3;
		out[\bus_sweep] = 20;
		out[\room_on] = 1;
		script.do { |g|
			if((n >= g[\from]) and: { n < g[\to] }) {
				var x = (n - g[\from]) / (g[\to] - g[\from]).max(1);
				// Outside sound is only named while there is some to play.
				if(([\mic, \news].includes(g[\type]) and: { ctx[\clipCount].(g[\type]) == 0 }).not) {
					active.add(g[\name]);
				};
				switch(g[\type],
					\mute, { g[\voices].do { |vc| out[(vc ++ ".mute").asSymbol] = 1 } },
					\throw, { out[g[\key]] = 1 },
					\runaway, { out['echo.runaway'] = 1 },
					\smear, { out['echo.time'] = stepDur * 3 * g[\factor] },
					\sweep, { out[\bus_sweep] = (60 * ((g[\top] / 60) ** x)).round(1) },
					\wash, {
						sendKeys.do { |sk| out[sk[0]] = lerp.(out[sk[0]], -8, x * 2).round(1) };
						out['echo.fb'] = lerp.(out['echo.fb'], 0.92, x * 2).round(0.02);
						if(x >= 0.5) { out['bass.mute'] = 1; out['growl.mute'] = 1; out['mid.mute'] = 1; out['kick.mute'] = 1 };
						if(x >= 0.75) {
							voices.do { |vc| out[(vc ++ ".mute").asSymbol] = 1 };
							out['echo.runaway'] = 1;
						};
					},
					\arrive, { out['echo.fb'] = lerp.(0.94, out['echo.fb'], x * x).round(0.02) },
					// The band is out and the echo carries what the wash
					// left, into the chamber and across the gap. It never
					// goes quiet.
					\airlock, {
						voices.do { |vc| out[(vc ++ ".mute").asSymbol] = 1 };
						out['echo.fb'] = 0.94;
						out['echo.send_chamber'] = -10;
						out['echo.send_spring'] = -18;
					}
				);
			};
		};
		lastActive = active.asArray;
		out;
	};

	ensure = { |riddim, start|
		var key = [riddim[\seed], riddim[\scriptSeed], riddim[\bars], start, get.(\cond_density), get.(\cond_wetness), get.(\cond_tension), get.(\lean_on),
			(get.(\feel_sparse) ? 0).round(0.05), riddim[\feel]];
		if(key != scriptKey) {
			// The lean is read here and held for the life of the script:
			// it changes by the hour, and a script should not be rewritten
			// under a riddim because the sun came out.
			leanSnap = if(get.(\lean_on) > 0.5) {
				(d: get.(\lean_density), w: get.(\lean_wetness), t: get.(\lean_tension))
			} { (d: 0, w: 0, t: 0) };
			script = makeScript.(riddim, start);
			scriptKey = key;
		};
	};

	isAuto = { get.(\cond_auto) > 0.5 };

	// Put the desk where the script says, `when` seconds from now.
	apply = { |want, when|
		want.keysValuesDo { |key, val|
			owned.add(key);
			if(overrides.includes(key).not and: { applied[key] != val }) {
				var e = epoch;
				applied[key] = val;
				// Not after Stop, or after the conductor is switched off.
				SystemClock.sched(when, { if((e == epoch) and: { overrides.includes(key).not }) { set.(key, val) }; nil });
			};
		};
	};

	hook = { |riddim, n, when|
		case
		{ n == \stop } {
			// Let go of everything momentary and bring the band back.
			applied.keysValuesDo { |key, val|
				if(key.asString.endsWith(".mute") or: { key.asString.contains("throw_") }
						or: { key == 'echo.runaway' }) { set.(key, 0) };
			};
			epoch = epoch + 1;
			set.(\bus_sweep, 20);
			set.(\room_on, 0);
			applied = IdentityDictionary.new;
			overrides = IdentitySet.new;
			lastActive = [];
		}
		{ n.isNil } { applied = IdentityDictionary.new }
		{ isAuto.() } {
			var start = seq.riddimStart, e = epoch;
			ensure.(riddim, start);
			apply.(desired.(riddim, start, n), when);
			script.do { |g|
				if(g[\from] == n) {
					switch(g[\type],
						\strike, { SystemClock.sched(when, { if(e == epoch) { ctx[\strike].value }; nil }) },
						\mic, { ctx[\micPlay].(g[\a], g[\b], when) },
						\news, {
							var chord = riddim[\chords][riddim[\chordBars][(n div: 16) % riddim[\chordBars].size]];
							ctx[\newsPlay].(g[\a], ctx[\chordHz].(chord, 55, 4), when);
						}
					);
				};
			};
		};
	};

	sendCond = {
		panelAddr.sendMsg('/sd/cond', if(isAuto.()) { 1 } { 0 }, overrides.size,
			lastVars[\d].asFloat, lastVars[\w].asFloat, lastVars[\t].asFloat, lastVars[\version],
			lastActive.collect(_.asString).join(", "));
	};

	(
		// For tests and rendering: the script of a riddim.
		scriptOf: { |self, riddim, start| makeScript.(riddim, start) },

		begin: {
			var regen = { scriptKey = nil };
			ctx[\deskAdd].(\cond_auto, 0, 1, 1, { applied = IdentityDictionary.new; epoch = epoch + 1 });
			ctx[\deskAdd].(\cond_density, -0.5, 0.5, 0, regen);
			ctx[\deskAdd].(\cond_wetness, -0.5, 0.5, 0, regen);
			ctx[\deskAdd].(\cond_tension, -0.5, 0.5, 0, regen);
			// Outside inputs (the panel sends these): small pushes on the
			// same three variables. Not saved, and zero until they arrive.
			[\lean_density, \lean_wetness, \lean_tension].do { |k|
				ctx[\deskAdd].(k, -0.25, 0.25, 0, { }, false);
			};

			// A control moved from the panel is the hand's until given
			// back. A throw or a runaway is given back when it is let go.
			ctx[\onManual] = { |key, val|
				// Only while the conductor is playing: with it off, the desk
				// is the hand's anyway, and nothing needs giving back.
				if(owned.includes(key) and: { seq.running } and: { isAuto.() }) {
					if((key.asString.contains("throw_") or: { key == 'echo.runaway' }) and: { val == 0 }) {
						overrides.remove(key);
						applied.removeAt(key);
					} {
						overrides.add(key);
					};
				};
			};
			// For the desk: what the conductor is playing now (not saved as
			// tuning), whether it holds a throw or a runaway open (not let
			// go when a phone leaves), and a reset of every dial.
			ctx[\condHeld] = {
				if(seq.running and: { isAuto.() }) { owned.asArray.reject { |k| overrides.includes(k) } } { [] };
			};
			ctx[\condHolds] = { |key|
				seq.running and: { isAuto.() } and: { overrides.includes(key).not } and: { applied[key] == 1 };
			};
			ctx[\onReset] = {
				overrides = IdentitySet.new;
				applied = IdentityDictionary.new;
			};
			ctx[\onDesk].('/sd/cond/giveback', {
				overrides = IdentitySet.new;
				applied = IdentityDictionary.new;
				sendCond.();
			});
			seq.addHook(hook);
			SystemClock.sched(0, { sendCond.(); 0.5 });

			if(ctx[\speakersLinked].not) {
				// /sd/dev/script: post the current riddim's script.
				ctx[\onDesk].('/sd/dev/script', {
					var pick = ctx[\schedule].(seq.now), r = pick[\riddim];
					var counts = IdentityDictionary.new;
					var sc = makeScript.(r, pick[\start]);
					sc.do { |g| counts[g[\name]] = (counts[g[\name]] ? 0) + 1 };
					"SCRIPT seed % bars % gestures %".format(r[\seed], r[\bars], sc.size).postln;
					counts.keys.asArray.sort.do { |k| "SCRIPT   % x %".format(counts[k], k).postln };
					sc.select { |g| g[\type] == \mute }.do { |g|
						"SCRIPT   bars %-% % %".format(g[\from] div: 16, g[\to] div: 16, g[\name], g[\voices]).postln;
					};
				});
			};
		}
	);
}
