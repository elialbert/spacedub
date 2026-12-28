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
	var sendKeys, throwKeys, isAuto, stp, hitStep, lerp, midHit;
	// Controls that are the hand's and that the conductor borrows for a
	// while (an effect's colour, a strip's high-pass): what each was when
	// it was taken, to put back when the conductor is done with it.
	var base = IdentityDictionary.new, lend, giveBack;
	// A control on its way back to the hand's value: the value, until the
	// moment it is set. Borrowing it again before then takes this, and not
	// whatever the desk still shows.
	var restoring = IdentityDictionary.new;
	// Where a control rests, without borrowing it.
	var baseOf = { |key| base[key] ? (restoring[key] ? get.(key)) };
	// The lean from outside, as it stood when the script was written.
	var leanSnap = (d: 0, w: 0, t: 0);
	// Builds and drops ("Builds and drops" in spec.md): the riddim the
	// script was written for, its breakdowns and the dub drops a build may
	// lead out of, and the builds asked for by hand ("Build & drop now").
	var scriptRiddim = nil, bdList = [], secList = [], subList = [], manualBuilds = [];
	var lifeEnd, buildAt, targetMute, noBuild, fxNames = [\echo, \spring, \chamber], floorVoices = [\kick, \bass, \growl, \mid];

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
		// `x_versions`: how far apart the riddim's three thirds are. At 0
		// they lean as they always did; at 1, two and a half times as far.
		var vx = 1 + (1.5 * (get.(\x_versions) ? 0));
		(
			night: night,
			// The Sparser dial also keeps more of the band out.
			d: (lerp.(0.68, 0.45, night) - (0.22 * (get.(\feel_sparse) ? 0)) + ([0.08, -0.05, -0.15][version] * vx)
				+ ((noise.(seed, 1, bar) - 0.5) * 0.4) + get.(\cond_density) + leanSnap[\d]).clip(0, 1),
			w: (lerp.(0.4, 0.55, night) + ([0, 0.08, 0.18][version] * vx)
				+ ((noise.(seed, 2, bar) - 0.5) * 0.4) + get.(\cond_wetness) + leanSnap[\w]).clip(0, 1),
			t: (0.4 + ([0, 0.05, 0.12][version] * vx)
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

	// The step in a bar where the second bass first plays, or nil when
	// the plan has none there.
	midHit = { |riddim, bar|
		var plan = riddim[\plan], blk, pat, evs;
		if(plan.isNil) { nil } {
			blk = plan[(bar div: 8).clip(0, plan.size - 1)];
			pat = if(blk[\mid] > 0) { riddim[\midPhrases][blk[\bass]] } { nil };
			evs = if(pat.isNil or: { pat.isEmpty }) { [] } { pat[bar % pat.size] };
			if(evs.isEmpty) { nil } { evs[0][0].asInteger };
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
		// The experiments (the panel's Experiments section). Each has
		// random numbers of its own, drawn whether or not its dial asks
		// for anything, so that at its default the script is what it was
		// and moving one dial leaves the others' choices alone.
		var sSeed = riddim[\scriptSeed] ? riddim[\seed];
		var rKick = rngMake.((sSeed * 17.0) + 911), rSweep = rngMake.((sSeed * 19.0) + 1213);
		var rRecede = rngMake.((sSeed * 23.0) + 1517), rCausal = rngMake.((sSeed * 29.0) + 1811);
		var xBass = get.(\x_bass_throw) ? 0.14, xKick = get.(\x_kick_throw) ? 0;
		var xSweep = get.(\x_strip_sweep) ? 0, xRecede = get.(\x_recede) ? 0;
		var xCausal = (get.(\x_causal) ? 0) > 0.5, xNews = (get.(\x_news_drops) ? 0) > 0.5;
		var coolStrip = 0, coolRecede = 0, ix = { |v, n| (v * n).floor.asInteger.min(n - 1) };
		// The second batch (the Lab's "New ideas"): the visitors' reveals
		// and the tape brake, collected apart and added at the end, so
		// nothing above sees them.
		var rVisit = rngMake.((sSeed * 31.0) + 2111), rBrake = rngMake.((sSeed * 37.0) + 2417), vis = List.new;
		var xMel = get.(\x_melodica) ? 0, xPerc = get.(\x_perc) ? 0, xSigh = get.(\x_sigh) ? 0, xSiren = get.(\x_siren) ? 0;
		var xBrake = get.(\x_brake) ? 0, xVer = get.(\x_versions) ? 0;
		var coolVis = (melodica: 0, perc: 0, sigh: 0);
		// The third batch: the horn, which answers the melodica (`x_horn`
		// is the odds that a hook gets its answer). One number a phrase.
		var rHorn = rngMake.((sSeed * 41.0) + 2713), xHorn = get.(\x_horn) ? 0;
		// The contemporary batch (see "Contemporary dub" in spec.md). The
		// cloud is frozen over some of the long drops: one number a drop.
		var rFreeze = rngMake.((sSeed * 43.0) + 3011), xFreeze = get.(\x_freeze) ? 0;
		// The drone, a sixth visitor: two numbers a phrase and one a drop.
		var rDrone = rngMake.((sSeed * 47.0) + 3313), xDrone = get.(\x_drone) ? 0, coolDrone = 0;
		// Crisp bass returns (`x_tight_drops`, also on in four-on-the-floor and dancehall):
		// quantize subout drops to 4 or 8 bars so bass always returns on the
		// phrase downbeat, with body + growl together (no 2-bar clearsub).
		var xTight = ((get.(\x_tight_drops) ? 0) > 0.5) or: { (get.(\x_four_floor) ? 0) > 0.5 } or: { (get.(\x_dancehall) ? 0) > 0.5 };
		// (The MC's fast cadence by itself, `x_mc_fast`: from half way the
		// lines come as close together as under the dembow.)
		var xDh = ((get.(\x_dancehall) ? 0) > 0.5) or: { (get.(\x_mc_fast) ? 0) >= 0.5 };
		// What is really played in a bar, as the sequencer will have it: a
		// throw is aimed at a note that sounds. The plan has voices
		// sitting blocks out, the bass plays its block's phrase and not
		// always the downbeat, and in triplet bars the bass and the hat
		// play a third and two thirds of the way through each beat.
		var xTrip = get.(\x_triplets) ? 0, nSeed0 = riddim[\seed] ? 0;
		var xHC = get.(\x_house_chords) ? 0, xBusy = get.(\x_riff_busy) ? 0;
		var riffIx = if((get.(\x_rave) ? 0) > 0.5) { 6 + (rngMake.((nSeed0 * 3.0) + (257 * 104729.0) + 31).value * 2).floor.asInteger.min(1) } {
			((xBusy * 4) + (rngMake.((nSeed0 * 3.0) + (257 * 104729.0) + 31).value * 2)).floor.asInteger.clip(0, 5) };
		var houseRiffs = ctx[\houseRiffs];
		var inTrip = { |bar| (xTrip > 0) and: { (xTrip >= 0.99)
			or: { rngMake.((nSeed0 * 3.0) + ((bar div: 4) * 7919.0) + (211 * 104729.0) + 31).value < (xTrip * 0.85) } } };
		var blockOf = { |bar| if(riddim[\plan].isNil) { nil } { riddim[\plan][(bar div: 8).clip(0, riddim[\plan].size - 1)] } };
		var sitting = { |voice, bar| var b = blockOf.(bar); b.notNil and: { b[\off].includes(voice) } };
		var bassHit = { |bar|
			if(inTrip.(bar)) { 1 } {
				var b = blockOf.(bar);
				var pat = if(b.notNil and: { riddim[\bassPhrases].notNil }) { riddim[\bassPhrases][b[\bass]] } { riddim[\patterns][\bass] };
				var evs = if(pat.isNil or: { pat.isEmpty }) { [] } { pat[bar % pat.size] };
				if(evs.isEmpty) { nil } { evs[0][0].asInteger };
			};
		};
		// (Under the break, `x_break`, the kick, the snare and the hat that
		// sound are the break's: the loudest of that voice in the bar, as
		// the sequencer's `breakBar` has it after the chop.)
		var xBreak = get.(\x_break) ? 0, brkDouble = (get.(\x_break_double) ? 0) > 0.5;
		var brkKind = ctx[\breakKind].(nSeed0, get.(\x_break_kind) ? 0), brkChop = get.(\x_break_chop) ? 0;
		var breakHit = { |voice, bar|
			var lo = switch(voice, \kick, { 0 }, \snare, { 1 }, { 3 }), hi = switch(voice, \kick, { 0 }, \snare, { 1 }, { 5 });
			var cycle = if(brkDouble) { bar } { bar div: 2 }, from = if(brkDouble) { 0 } { (bar % 2) * 16 };
			var to = if(brkDouble) { 32 } { from + 16 }, best = nil;
			ctx[\breakBar].(nSeed0, cycle, brkKind, xBreak, brkChop, 0).do { |e|
				if((e[1] >= lo) and: { e[1] <= hi } and: { e[0] >= from } and: { e[0] < to } and: { best.isNil or: { e[2] > best[2] } }) { best = e };
			};
			if(best.isNil) { nil } { if(brkDouble) { (best[0] / 2).floor.asInteger } { best[0].floor.asInteger % 16 } };
		};
		var realHit = { |voice, bar|
			if(sitting.(voice, bar)) { nil } {
				case
				{ (xBreak > 0) and: { [\kick, \snare, \hat].includes(voice) } } {
					if((riddim[\patterns][voice] ? []).notEmpty) { breakHit.(voice, bar) } { nil } }
				{ (voice == \hat) and: { inTrip.(bar) } and: { (riddim[\patterns][\hat] ? []).notEmpty } } { 1 }
				{ (voice == \stab) and: { xHC > 0 } and: { houseRiffs.notNil } } {
					var evs = houseRiffs[riffIx].select { |e| ((e[0] div: 16) == (bar % 2)) and: { e[2] >= (1 - xHC) } };
					if(evs.isEmpty) { nil } {
						(evs.inject(evs[0], { |best, e| if(e[2] > best[2]) { e } { best } })[0] % 16).asInteger;
					};
				}
				{ hitStep.(riddim, voice, bar) };
			};
		};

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
					// Normally kept away a bar or two past the phrase; with
					// crisp bass returns it lands squarely on a 4- or 8-bar downbeat.
					if(type == \subout) { from = bar0; len = pick.(if(xTight) { [4, 4, 4, 8, 8] } { [5, 6, 6, 9, 10] }) };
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
					// And it comes back alone and clean (skipped with crisp returns
					// so body and growl slam back together at full punch).
					if((type == \subout) and: { xTight.not } and: { (dropEnd + 2) <= washStart }) {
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
				var toBass = rnd3.value < xBass;
				var k1 = rKick.value, k2 = rKick.value;
				if(rnd.value < (0.2 + (0.5 * v[\w]))) {
					var voice = pick.([\snare, \snare, \stab, \stab, \skank, \hat]);
					var bar = bar0 + (rnd.value * 4).floor.asInteger.min(3);
					var fx = pick.([\echo, \echo, \echo, \spring, \chamber]);
					var hit;
					// Now and then it is the bass's character that is
					// thrown: one note of it, from the downbeat.
					if(toBass) { voice = \growl };
					// (A voice the plan has sitting the block out gives its
					// throw to the next of the four that is playing.)
					if(toBass.not and: { sitting.(voice, bar) } and: { hitStep.(riddim, voice, bar).notNil }) {
						var order = [\snare, \stab, \skank, \hat], i0 = order.indexOf(voice) ? 0;
						var v = (1..3).collect { |k| order[(i0 + k) % 4] }.detect { |x| realHit.(x, bar).notNil };
						if(v.notNil) { voice = v };
					};
					hit = if(toBass) { bassHit.(bar) } { realHit.(voice, bar) };
					// Or, by its own dial, the second bass where there is
					// one, or one hit of the kick with its bottom taken off
					// for that moment.
					if(k1 < xKick) {
						var m = midHit.(riddim, bar);
						if((k2 < 0.4) and: { m.notNil }) { voice = \mid; hit = m } {
							voice = \kick; hit = realHit.(\kick, bar);
						};
					};
					if(hit.notNil and: { bar < washStart }) {
						out.add((type: \throw, name: (voice ++ " to " ++ fx).asSymbol,
							key: (voice ++ ".throw_" ++ fx).asSymbol, voice: voice,
							from: stp.(bar, hit) - 1, to: stp.(bar, hit) + 2));
						// The strip's own high-pass, from a step before the
						// hit until the drum has rung out.
						if(voice == \kick) {
							out.add((type: \set, name: 'kick thinned', key: 'kick.hpf', val: 260,
								from: stp.(bar, hit) - 1, to: stp.(bar, hit) + 5));
						};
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

			// One voice's high-pass rides up by itself and drops back.
			{
				var z = 4.collect { rSweep.value };
				// (With `x_versions`, the middle third does more of this and the first less.)
				if((z[0] < (xSweep * 0.6 * [1 - (0.7 * xVer), 1 + xVer, 1][v[\version]])) and: { bar0 >= coolStrip } and: { (bar0 + 4) <= washStart }) {
					var voice = [\stab, \skank, \organ, \hat, \snare][ix.(z[1], 5)], len = [2, 4, 4][ix.(z[2], 3)];
					out.add((type: \stripsweep, name: (voice ++ " sweep").asSymbol, key: (voice ++ ".hpf").asSymbol,
						from: stp.(bar0 + 4 - len, 0), to: stp.(bar0 + 4, 0), top: 500 * (6 ** z[3])));
					coolStrip = bar0 + 8;
				};
			}.value;

			// Receding: some voices go back into the room. Their dry sound
			// comes down 8 to 14 dB and their sends come up, so what is
			// left of them is mostly their echo.
			{
				var z = 4.collect { rRecede.value };
				if((z[0] < (xRecede * 0.5 * [1 - (0.7 * xVer), 1 + xVer, 1][v[\version]])) and: { bar0 >= coolRecede } and: { bar0 > 0 }) {
					var who = [chords, [\stab], [\skank, \organ], [\snare], [\hat], chords ++ [\hat]][ix.(z[1], 6)];
					var len = [4, 8, 8][ix.(z[2], 3)], to = (bar0 + len).min(washStart);
					out.add((type: \recede, name: \recede, voices: who, depth: -8 - (z[3] * 6),
						from: stp.(bar0, 0), to: stp.(to, 0)));
					coolRecede = to + 4;
				};
			}.value;

			// Reveals: a visitor is let in for a few bars. Six numbers a
			// phrase, whatever the dials say. The melodica and the sigh
			// belong to the last third when the versions are pulled apart,
			// the hand drums to the middle.
			{
				var z = 6.collect { rVisit.value }, zh = rHorn.value, ver = v[\version];
				if((z[0] < (xMel * 0.35 * [1 - (0.8 * xVer), 1, 1 + xVer][ver])) and: { bar0 >= coolVis[\melodica] }
						and: { bar0 >= 4 } and: { (bar0 + 8) <= washStart }) {
					var len = [4, 8, 8][ix.(z[1], 3)];
					vis.add((type: \reveal, name: \melodica, voice: \melodica, a: z[1], from: stp.(bar0, 0), to: stp.(bar0 + len, 0)));
					// And the horn answers it, with the same number, so that
					// it answers the hook the melodica has.
					if(zh < xHorn) {
						vis.add((type: \reveal, name: \horn, voice: \horn, a: z[1], from: stp.(bar0, 0), to: stp.(bar0 + len, 0)));
					};
					coolVis[\melodica] = bar0 + len + 16;
				};
				if((z[2] < (xSigh * 0.3 * [1 - (0.8 * xVer), 1, 1 + xVer][ver])) and: { bar0 >= coolVis[\sigh] }
						and: { bar0 >= 4 } and: { (bar0 + 4) <= washStart }) {
					vis.add((type: \reveal, name: \sigh, voice: \sigh, a: z[3], from: stp.(bar0, 0), to: stp.(bar0 + 4, 0)));
					coolVis[\sigh] = bar0 + 16;
				};
				if((z[4] < (xPerc * 0.16 * [1 - (0.8 * xVer), 1 + xVer, 1][ver])) and: { bar0 >= coolVis[\perc] }
						and: { bar0 >= 8 } and: { (bar0 + 8) <= washStart }) {
					vis.add((type: \reveal, name: 'hand drums', voice: \perc, a: z[5], from: stp.(bar0, 0), to: stp.(bar0 + 8, 0)));
					coolVis[\perc] = bar0 + 24;
				};
			}.value;

			// The drone swells for eight bars: seldom in the riddim's first
			// third, most in its last, and more so with the versions
			// pulled apart.
			{
				var zd = 2.collect { rDrone.value };
				if((zd[0] < (xDrone * 0.15 * [0.4 - (0.3 * xVer), 0.7, 1.3 + xVer][v[\version]])) and: { bar0 >= coolDrone }
						and: { bar0 >= 8 } and: { (bar0 + 8) <= washStart }) {
					vis.add((type: \reveal, name: \drone, voice: \drone, a: zd[1], from: stp.(bar0, 0), to: stp.(bar0 + 8, 0)));
					coolDrone = bar0 + 32;
				};
			}.value;

			bar0 = bar0 + 4;
		};

		// And around the drops, three numbers of its own for each: the
		// hand drums come in where the drums have gone (a bass room), the
		// siren sounds through the last bar before the band comes back,
		// or the tape is braked there: the echo sinks in pitch over that
		// bar, with a hit thrown in for it to sink with, and springs back
		// on the downbeat.
		out.select { |g| (g[\type] == \mute) and: { g[\name] != \clearsub } }.do { |d|
			var z = 3.collect { rVisit.value }, zb = 2.collect { rBrake.value }, zf = rFreeze.value, zd = rDrone.value;
			var long = (d[\to] - d[\from]) >= 32, ret = d[\to] < stp.(washStart, 0);
			// The cloud stops listening for the length of a drop of four
			// bars or more that leaves a space (`x_freeze`): what it last
			// heard hangs there until the band is back.
			if((zf < (xFreeze * 0.65)) and: { (d[\to] - d[\from]) >= 64 } and: { ret }
					and: { [\subout, \bassroom, \chordsout].includes(d[\name]) }) {
				vis.add((type: \freeze, name: 'cloud freeze', from: d[\from], to: d[\to]));
			};
			// Or the drone fills the space a drop of four bars or more
			// leaves, for up to eight of them, where it is not there already.
			if((zd < (xDrone * 0.6)) and: { (d[\to] - d[\from]) >= 64 }
					and: { [\subout, \bassroom, \chordsout].includes(d[\name]) }
					and: { vis.every { |g| (g[\voice] != \drone) or: { g[\to] <= d[\from] } or: { g[\from] >= d[\to] } } }) {
				vis.add((type: \reveal, name: \drone, voice: \drone, a: zd, from: d[\from], to: (d[\from] + 128).min(d[\to])));
			};
			if((d[\name] == \bassroom) and: { z[0] < xPerc } and: { long }) {
				vis.add((type: \reveal, name: 'hand drums', voice: \perc, a: z[1], from: d[\from], to: d[\to]));
			};
			if((z[2] < (xSiren * 0.3)) and: { long } and: { ret }) {
				vis.add((type: \reveal, name: \siren, voice: \siren, a: z[1], from: d[\to] - 16, to: d[\to]));
			};
			if((zb[0] < (xBrake * 0.6)) and: { long } and: { ret }) {
				var ok = [\snare, \stab, \skank, \hat].detect { |vc| d[\voices].includes(vc).not };
				if(ok.notNil) {
					vis.add((type: \throw, name: 'brake feed', key: (ok ++ ".throw_echo").asSymbol, voice: ok,
						from: d[\to] - 20, to: d[\to] - 12));
				};
				vis.add((type: \brake, name: 'tape brake', from: d[\to] - 16, to: d[\to], bend: 1 + zb[1]));
			};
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

		// Headlines in the drops: a line that would have been spoken over
		// the chords waits for, or comes early to, the nearest stretch
		// with the chords out, when there is one within 24 bars.
		if(xNews) {
			var rooms = out.select { |g| (g[\type] == \mute) and: { [\chordsout, \bassroom, \drumsbass, \drumsonly].includes(g[\name]) } };
			var used = IdentitySet.new;
			out.do { |g|
				if(g[\type] == \news) {
					var near = rooms.select { |d| used.includes(d).not and: { (d[\from] - g[\from]).abs <= 384 } };
					if(near.notEmpty) {
						var d = near.inject(near[0], { |best, x|
							if((x[\from] - g[\from]).abs < (best[\from] - g[\from]).abs) { x } { best } });
						used.add(d);
						g[\from] = d[\from];
						g[\to] = (d[\from] + 48).min(stp.(washStart, 0));
						g[\placed] = true;
					};
				};
			};
		};

		// Gestures that cause each other.
		if(xCausal) {
			var drops = out.select { |g| (g[\type] == \mute) and: { g[\name] != \clearsub } };
			var landed = IdentitySet.new, more = List.new, last = stp.(washStart, 0);
			var cutAt = { |voice, n| drops.detect { |d| d[\voices].includes(voice) and: { n >= d[\from] } and: { n < d[\to] } } };
			// A voice that a drop has out is not thrown: nothing would be
			// sent, and the panel would name a throw nobody heard.
			// (And a kick that is not thrown is not thinned either.)
			// (`reject` on a List answers an Array with no room to grow, and
			// adding to a full Array without keeping the answer adds nothing:
			// everything added below this line was once lost wherever the
			// script was long, the wash and the airlock among it. So: a List
			// again.)
			out = out.reject { |g|
				((g[\type] == \throw) and: { g[\name] != \feed } and: { cutAt.(g[\voice], g[\from] + 1).notNil })
				or: { (g[\name] == 'kick thinned') and: { cutAt.(\kick, g[\from] + 1).notNil } } }.asList;
			// A sweep or a runaway that ends within eight bars of the end
			// of a drop moves to end on it: the band comes back as the
			// sweep lets go, or out of the runaway.
			out.do { |g, i|
				if([\sweep, \runaway].includes(g[\type])) {
					var near = drops.select { |d| landed.includes(d).not and: { d[\to] < last }
						and: { (d[\to] - g[\to]).abs <= 128 } and: { (g[\from] + (d[\to] - g[\to])) >= 32 } };
					if(near.notEmpty) {
						var d = near.inject(near[0], { |best, x|
							if((x[\to] - g[\to]).abs < (best[\to] - g[\to]).abs) { x } { best } });
						var shift = d[\to] - g[\to], feed = if(i > 0) { out[i - 1] } { nil };
						landed.add(d);
						g[\from] = g[\from] + shift; g[\to] = d[\to];
						g[\name] = (g[\type] ++ " into the return").asSymbol;
						if((g[\type] == \runaway) and: { feed.notNil } and: { feed[\name] == \feed }) {
							// The hit that feeds it comes from a voice the
							// drop has left playing.
							// One that has a hit in that bar, and that the plan
							// has not sitting the block out.
							var fb = (feed[\from] + shift) div: 16;
							var sitting = if(riddim[\plan].notNil) { riddim[\plan][(fb div: 8).clip(0, riddim[\plan].size - 1)][\off] } { [] };
							// (And the hit falls while the feed is open: its
							// first eleven steps.)
							var early = { |vc| var p = riddim[\patterns][vc];
								p.notNil and: { p.notEmpty } and: { p[fb % p.size].any { |e| e[0] < 11 } } };
							var ok = [\snare, \stab, \skank, \hat].detect { |vc| d[\voices].includes(vc).not
								and: { sitting.includes(vc).not } and: { early.(vc) } };
							feed[\from] = feed[\from] + shift; feed[\to] = feed[\to] + shift;
							if(ok.notNil) { feed[\key] = (ok ++ ".throw_echo").asSymbol };
						};
					};
				};
			};
			// A drop that nothing lands on gets, about one time in three,
			// a sweep over its last two bars.
			drops.do { |d|
				var c1 = rCausal.value, c2 = rCausal.value;
				if(landed.includes(d).not and: { c1 < 0.35 } and: { d[\to] < last } and: { d[\to] >= 48 }) {
					more.add((type: \sweep, name: 'sweep into the return', from: d[\to] - 32, to: d[\to], top: 700 * (4 ** c2)));
				};
			};
			// Ghost throws: about one throw in three is heard in the
			// effect alone, its dry hit taken out.
			out.do { |g|
				if((g[\type] == \throw) and: { g[\name] != \feed }) {
					if((rCausal.value < 0.35) and: { [\snare, \stab, \skank, \hat].includes(g[\voice]) }) {
						more.add((type: \ghost, name: (g[\voice] ++ " ghost").asSymbol, voice: g[\voice],
							from: g[\from], to: g[\to] + 2));
					};
				};
			};
			out.addAll(more);
		};

		// Rolls into the echo (`x_stutter`): the sequencer plays a roll of
		// snare hits into the turn of some fourth bars (see playStep, which
		// asks the same numbers); about half of them are thrown. With
		// `x_causal` on, a roll on a muted snare is not thrown.
		{
			var xStut = get.(\x_stutter) ? 0, nSeed = riddim[\seed] ? 0, b = 3;
			var snareCut = { |step| xCausal and: {
				out.any { |g| (g[\type] == \mute) and: { g[\name] != \clearsub } and: { g[\voices].includes(\snare) }
					and: { step >= g[\from] } and: { step < g[\to] } }
			} };
			while { b < washStart } {
				var hs = ctx[\rngMake].((nSeed * 3.0) + (b * 7919.0) + (163 * 104729.0) + 31).value;
				if((xStut > 0) and: { hs < (xStut * 0.45) } and: { ((hs * 61.7) % 1) < 0.5 }) {
					var from = stp.(b, if(((hs * 37.3) % 1) < 0.5) { 12 } { 14 });
					if(snareCut.(from).not) {
						vis.add((type: \throw, name: 'roll to echo', key: 'snare.throw_echo', voice: \snare,
							from: from, to: stp.(b + 1, 1)));
					};
				};
				b = b + 4;
			};
		}.value;

		// Catch and hold (`x_aux_catch`): the engineer's hand on the desk
		// before the band comes back. For the last two or four bars of a
		// drop of four bars or more, or for two bars in the riddim's middle
		// third where the tension is up, the spring is sent to the echo and
		// the echo to the spring and the feedback pushed (see `desired`),
		// and on the downbeat it is cut. Never within 32 bars of another,
		// and never over a runaway or a tape brake.
		{
			var rCatch = rngMake.((sSeed * 53.0) + 3617), xCatch = get.(\x_aux_catch) ? 0, got = List.new, b = 0;
			var busy = { |a, z| (out.asArray ++ vis.asArray).any { |g| [\runaway, \brake].includes(g[\type]) and: { g[\from] < z } and: { g[\to] > a } } };
			var far = { |a| got.every { |g| (g[\from] - a).abs >= 512 } };
			var put = { |a, z|
				var g = (type: \auxcatch, name: 'aux catch', from: a, to: z);
				got.add(g); vis.add(g);
				vis.add((type: \catchcut, name: 'catch cut', from: z, to: z + 3));
			};
			out.select { |g| (g[\type] == \mute) and: { g[\name] != \clearsub } }.do { |d|
				var zc = 2.collect { rCatch.value }, a = (d[\to] - ([2, 2, 4][ix.(zc[1], 3)] * 16)).max(d[\from]);
				if((zc[0] < (xCatch * 0.6)) and: { (d[\to] - d[\from]) >= 64 } and: { d[\to] < stp.(washStart, 0) }
						and: { far.(a) } and: { busy.(a, d[\to]).not }) { put.(a, d[\to]) };
			};
			while { b < washStart } {
				var v = varsAt.(riddim, start, b), zp = 2.collect { rCatch.value }, a = stp.(b + 2, 0), z = stp.(b + 4, 0);
				if((v[\version] == 1) and: { zp[0] < (xCatch * 0.25 * v[\t]) } and: { b >= 8 } and: { (b + 4) <= washStart }
						and: { far.(a) } and: { busy.(a, z).not }) { put.(a, z) };
				b = b + 4;
			};
		}.value;

		// MC mode (`x_mc`): vocoded headlines ride the riddim like a sound-system
		// MC, with call-and-response double chops and dub echo throws on the tail.
		// In dancehall mode the MC rides even tighter and faster.
		// Uses its own generator so at 0 nothing moves.
		{
			var rMc = rngMake.((sSeed * 59.0) + 3917), xMc = get.(\x_mc) ? 0, b = 0, coolMc = 0;
			var gap = if(xDh) { (12 - (10 * xMc)).round.asInteger.max(2) } { (20 - (16 * xMc)).round.asInteger.max(4) };
			var odds = if(xDh) { (xMc * 0.92).min(0.95) } { xMc * 0.72 };
			while { b < washStart } {
				var zm = 4.collect { rMc.value };
				if((xMc > 0) and: { zm[0] < odds } and: { b >= coolMc } and: { (b + 4) <= washStart }) {
					var b0 = b + [0, 0, 1, 2][ix.(zm[1], 4)], st = [0, 0, 4, 8][ix.((zm[1] * 13.7) % 1, 4)];
					var from = stp.(b0, st), to = (from + if(xDh) { 24 } { 36 }).min(stp.(washStart, 0));
					var clash = out.any { |g| (g[\type] == \news) and: { g[\from] < stp.(b + 4, 0) } and: { g[\to] > stp.(b, 0) } };
					if(clash.not) {
						vis.add((type: \news, name: \mc, from: from, to: to, a: zm[2], b: zm[3]));
						if((xMc > 0.4) and: { ((zm[3] * 11.3) % 1) < (xMc * if(xDh) { 0.65 } { 0.45 }) } and: { (from + 56) <= stp.(washStart, 0) }) {
							var off2 = if(xDh) { 20 } { 32 };
							vis.add((type: \news, name: \mc, from: from + off2, to: (from + off2 + 24).min(stp.(washStart, 0)),
								a: (zm[2] + 0.37) % 1, b: (zm[3] * 7.13) % 1));
						};
						if((xMc > 0.25) and: { ((zm[2] * 17.9) % 1) < 0.45 }) {
							vis.add((type: \throw, name: 'mc to echo', key: 'news.throw_echo', voice: \news,
								from: (to - 10).max(from), to: (to + 4).min(stp.(washStart, 0))));
						};
						coolMc = b + gap;
					};
				};
				b = b + 4;
			};
		}.value;

		// More recordings (`x_mic_more`): weaves slices of Eli's voice into the
		// groove much more often, with occasional echo or spring throws.
		{
			var rMic = rngMake.((sSeed * 61.0) + 4219), xMm = get.(\x_mic_more) ? 0, b = 0, coolMm = 0;
			var gap = (16 - (12 * xMm)).round.asInteger.max(4);
			while { b < washStart } {
				var z = 4.collect { rMic.value };
				if((xMm > 0) and: { z[0] < (xMm * 0.68) } and: { b >= coolMm } and: { (b + 2) <= washStart }) {
					var from = stp.(b + ix.(z[1], 4), [0, 4, 6, 8, 12][ix.((z[1] * 17.3) % 1, 5)]);
					var to = (from + 24).min(stp.(washStart, 0));
					var clash = out.any { |g| (g[\type] == \mic) and: { g[\from] < stp.(b + 4, 0) } and: { g[\to] > stp.(b, 0) } };
					if(clash.not and: { from < stp.(washStart, 0) }) {
						vis.add((type: \mic, name: \recording, from: from, to: to, a: z[2], b: z[3]));
						if(z[3] < 0.4) {
							var fx = if(((z[2] * 13.1) % 1) < 0.7) { \echo } { \spring };
							vis.add((type: \throw, name: ("mic to " ++ fx).asSymbol, key: ("mic.throw_" ++ fx).asSymbol, voice: \mic,
								from: from, to: (from + 12).min(stp.(washStart, 0))));
						};
						coolMm = b + gap;
					};
				};
				b = b + 4;
			};
		}.value;

		out.addAll(vis);

		// Breakdowns (`x_breakdown`): the floor goes (the kick, the bass, its
		// character and the second bass) for four to sixteen bars while the
		// chords and the visitors stay, and the band comes back on a
		// sixteen-bar line into sixteen bars at full (the peak). A pass of
		// its own at the end, with a generator of its own: at 0 nothing is
		// drawn and the script is what it was. Three numbers for every
		// sixteen-bar line, and two more after them. A breakdown has the
		// script to itself from four bars before it to the end of its
		// peak: every drop, strike, sweep, runaway, brake, freeze, catch,
		// smear and receding that falls there is taken out.
		{
			var xBd = get.(\x_breakdown) ? 0;
			if(xBd > 0) {
				var rDrop = rngMake.((sSeed * 67.0) + 4519);
				var minGroove = ((48 - (32 * xBd)) / 16).round.asInteger.max(1) * 16, odds = 0.25 + (0.65 * xBd);
				var lens = if(xBd < 0.35) { [4, 8] } { if(xBd <= 0.75) { [8, 8, 12, 16] } { [8, 12, 16, 16] } };
				var bds = List.new, last = 0, b = 16, zl, zf;
				var theirs = [\mute, \strike, \sweep, \runaway, \brake, \freeze, \auxcatch, \catchcut, \smear, \recede];
				var put = { |bar, len, z|
					var build = if(xBd < 0.35) { len.min(4) } { if(len >= 12) { 8 } { 4 } };
					bds.add((bar: bar, len: len, build: build, flavor: if(z < 0.5) { 0 } { if(z < 0.85) { 1 } { 2 } }));
				};
				while { (b + 16) <= washStart } {
					var z = 3.collect { rDrop.value }, len = lens[ix.(z[1], lens.size)].min(b - 8);
					if((z[0] < odds) and: { (b - len - last) >= minGroove }) { put.(b, len, z[2]); last = b };
					b = b + 16;
				};
				// A riddim of 64 bars or more has one at least, from 40% up.
				zl = rDrop.value; zf = rDrop.value;
				if(bds.isEmpty and: { xBd >= 0.4 } and: { total >= 64 }) {
					b = ((washStart * 0.55) / 16).floor.asInteger * 16;
					if(b >= 16) { put.(b, lens[ix.(zl, lens.size)].min(b - 8), zf) };
				};
				bds.do { |d|
					var from = stp.(d[\bar] - d[\len], 0), to = stp.(d[\bar], 0);
					// (`reject` answers an Array: a List again, as above.)
					out = out.reject { |g| (theirs.includes(g[\type]) or: { [\feed, 'brake feed'].includes(g[\name]) })
						and: { g[\from] < (to + 256) } and: { g[\to] > (from - 64) } }.asList;
					// Flavour 0 leaves the hats, 1 takes them too, 2 takes
					// the snare as well until the build begins.
					out.add((type: \breakdown, name: \breakdown, from: from, to: to, buildFrom: to - (d[\build] * 16),
						flavor: d[\flavor], voices: floorVoices ++ [[], [\hat], [\hat, \snare]][d[\flavor]]));
					out.add((type: \peak, name: 'drop peak', from: to, to: (to + 256).min(stp.(washStart, 0))));
					// The outside voices. No recording or spoken line falls in
					// the last two bars before the drop: those are the roll's
					// and the riser's (the breath may still have its one voice).
					out = out.reject { |g| [\mic, \news].includes(g[\type]) and: { g[\from] < to } and: { g[\to] > (to - 32) } }.asList;
					// And with "Headlines wait for a drop" on, a breakdown is a
					// place they wait for: the nearest spoken line within 24
					// bars is moved to its first bar, over the floating chords.
					if(xNews) {
						var near = out.select { |g| (g[\type] == \news) and: { g[\inBreak] != true } and: { (g[\from] - from).abs <= 384 } };
						if(near.notEmpty) {
							var g = near.inject(near[0], { |best, x| if((x[\from] - from).abs < (best[\from] - from).abs) { x } { best } });
							g[\from] = from + 8;
							g[\to] = (from + 56).min(to - 32);
							g[\inBreak] = true;
						};
					};
				};
			};
		}.value;

		// Wash out, then the airlock: the band is gone and the echo is left
		// turning until the next riddim comes in under it.
		out.add((type: \wash, name: \washout, from: stp.(washStart, 0), to: stp.(total, 0)));
		out.add((type: \airlock, name: \airlock, from: stp.(total, 0), to: stp.(riddim[\bars], 0)));
		out.asArray;
	};

	// Where a riddim's wash begins, in sixteenths: nothing of a build
	// happens from there on.
	lifeEnd = { |riddim|
		var total = riddim[\bars] - (riddim[\airlock] ? 0);
		(total - 8.min(total div: 4)) * 16;
	};
	noBuild = (active: false, xd: 0, inThrow: false, throwSpring: false, inBreak: false, inBuild: false, inGap: false, inPeak: false, breakProg: 0, buildProg: 0,
		buildBars: 4, buildStep: 0, gapSteps: 0, gapStep: 0, cueKind: 0, dropNow: false, riserStart: 0, isFloor: false,
		manual: false, voices: [], flavor: 0, sinceDrop: 0, hb: 0, xs: 0, xf: 0, xp: 0, xg: 0, xi: 0);
	// Where step n stands in a build, for the conductor and the sequencer
	// both. It is a function of the script, the builds asked for by hand,
	// the dials and the step, and of nothing remembered: joining in the
	// middle of a build lands on the same roll, the same filter and the
	// same breath.
	//
	// A build leads out of a target: a build asked for by hand, a
	// breakdown of the script, or (with any of the five build dials up) a
	// dub drop of four bars or more that took the bass or the drums away
	// (`bassdrop`, `bassroom`, `drumsonly`), its last four bars. A target
	// is [from, to): the band is back on `to`. Inside it the build is
	// [buildFrom, to) and the breath the last `gapSteps` of that; after
	// it the peak runs to `peakTo`.
	//
	// Each target has one number of its own, `hb`, from the step of its
	// return, and the choices that go together are made out of that one
	// (see "Known gotchas" in STATE.md).
	buildAt = { |riddim, n|
		var raw = [\x_snare_build, \x_build_filter, \x_pitch_riser, \x_drop_gap, \x_drop_impact].collect { |k| get.(k) ? 0 };
		var any = raw.any { |x| x > 0 }, auto = isAuto.(), life, cands, t, tDrop;
		// The dub hand (`x_dub_build`): from half way up, the return of
		// the sub alone (`subout`) is a target too.
		var xd = get.(\x_dub_build) ? 0;
		if(riddim.isNil or: { manualBuilds.isEmpty and: { auto.not or: { bdList.isEmpty and: { any.not } } } }) { noBuild } {
			life = lifeEnd.(riddim);
			cands = List.new;
			if(n < life) {
				manualBuilds.do { |m|
					cands.add((from: m[\from], to: m[\to], buildFrom: m[\from], peakTo: (m[\to] + 128).min(life), isFloor: true,
						manual: true, demo: m[\demo], voices: floorVoices, flavor: 0));
				};
				if(auto) {
					bdList.do { |g|
						cands.add((from: g[\from], to: g[\to], buildFrom: g[\buildFrom], peakTo: (g[\to] + 256).min(life), isFloor: true,
							manual: false, demo: false, voices: g[\voices], flavor: g[\flavor]));
					};
					if(any) {
						(if(xd >= 0.5) { subList } { secList }).do { |g|
							// (Not within sixteen bars of a breakdown.)
							if((g[\to] < life) and: { bdList.every { |b| (g[\to] <= (b[\from] - 256)) or: { g[\from] >= (b[\to] + 256) } } }) {
								cands.add((from: g[\from], to: g[\to], buildFrom: g[\to] - 64,
									peakTo: if(raw[4] > 0) { (g[\to] + 128).min(life) } { g[\to] }, isFloor: false,
									manual: false, demo: false, voices: [], flavor: 0));
							};
						};
					};
				};
			};
			t = cands.detect { |c| (n >= c[\from]) and: { n < c[\to] } };
			if(t.isNil) { t = cands.detect { |c| (n >= c[\to]) and: { n < c[\peakTo] } } };
			tDrop = cands.detect { |c| c[\to] == n };
			if(t.isNil and: { tDrop.isNil }) { noBuild } {
				var c = t ? tDrop, demo = c[\demo];
				// A build asked for by hand with every build dial at rest
				// is a build all the same: these are what it plays.
				var xs = if(demo) { 0.6 } { raw[0] }, xf = if(demo) { 0.6 } { raw[1] }, xg = if(demo) { 0.5 } { raw[3] };
				var xi = if(demo and: { raw[4] <= 0 }) { 0.6 } { raw[4] };
				var hb = rngMake.(((riddim[\scriptSeed] ? riddim[\seed]) * 71.0) + 4817 + (c[\to] * 7919.0)).value;
				var lenBars = (c[\to] - c[\from]) div: 16, buildBars = (c[\to] - c[\buildFrom]) div: 16;
				// The breath: half a beat, a beat, or at the top of the dial
				// two beats before the return of a long one.
				var gap = case { xg <= 0 } { 0 } { xg < 0.35 } { 2 } { xg < 0.75 } { 4 }
					{ if((lenBars >= 8) and: { ((hb * 61.7) % 1) < 0.6 }) { 8 } { 4 } };
				var inBreak = t.notNil and: { n >= c[\from] } and: { n < c[\to] };
				var inGap = inBreak and: { n >= (c[\to] - gap) };
				// The dub hand's throw: on a share of the targets, the
				// last beat before the breath goes into the echo.
				var inThrow = inBreak and: { xd > 0 } and: { ((hb * 29.3) % 1) < xd } and: { n >= (c[\to] - gap - 4) } and: { n < (c[\to] - gap) };
				var cue = 0;
				// One sound alone in the breath, of those the dials have
				// playing: 1 a vocal chop, 2 a clap, 3 a chord, 4 a spoken
				// line or a recording.
				if((gap >= 4) and: { ((hb * 37.3) % 1) < (0.25 + (0.65 * xg)) }) {
					var kinds = List.new;
					if((get.(\x_vox) ? 0) > 0.1) { kinds.add(1) };
					if((get.(\x_clap) ? 0) > 0.3) { kinds.add(2) };
					if(((get.(\x_piano) ? 0) > 0.3) or: { (get.(\x_house_chords) ? 0) > 0.3 }) { kinds.add(3) };
					if((((get.(\x_mc) ? 0) > 0.3) and: { ctx[\clipCount].(\news) > 0 })
						or: { ((get.(\x_mic_more) ? 0) > 0.3) and: { ctx[\clipCount].(\mic) > 0 } }) { kinds.add(4) };
					if(kinds.notEmpty) { cue = kinds[(((hb * 113.9) % 1) * kinds.size).floor.asInteger.min(kinds.size - 1)] };
				};
				(active: true, inBreak: inBreak, inGap: inGap,
					inBuild: (inBreak and: { n >= c[\buildFrom] } and: { inGap.not }),
					inPeak: (t.notNil and: { inBreak.not }),
					breakProg: if(inBreak) { (n - c[\from]) / (c[\to] - c[\from]) } { 0 },
					buildProg: if(inBreak and: { n >= c[\buildFrom] }) { (n - c[\buildFrom]) / (c[\to] - c[\buildFrom]) } { 0 },
					buildBars: buildBars, buildStep: (n - c[\buildFrom]).max(0), gapSteps: gap, gapStep: (n - (c[\to] - gap)).max(0),
					cueKind: cue, cueStrip: [nil, \melodica, \snare, \stab, nil][cue], dropNow: tDrop.notNil,
					riserStart: if(inBreak and: { n == c[\buildFrom] }) { buildBars } { 0 },
					isFloor: c[\isFloor], manual: c[\manual], voices: c[\voices], flavor: c[\flavor], sinceDrop: n - c[\to],
					hb: hb, xs: xs, xf: xf, xp: raw[2], xg: xg, xi: xi,
					xd: xd, inThrow: inThrow, throwSpring: (((hb * 91.7) % 1) < 0.3));
			};
		};
	};
	// What a build says of a strip's cut at this step: true, false, or
	// nil where it has nothing to say and the script decides. In the
	// breath everything is cut but the strip of the one sound in it. In
	// the build the snare is open, for the roll. And a breakdown or a
	// build asked for by hand has the whole band to itself: its floor is
	// cut and nothing else is.
	targetMute = { |bi, vc|
		case
		{ bi[\inGap] } { vc != bi[\cueStrip] }
		{ bi[\inBuild] and: { vc == \snare } and: { (bi[\xs] > 0) or: { bi[\isFloor] } } } { false }
		{ bi[\inBreak] and: { bi[\isFloor] } } { bi[\voices].includes(vc) }
		// (And the eight bars after a drop asked for by hand are at full:
		// a dub drop of the script's that falls there is not played.)
		{ bi[\inPeak] and: { bi[\manual] } } { false }
		{ nil };
	};

	sendKeys = [
		// key, dry, wet (dB), by wetness
		['snare.send_echo', -40, -18], ['stab.send_echo', -34, -14], ['skank.send_spring', -40, -18],
		['organ.send_chamber', -40, -20], ['hat.send_spring', -50, -28], ['stab.send_chamber', -44, -24],
		['echo.send_spring', -46, -24], ['echo.send_chamber', -40, -20],
		['growl.send_chamber', -40, -22], ['mid.send_echo', -32, -16]
	];
	throwKeys = ([\snare, \stab, \skank, \hat, \growl, \kick, \mid].collect { |v|
		[\echo, \spring, \chamber].collect { |f| (v ++ ".throw_" ++ f).asSymbol }
	}.flatten) ++ ['news.throw_echo', 'mic.throw_echo', 'mic.throw_spring'];

	// Every control the conductor plays, and what it should be at step n.
	desired = { |riddim, start, n|
		var out = IdentityDictionary.new, stepDur = 60 / riddim[\bpm] / 4;
		var v = varsAt.(riddim, start, n div: 16), active = List.new;
		var colour = get.(\x_fx_colour) ? 0;
		lastVars = v;
		voices.do { |vc| out[(vc ++ ".mute").asSymbol] = 0; out[(vc ++ ".ride").asSymbol] = 0 };
		// The effects' returns are choked in the breath before a drop (below).
		fxNames.do { |f| out[(f ++ ".ride").asSymbol] = 0 };
		// The effects' colour (`x_fx_colour`): darker at night, brighter
		// with tension, each with a slow wander of its own, around
		// wherever the hand left them. At 0 they are the hand's alone.
		if(colour > 0) {
			var seed = riddim[\scriptSeed] ? riddim[\seed], bar = n div: 16;
			var bright = ((v[\t] - 0.5) * 1.6) - ((v[\night] - 0.5) * 1.0) + ((noise.(seed, 5, bar) - 0.5) * 0.8);
			out['echo.hi'] = (lend.('echo.hi') * (2 ** (colour * bright))).clip(500, 8000).round(50);
			out['echo.lo'] = (lend.('echo.lo') * (2 ** (colour * (noise.(seed, 6, bar) - 0.5) * 2))).clip(40, 1000).round(10);
			out['echo.wow'] = (lend.('echo.wow') + (colour * (v[\w] - 0.45) * 1.2)).clip(0, 1).round(0.02);
			out['echo.flutter'] = (lend.('echo.flutter') + (colour * (v[\t] - 0.45) * 1.2)).clip(0, 1).round(0.02);
			out['spring.decay'] = (lend.('spring.decay')
				* (2 ** (colour * (((v[\night] - 0.5) * 1.2) + (noise.(seed, 7, bar) - 0.5))))).clip(0.3, 8).round(0.1);
			out['chamber.lpf'] = (lend.('chamber.lpf') * (2 ** (colour * bright * 0.8))).clip(500, 10000).round(50);
			// And the echo's shifter, where a hand has it on: up to 30%
			// either way.
			if(baseOf.('echo.shift_hz').abs >= 0.5) {
				out['echo.shift_hz'] = (lend.('echo.shift_hz') * (1 + (colour * 0.6 * (noise.(seed, 8, bar) - 0.5)))).clip(-40, 40).round(0.1);
			};
		};
		// With the versions pulled apart, the last third is in a longer room.
		if(((get.(\x_versions) ? 0) > 0) and: { v[\version] == 2 }) {
			out['chamber.time'] = (lend.('chamber.time') * (1 + (0.8 * get.(\x_versions)))).clip(0.5, 20).round(0.1);
		};
		throwKeys.do { |k| out[k] = 0 };
		sendKeys.do { |sk| out[sk[0]] = lerp.(sk[1], sk[2], v[\w]).round(1) };
		out['echo.fb'] = lerp.(0.42, 0.72, v[\w]).round(0.02);
		out['echo.runaway'] = 0;
		out['cloud.freeze'] = 0;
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
					\runaway, {
						out['echo.runaway'] = 1;
						// With the colour on, a runaway opens up as it goes.
						if(colour > 0) { out['echo.hi'] = (out['echo.hi'] * (2 ** (colour * 0.8 * x))).clip(500, 8000).round(50) };
					},
					\set, { lend.(g[\key]); out[g[\key]] = g[\val] },
					\stripsweep, {
						var b = lend.(g[\key]).max(40);
						out[g[\key]] = (b * ((g[\top].max(b) / b) ** x)).round(1);
					},
					\recede, {
						var env = (x * 4).min((1 - x) * 4).min(1);
						g[\voices].do { |vc|
							var k = (vc ++ ".ride").asSymbol;
							out[k] = out[k].min((g[\depth] * env).round(0.5));
							sendKeys.do { |sk|
								if(sk[0].asString.beginsWith(vc ++ ".send_")) {
									out[sk[0]] = lerp.(out[sk[0]], out[sk[0]].max(-12), env).round(1);
								};
							};
						};
					},
					\ghost, { out[(g[\voice] ++ ".ride").asSymbol] = -60 },
					\smear, { out['echo.time'] = stepDur * 3 * g[\factor] },
					// The tape slows: the echo's time stretches, faster and
					// faster, and everything in the loop sinks with it.
					\brake, { out['echo.time'] = (stepDur * 3 * (1 + (g[\bend] * x.squared))).round(0.004) },
					\sweep, { out[\bus_sweep] = (60 * ((g[\top] / 60) ** x)).round(1) },
					\freeze, { out['cloud.freeze'] = 1 },
					// Catch and hold: the spring into the echo (a hand's
					// send, borrowed), the echo into the spring, and the
					// feedback up to 0.88, all along the square of the way;
					// and where the shifter is off, 6 Hz of it.
					\auxcatch, {
						var x2 = x.squared, bs = lend.('spring.send_echo');
						out['spring.send_echo'] = lerp.(bs, bs.max(-10), x2).round(0.5);
						out['echo.send_spring'] = lerp.(out['echo.send_spring'], out['echo.send_spring'].max(-14), x2).round(1);
						out['echo.fb'] = lerp.(out['echo.fb'], out['echo.fb'].max(0.88), x2).round(0.02);
						if(baseOf.('echo.shift_hz').abs < 0.05) { lend.('echo.shift_hz'); out['echo.shift_hz'] = 6 };
					},
					// And the cut: three steps with next to no feedback.
					\catchcut, { out['echo.fb'] = 0.1 },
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
		// Builds and drops: what the build at this step does to the desk.
		{
			var bi = buildAt.(riddim, n), bf = bi[\xf];
			var xRw = get.(\x_rewind) ? 0, rw = (xRw > 0) and: { (((bi[\hb] ? 0) * 71.3) % 1) < xRw };
			if(bi[\active]) {
				if(bi[\manual] and: { bi[\inBreak] }) { active.add('build & drop') };
				voices.do { |vc|
					var m = targetMute.(bi, vc);
					if(m.notNil) { out[(vc ++ ".mute").asSymbol] = if(m) { 1 } { 0 } };
				};
				// Filter build (`x_build_filter`): through the build the mix's
				// high-pass climbs (to 1680 Hz at full), the snare, the stab
				// and the melodica go further into the chamber and the
				// chamber brightens by up to an octave, and the echo's
				// feedback opens toward 0.78: all let go on the drop, or
				// at the breath.
				if(bi[\inBuild] and: { bf > 0 }) {
					var x2 = bi[\buildProg].squared, top = (60 * (28 ** bf)).clip(60, 1800);
					out[\bus_sweep] = (60 * ((top / 60) ** (bi[\buildProg] ** 1.35))).round(1);
					out['stab.send_chamber'] = lerp.(out['stab.send_chamber'], out['stab.send_chamber'].max(-4), x2 * bf).round(0.5);
					['snare.send_chamber', 'melodica.send_chamber'].do { |k|
						var b = lend.(k);
						out[k] = lerp.(b, b.max(-4), x2 * bf).round(0.5);
					};
					out['chamber.lpf'] = ((out['chamber.lpf'] ?? { lend.('chamber.lpf') }) * (2 ** (0.85 * bf * x2))).clip(500, 10000).round(50);
					out['echo.fb'] = lerp.(out['echo.fb'], out['echo.fb'].max(0.78), x2 * bf * 0.7).round(0.02);
				};
				// The breath (`x_drop_gap`): the three returns are pulled
				// down (48 dB at full; the strips' `ride`, which costs
				// nothing), and for its last two steps the echo is all but
				// emptied, so that the build does not ring on over the drop.
				// The dub hand (`x_dub_build`) leaves the returns up by as
				// much as it says, and from half way does not empty the
				// echo: the band is cut and its tail hangs in the silence.
				// The rewind (`x_rewind`), on a share of the builds: the tape
				// brake over the build's last bar and through the breath.
				// The echo's time stretches to 2.6 times, faster and faster,
				// so what is in the loop sinks; the snare and the stab are
				// thrown in for the first half of the bar so that something
				// is; the returns stay up through the breath and the echo is
				// not emptied; and on the drop the time is let go, which is
				// the tape catching up. The clock does not move.
				if(rw and: { bi[\inGap] or: { bi[\inBuild] and: { bi[\buildStep] >= ((bi[\buildBars] - 1) * 16) } } }) {
					var x = if(bi[\inGap]) { 1 } { ((bi[\buildStep] - ((bi[\buildBars] - 1) * 16) + 1) / (16 - bi[\gapSteps]).max(1)).min(1) };
					active.add(\rewind);
					out['echo.time'] = (stepDur * 3 * (1 + (1.6 * x * x))).round(0.004);
					if(bi[\inGap].not and: { x < 0.5 }) { ['snare.throw_echo', 'stab.throw_echo'].do { |key| out[key] = 1 } };
				};
				if(bi[\inGap]) {
					fxNames.do { |f| out[(f ++ ".ride").asSymbol] = (-48 * bi[\xg] * (1 - if(rw) { 1 } { bi[\xd] })).round(0.5) };
					if((bi[\gapStep] >= (bi[\gapSteps] - 2)) and: { bi[\xd] < 0.5 } and: { rw.not }) { out['echo.fb'] = 0.15 };
				};
				// And the dub hand's throw: the snare, the stab and the
				// skank of the last beat before it go into the echo (three
				// times in ten the snare into the spring as well).
				if(bi[\inThrow]) {
					active.add('throw into the breath');
					['snare.throw_echo', 'stab.throw_echo', 'skank.throw_echo'].do { |k| out[k] = 1 };
					if(bi[\throwSpring]) { out['snare.throw_spring'] = 1 };
				};
			};
		}.value;
		lastActive = active.asArray;
		out;
	};

	ensure = { |riddim, start|
		var key = [riddim[\seed], riddim[\scriptSeed], riddim[\bars], start, get.(\cond_density), get.(\cond_wetness), get.(\cond_tension), get.(\lean_on),
			(get.(\feel_sparse) ? 0).round(0.05), riddim[\feel]]
			++ [\x_bass_throw, \x_kick_throw, \x_strip_sweep, \x_recede, \x_causal, \x_news_drops,
				\x_melodica, \x_perc, \x_sigh, \x_siren, \x_brake, \x_versions, \x_horn, \x_freeze, \x_drone, \x_stutter, \x_aux_catch, \x_mc, \x_mic_more, \x_tight_drops, \x_triplets, \x_house_chords, \x_riff_busy, \x_breakdown,
				\x_break, \x_break_double, \x_break_kind, \x_break_chop, \x_rave, \x_mc_fast].collect { |k| (get.(k) ? 0).round(0.02) };
		if(key != scriptKey) {
			// The lean is read here and held for the life of the script:
			// it changes by the hour, and a script should not be rewritten
			// under a riddim because the sun came out.
			leanSnap = if(get.(\lean_on) > 0.5) {
				(d: get.(\lean_density), w: get.(\lean_wetness), t: get.(\lean_tension))
			} { (d: 0, w: 0, t: 0) };
			script = makeScript.(riddim, start);
			scriptKey = key;
			bdList = script.select { |g| g[\type] == \breakdown };
			secList = script.select { |g| (g[\type] == \mute) and: { [\bassdrop, \bassroom, \drumsonly].includes(g[\name]) }
				and: { (g[\to] - g[\from]) >= 64 } };
			subList = script.select { |g| (g[\type] == \mute) and: { [\bassdrop, \bassroom, \drumsonly, \subout].includes(g[\name]) }
				and: { (g[\to] - g[\from]) >= 64 } };
		};
		scriptRiddim = riddim;
	};

	isAuto = { get.(\cond_auto) > 0.5 };

	// Borrow a control: remember where the hand had it.
	lend = { |key|
		if(base[key].isNil) {
			// One that is on its way back has not got there yet: the
			// desk still shows the conductor's value for it.
			base[key] = if(restoring[key].notNil) { restoring[key] } { get.(key) };
			restoring.removeAt(key);
		};
		base[key];
	};
	// Put back every borrowed control that `want` no longer plays (all of
	// them with no `want`), `when` seconds from now.
	giveBack = { |want, when = 0|
		base.keys.asArray.do { |key|
			if(want.isNil or: { want[key].isNil }) {
				var val = base[key], e = epoch, mine = overrides.includes(key).not;
				base.removeAt(key);
				owned.remove(key);
				applied.removeAt(key);
				overrides.remove(key);
				// A hand that moved it meanwhile has already put it where
				// it wants it.
				if(mine) {
					if(when <= 0) { set.(key, val) } {
						restoring[key] = val;
						SystemClock.sched(when + 0.02, {
							// Not if it has been borrowed again meanwhile, or
							// moved by hand, or the desk reset.
							if((e == epoch) and: { restoring[key] == val } and: { base[key].isNil }) {
								restoring.removeAt(key);
								set.(key, val);
							};
							nil;
						});
					};
				};
			};
		};
	};

	// Put the desk where the script says, `when` seconds from now.
	apply = { |want, when|
		want.keysValuesDo { |key, val|
			owned.add(key);
			if(overrides.includes(key).not and: { applied[key] != val }) {
				var e = epoch;
				// The low voices are let back in a moment before their
				// step: a cut that opens with the note takes the front off
				// it (and here the note is stamped and the cut is not).
				var early = (val == 0) and: { applied[key] == 1 } and: { ['bass.mute', 'growl.mute', 'mid.mute', 'kick.mute'].includes(key) };
				applied[key] = val;
				// Not after Stop, or after the conductor is switched off.
				SystemClock.sched(if(early) { (when - 0.02).max(0) } { when }, { if((e == epoch) and: { overrides.includes(key).not }) { set.(key, val) }; nil });
			};
		};
	};

	hook = { |riddim, n, when|
		case
		{ n == \stop } {
			// Let go of everything momentary and bring the band back.
			applied.keysValuesDo { |key, val|
				if(key.asString.endsWith(".mute") or: { key.asString.contains("throw_") }
						or: { key == 'echo.runaway' } or: { key == 'cloud.freeze' }) { set.(key, 0) };
			};
			epoch = epoch + 1;
			set.(\bus_sweep, 20);
			set.(\room_on, 0);
			// Stopped in a wash, an airlock or an arrival, the echo is fed
			// back at 0.92 and over and would turn for minutes: down to
			// the most it has in the body of a riddim.
			if((get.('echo.fb') ? 0) > 0.72) { set.('echo.fb', 0.72) };
			(voices ++ fxNames).do { |vc| set.((vc ++ ".ride").asSymbol, 0) };
			manualBuilds = [];
			// What was on its way back goes back now: the epoch above has
			// cancelled its callback.
			restoring.keysValuesDo { |key, val| set.(key, val) };
			restoring = IdentityDictionary.new;
			giveBack.(nil);
			applied = IdentityDictionary.new;
			overrides = IdentitySet.new;
			lastActive = [];
		}
		{ n.isNil } { applied = IdentityDictionary.new }
		// Another riddim takes over in the middle of things (a preset was
		// loaded, a dial re-dealt the day, the clock was moved). Moves
		// already scheduled for the old one would land after the first
		// moves of the new one, and leave a control where a gesture had
		// it (a freeze, a runaway, the sweep) with nothing to put it
		// back. So they are cancelled, and the next step sets everything.
		{ n == \jump } {
			manualBuilds = [];
			epoch = epoch + 1;
			restoring.keysValuesDo { |key, val| set.(key, val) };
			restoring = IdentityDictionary.new;
			applied = IdentityDictionary.new;
		}
		{ isAuto.() } {
			var start = seq.riddimStart, e = epoch, want;
			ensure.(riddim, start);
			want = desired.(riddim, start, n);
			apply.(want, when);
			if(base.notEmpty) { giveBack.(want, when) };
			script.do { |g|
				if(g[\from] == n) {
					switch(g[\type],
						// (Not on a drop that has its own crash: `x_drop_impact`.
						// Under the dub hand, from half way, the spring is
						// struck all the same.)
						\strike, {
							var bi = buildAt.(riddim, n);
							if((bi[\dropNow] and: { bi[\xi] > 0.3 } and: { bi[\xd] < 0.5 }).not) {
								SystemClock.sched(when, { if(e == epoch) { ctx[\strike].value }; nil });
							};
						},
						\mic, { ctx[\micPlay].(g[\a], g[\b], when) },
						\news, {
							var chord = riddim[\chords][riddim[\chordBars][(n div: 16) % riddim[\chordBars].size]];
							ctx[\newsPlay].(g[\a], ctx[\chordHz].(chord, 55, 4), when, g[\b] ? -1);
						}
					);
				};
			};
		}
		// The conductor was switched off with something borrowed.
		{ base.notEmpty or: { restoring.notEmpty } } {
			restoring.keysValuesDo { |key, val| set.(key, val) };
			restoring = IdentityDictionary.new;
			giveBack.(nil);
			(voices ++ fxNames).do { |vc| set.((vc ++ ".ride").asSymbol, 0) };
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
			ctx[\deskAdd].(\cond_auto, 0, 1, 1, { |v|
				applied = IdentityDictionary.new; epoch = epoch + 1;
				// Switched off over a frozen cloud: nothing else would let it go.
				// Nor a strip the conductor had pulled down: `ride` has no
				// fader on the panel, and a ghost throw or the breath before a
				// drop would leave a voice or a return silent for good.
				if(v < 0.5) {
					set.('cloud.freeze', 0);
					(voices ++ fxNames).do { |vc| set.((vc ++ ".ride").asSymbol, 0) };
				};
			});
			// The reveals in the script at step n, for the sequencer, which
			// plays the visitors' notes. None with the conductor off.
			ctx[\revealsAt] = { |n|
				if(isAuto.()) { script.select { |g| (g[\type] == \reveal) and: { n >= g[\from] } and: { n < g[\to] } } } { [] };
			};
			// Drop boundary cues for `x_riser`: returns an Event telling the
			// sequencer whether a conductor drop (>= 2 bars) returns in 4 bars,
			// returns in 2 bars, returns right now, is currently in a riser
			// approach, or sits nearby (so 16-bar fallback risers never double
			// a drop riser or build straight into a drop).
			ctx[\dropInfo] = { |bar|
				if(isAuto.().not) {
					(retIn4: false, retIn2: false, retNow: false, inRiser: false, nearDrop: false, auto: false);
				} {
					var drops = script.select { |g| (g[\type] == \mute) and: { g[\name] != \clearsub } and: { (g[\to] - g[\from]) >= 32 } };
					var b16 = bar * 16;
					(
						retIn4: drops.any { |g| ((g[\to] - g[\from]) >= 64) and: { g[\to] == (b16 + 64) } },
						retIn2: drops.any { |g| ((g[\to] - g[\from]) < 64) and: { g[\to] == (b16 + 32) } },
						retNow: drops.any { |g| g[\to] == b16 },
						inRiser: drops.any { |g|
							var span = if((g[\to] - g[\from]) >= 64) { 64 } { 32 };
							(b16 >= (g[\to] - span)) and: { b16 < g[\to] };
						},
						nearDrop: drops.any { |g|
							((g[\to] >= (b16 - 64)) and: { g[\to] <= (b16 + 128) }) or: { g[\from] == (b16 + 64) };
						},
						auto: true
					);
				};
			};
			// Whether a strip is cut at step n: by the script where the
			// conductor has the mute, by the desk where a hand has it or the
			// conductor is off. (The desk itself is a lookahead behind:
			// asked for a step being scheduled, it would answer for the bar
			// before.)
			ctx[\mutedAt] = { |voice, n|
				var key = (voice ++ ".mute").asSymbol;
				if(isAuto.().not or: { overrides.includes(key) }) { (get.(key) ? 0) > 0.5 } {
					var bi = buildAt.(scriptRiddim, n), m = if(bi[\active]) { targetMute.(bi, voice) } { nil };
					if(m.notNil) { m } { script.any { |g|
						(n >= g[\from]) and: { n < g[\to] } and: {
							var x = (n - g[\from]) / (g[\to] - g[\from]).max(1);
							switch(g[\type],
								\mute, { g[\voices].includes(voice) },
								\wash, { (x >= 0.75) or: { (x >= 0.5) and: { [\bass, \growl, \mid, \kick].includes(voice) } } },
								\airlock, { true },
								{ false });
						};
					} };
				};
			};
			// Where step n of this riddim stands in a build: see `buildAt`.
			// (Asked once a step by the sequencer: a build asked for by hand
			// is forgotten here when its peak is over.)
			ctx[\buildInfo] = { |riddim, n|
				if(manualBuilds.notEmpty) { manualBuilds = manualBuilds.reject { |m| n >= (m[\to] + 128) } };
				buildAt.(riddim, n);
			};
			// The script for the riddim in play, without playing the desk.
			ctx[\condEnsure] = { |riddim, start| if(isAuto.()) { ensure.(riddim, start) } };
			// True in the first beat after a bass drop ends, for "Now playing".
			ctx[\isBassReturn] = { |n|
				isAuto.() and: { script.any { |g| (g[\type] == \mute) and: { g[\name] != \clearsub }
					and: { g[\voices].includes(\bass) } and: { n >= g[\to] } and: { n < (g[\to] + 4) } }
					or: { var bi = buildAt.(scriptRiddim, n); bi[\inPeak] and: { bi[\isFloor] } and: { bi[\sinceDrop] < 4 } } };
			};
			ctx[\deskAdd].(\cond_density, -0.5, 0.5, 0, regen);
			ctx[\deskAdd].(\cond_wetness, -0.5, 0.5, 0, regen);
			ctx[\deskAdd].(\cond_tension, -0.5, 0.5, 0, regen);
			// The experiments (see "Experiments" in spec.md). All but the
			// first are off at 0, and the first at its default is the 0.14
			// it was built with.
			ctx[\deskAdd].(\x_bass_throw, 0, 0.5, 0.14, regen);
			ctx[\deskAdd].(\x_kick_throw, 0, 1, 0, regen);
			ctx[\deskAdd].(\x_strip_sweep, 0, 1, 0, regen);
			ctx[\deskAdd].(\x_recede, 0, 1, 0, regen);
			ctx[\deskAdd].(\x_causal, 0, 1, 0, regen);
			ctx[\deskAdd].(\x_news_drops, 0, 1, 0, regen);
			ctx[\deskAdd].(\x_fx_colour, 0, 1, 0, { });
			// The second batch: how often each visitor is let in, how
			// often a drop ends in a tape brake, and how far apart the
			// riddim's three thirds are. All off at 0.
			[\x_melodica, \x_perc, \x_sigh, \x_siren, \x_brake, \x_versions].do { |k| ctx[\deskAdd].(k, 0, 1, 0, regen) };
			// The third batch: how often the horn answers the melodica.
			ctx[\deskAdd].(\x_horn, 0, 1, 0, regen);
			// The contemporary batch: how many long drops freeze the cloud.
			ctx[\deskAdd].(\x_freeze, 0, 1, 0, regen);
			// And how often the drone swells.
			ctx[\deskAdd].(\x_drone, 0, 1, 0, regen);
			// And how often the desk is caught and held before a return.
			ctx[\deskAdd].(\x_aux_catch, 0, 1, 0, regen);
			// MC mode and more recordings: how often headlines and recordings ride the riddim.
			ctx[\deskAdd].(\x_mc, 0, 1, 0, regen);
			ctx[\deskAdd].(\x_mic_more, 0, 1, 0, regen);
			// Crisp bass returns: quantize sub-out drops to 4/8-bar downbeats with full body + growl.
			ctx[\deskAdd].(\x_tight_drops, 0, 1, 0, regen);
			// The MC's fast cadence by itself (it was the dembow's alone).
			ctx[\deskAdd].(\x_mc_fast, 0, 1, 0, regen);
			// Builds and drops: how often the floor is taken away for a
			// breakdown, how far the filters and the room open through a
			// build, and how long the breath before the drop is.
			ctx[\deskAdd].(\x_breakdown, 0, 1, 0, regen);
			ctx[\deskAdd].(\x_build_filter, 0, 1, 0, { });
			ctx[\deskAdd].(\x_drop_gap, 0, 1, 0, { });
			// The dub hand on the builds: the breath keeps its echo, the
			// last beat is thrown into it, the crash goes and the spring
			// is struck.
			ctx[\deskAdd].(\x_dub_build, 0, 1, 0, { });
			// The rewind: the tape brake over a build's last bar and its breath.
			ctx[\deskAdd].(\x_rewind, 0, 1, 0, { });
			// "Build & drop now": four bars of breakdown and build from the
			// next bar line, the breath, the drop, and eight bars of peak.
			// With every build dial at rest it plays a build of its own
			// (see `buildAt`). Not where one is already going, nor into the
			// wash. Not saved.
			ctx[\deskAdd].(\build_now, 0, 1, 0, { |x|
				if((x > 0.5) and: { seq.running }) {
					var r = seq.riddim, from = ((seq.nextStep + 1) / 16).ceil.asInteger * 16;
					if(r.notNil and: { (from + 64) <= lifeEnd.(r) } and: { manualBuilds.every { |m| from >= (m[\to] + 128) } }) {
						var demo = [\x_snare_build, \x_build_filter, \x_pitch_riser, \x_riser, \x_drop_gap].every { |k| (get.(k) ? 0) <= 0 };
						manualBuilds = manualBuilds.add((from: from, to: from + 64, demo: demo));
					};
				};
			}, false);
			// Outside inputs (the panel sends these): small pushes on the
			// same three variables. Not saved, and zero until they arrive.
			[\lean_density, \lean_wetness, \lean_tension].do { |k|
				ctx[\deskAdd].(k, -0.25, 0.25, 0, { }, false);
			};

			// A control moved from the panel is the hand's until given
			// back. A throw or a runaway is given back when it is let go.
			ctx[\onManual] = { |key, val|
				// A hand on a control that was on its way back: it stays
				// where the hand puts it.
				restoring.removeAt(key);
				// Only while the conductor is playing: with it off, the desk
				// is the hand's anyway, and nothing needs giving back.
				if(owned.includes(key) and: { seq.running } and: { isAuto.() }) {
					if((key.asString.contains("throw_") or: { key == 'echo.runaway' }) and: { val == 0 }) {
						overrides.remove(key);
						applied.removeAt(key);
					} {
						overrides.add(key);
						// A borrowed control goes back to where the hand
						// has now put it.
						if(base[key].notNil) { base[key] = val };
					};
				};
			};
			// For the desk: what the conductor is playing now (not saved as
			// tuning), whether it holds a throw or a runaway open (not let
			// go when a phone leaves), and a reset of every dial.
			ctx[\condHeld] = {
				if(seq.running and: { isAuto.() }) { owned.asArray.reject { |k| overrides.includes(k) } } { [] };
			};
			// Where the hand left a control the conductor has borrowed, or
			// nil: that, and not where the conductor has it, is the tuning.
			ctx[\condBase] = { |key| base[key] };
			// The station (desk.scd) moves a control the conductor has
			// borrowed: where it rests is now there. True if it was borrowed.
			// (One on its way back is no longer: the station sets it.)
			ctx[\condRebase] = { |key, val|
				restoring.removeAt(key);
				if(base[key].notNil) { base[key] = val; true } { false };
			};
			ctx[\condHolds] = { |key|
				seq.running and: { isAuto.() } and: { overrides.includes(key).not } and: { applied[key] == 1 };
			};
			ctx[\onReset] = {
				overrides = IdentitySet.new;
				applied = IdentityDictionary.new;
				// Everything is back at its saved value: borrow afresh, and
				// nothing already on its way to the desk may land on it.
				base = IdentityDictionary.new;
				restoring = IdentityDictionary.new;
				epoch = epoch + 1;
				(voices ++ fxNames).do { |vc| set.((vc ++ ".ride").asSymbol, 0) };
				manualBuilds = [];
				set.('cloud.freeze', 0);
				set.(\cloud_freeze_now, 0);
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
				// /sd/dev/dump: post everything that is decided ahead for the
				// current riddim: its record, every block of the plan with its
				// phrases in full, and every gesture of the script. Two dumps
				// of the same moment that match line for line are the same
				// music.
				ctx[\onDesk].('/sd/dev/dump', {
					var pick = ctx[\schedule].(seq.now), r = pick[\riddim];
					var sc = makeScript.(r, pick[\start]);
					var fmt = { |pat| (pat ? []).collect { |bar|
						bar.collect { |e| e.collect { |x| x.round(0.01) }.join(":") }.join(" ") }.join(" / ") };
					"DUMP riddim seed % root % mode % bpm % bars % airlock % % swing % lag % chords % %".format(
						r[\seed].asInteger, r[\root], r[\mode], r[\bpm], r[\bars], r[\airlock], r[\skeleton], r[\swing],
						r[\lag], r[\chords], r[\chordBars]).postln;
					[\kick, \snare, \hat, \skank, \organ, \stab].do { |v| "DUMP % %".format(v, fmt.(r[\patterns][v])).postln };
					// The kick in the second and last thirds, where `x_kick_ver`
					// has changed it. (Nothing is posted with the dial at 0, so
					// older dumps still compare.)
					if((get.(\x_kick_ver) ? 0) > 0) {
						var total = r[\bars] - (r[\airlock] ? 0);
						[1, 2].do { |ver|
							var kp = ctx[\kickFor].(r, ((total * ver) / 3).ceil.asInteger);
							"DUMP kick in third % %".format(ver + 1, if(kp.isNil) { "as written" } { fmt.(kp) }).postln;
						};
					};
					(r[\plan] ? []).do { |b, k|
						"DUMP plan % % dyn % lean % off % | % | mid %".format(k, b[\label], b[\dyn], b[\lean], b[\off],
							fmt.(r[\bassPhrases][b[\bass]]), fmt.(r[\midPhrases][b[\bass]])).postln;
					};
					sc.copy.sort { |a, b|
						if(a[\from] != b[\from]) { a[\from] < b[\from] } {
							if(a[\name].asString != b[\name].asString) { a[\name].asString < b[\name].asString } { a[\to] < b[\to] }
						}
					}.do { |g|
						"DUMP gesture % % % %-% %".format(g[\type], g[\name], g[\key] ? "", g[\from], g[\to],
							(g[\voices] ? "").asString ++ " " ++ (((g[\factor] ? g[\top]) ? g[\bend]) ? "").asString
							++ " " ++ (g[\a] ? "").asString ++ " " ++ (g[\b] ? "").asString
							// (A breakdown's build and flavour: nothing more on any other line.)
							++ if(g[\buildFrom].notNil) { " build " ++ g[\buildFrom] ++ " flavor " ++ g[\flavor] } { "" }).postln;
					};
					"DUMP end".postln;
				});
				ctx[\onDesk].('/sd/dev/script', {
					var pick = ctx[\schedule].(seq.now), r = pick[\riddim];
					var counts = IdentityDictionary.new;
					var sc = makeScript.(r, pick[\start]);
					sc.do { |g| counts[g[\name]] = (counts[g[\name]] ? 0) + 1 };
					"SCRIPT seed % bars % gestures %".format(r[\seed], r[\bars], sc.size).postln;
					counts.keys.asArray.sort.do { |k| "SCRIPT   % x %".format(counts[k], k).postln };
					sc.select { |g| [\mute, \breakdown].includes(g[\type]) }.do { |g|
						"SCRIPT   bars %-% % %".format(g[\from] div: 16, g[\to] div: 16, g[\name], g[\voices]).postln;
					};
				});
			};
		}
	);
}
