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
	var teaseFrom, teaseInto, teaseNext = nil;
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
	var candsOf, mainOf, removeDrops, storyOf, secNamesNow, keyOf;
	// The desk decides ("New ground", batch 6, in spec.md): the tape brakes
	// of the script, which a key change may follow (`x_brake_key`); and the
	// whole of how the key got where it is (`keyWalk`).
	var brakeList = [], keyWalk;
	var mixNames = ["", "drum bridge", "build and drop", "echo over the beat", "stop and jump"], mixMute, mixList = [];
	var lifeEnd, buildAt, targetMute, noBuild, fxNames = [\echo, \spring, \chamber], floorVoices = [\kick, \bass, \growl, \mid];
	// More of the desk under "Effects change colour" (`x_fx_colour`,
	// 2026-12-29): the dials of sound that wander with it where a hand has
	// them up, each with the channel of its own slow noise and the name
	// its swell is given. None of them writes a note.
	var wanderKeys = [[\x_phase_hat, 11, "hat phaser"], [\x_phase_chords, 12, "chords phaser"], [\x_phase_echo, 13, "echo phaser"],
		[\x_tunnel, 14, "tunnel"], [\x_cloud, 15, "cloud"], [\x_ring, 16, "ring"], [\x_chorus, 17, "chorus"],
		['echo.head2', 18, "second head"], [\x_phase_fb, 19, nil]];
	// A dial a hand has up: under a twentieth it is off, and stays off.
	var wanderOn = { |key| baseOf.(key) >= 0.05 };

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
		// Arc (`x_arc`): the tension climbs over the bars before the place
		// the main drop is put (three fifths of the way through), and is
		// let go after it.
		var xArc = get.(\x_arc) ? 0, arcT = 0;
		if(xArc > 0) {
			var ws = total - 8.min(total div: 4), q = (((ws * 0.6) / 16) + 0.5).floor.asInteger * 16;
			arcT = if(bar < q) { 0.3 * xArc * ((bar - (q - 32)) / 24).clip(0, 1) } { -0.2 * xArc * (1 - ((bar - q) / 16).clip(0, 1)) };
		};
		(
			night: night,
			// The Sparser dial also keeps more of the band out.
			d: (lerp.(0.68, 0.45, night) - (0.22 * (get.(\feel_sparse) ? 0)) + ([0.08, -0.05, -0.15][version] * vx)
				+ ((noise.(seed, 1, bar) - 0.5) * 0.4) + get.(\cond_density) + leanSnap[\d]).clip(0, 1),
			w: (lerp.(0.4, 0.55, night) + ([0, 0.08, 0.18][version] * vx)
				+ ((noise.(seed, 2, bar) - 0.5) * 0.4) + get.(\cond_wetness) + leanSnap[\w]).clip(0, 1),
			t: (0.4 + ([0, 0.05, 0.12][version] * vx)
				+ ((noise.(seed, 3, bar) - 0.5) * 0.6) + get.(\cond_tension) + leanSnap[\t] + arcT).clip(0, 1),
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
		// (Mix, `x_mix`: the bars of the way out are where the wash was,
		// and the script keeps out of them as it kept out of the wash.)
		var washBars = (riddim[\mixOut] !? { |m| m[\bars] } ? 8).min(total div: 4), washStart = total - washBars;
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
		// Sitting out (`x_sit_out`; Eli, 2026-12-31: "do more with dropping
		// in and out... more with volume"): a layer leaves and comes back.
		// A generator of its own: four numbers a phrase.
		var rSit = rngMake.((sSeed * 59.0) + 5003), xSit = get.(\x_sit_out) ? 0, coolSit = 0;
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
		// The horn alone (`x_horn_alone`; Eli, 2026-12-31, of dub plate with
		// its melodica taken out: "maybe just horn?"): where there is no
		// melodica the horn has the hooks to itself, as often as this.
		var xHornAlone = get.(\x_horn_alone) ? 0;
		// The contemporary batch (see "Contemporary dub" in spec.md). The
		// cloud is frozen over some of the long drops: one number a drop.
		var rFreeze = rngMake.((sSeed * 43.0) + 3011), xFreeze = get.(\x_freeze) ? 0;
		// The drone, a sixth visitor: two numbers a phrase and one a drop.
		var rDrone = rngMake.((sSeed * 47.0) + 3313), xDrone = get.(\x_drone) ? 0, coolDrone = 0;
		// The voice as an instrument (`x_mic_inst`; Eli, 2026-12-31: "i
		// wouldn't want this on for a whole track tho. it's a tool that the
		// story can build with"), a seventh visitor with a generator of its
		// own: two numbers a phrase and one a drop.
		var rVoice = rngMake.((sSeed * 53.0) + 4409), xVoice = get.(\x_mic_inst) ? 0, coolVoice = 0;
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
		// (Not after a mix: there was no airlock, and the way in is its own.)
		if(riddim[\mixIn].isNil) { out.add((type: \arrive, name: \arrive, from: 0, to: stp.(4.min(washStart), 0))) };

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
					// On the phrase: where the returns are crisp or the break
					// plays (the dance presets), a drop of four bars or more
					// that takes the bass or the drums away comes back on an
					// eight-bar line, which is where the plan's blocks change.
					// From a line it is eight bars long; from the middle of a
					// block four, or twelve where nine or ten were drawn.
					if((xTight or: { xBreak > 0 }) and: { len >= 4 } and: { [\bassdrop, \bassroom, \drumsonly, \subout].includes(type) }) {
						len = if((from % 8) == 0) { 8 } { if(len >= 9) { 12 } { 4 } };
					};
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

			// Sitting out: the hats, the chords, the snare or two of them
			// fade right out over the first quarter of four, eight or
			// sixteen bars and come back over the last, and what is left of
			// them meanwhile is their echo (a recede, 40 dB deep). Not in
			// the first eight bars; four bars' rest after.
			{
				var z = 3.collect { rSit.value };
				if((z[0] < (xSit * 0.45)) and: { bar0 >= coolSit } and: { bar0 >= 8 }) {
					var who = [[\hat], [\stab, \skank, \organ], [\snare], [\hat, \snare], [\skank, \organ], [\stab]][ix.(z[1], 6)];
					var len = [4, 8, 8, 16][ix.(z[2], 4)], to = (bar0 + len).min(washStart);
					out.add((type: \recede, name: 'sit out', voices: who, depth: -40, from: stp.(bar0, 0), to: stp.(to, 0)));
					coolSit = to + 4;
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
				// (The horn alone: the melodica's number and its rest, where
				// the melodica is at 0.)
				if((xMel <= 0) and: { z[0] < (xHornAlone * 0.35 * [1 - (0.8 * xVer), 1, 1 + xVer][ver]) } and: { bar0 >= coolVis[\melodica] }
						and: { bar0 >= 4 } and: { (bar0 + 8) <= washStart }) {
					var len = [4, 8, 8][ix.(z[1], 3)];
					vis.add((type: \reveal, name: \horn, voice: \horn, a: z[1], from: stp.(bar0, 0), to: stp.(bar0 + len, 0)));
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

			// The voice plays for eight bars, or sixteen: not in the first
			// sixteen, seldom in the first third, most in the last, and
			// then leaves it eight bars at the least.
			{
				var zv = 2.collect { rVoice.value };
				if((zv[0] < (xVoice * 0.4 * [0.35, 0.9, 1.3][v[\version]])) and: { bar0 >= coolVoice }
						and: { bar0 >= 16 } and: { (bar0 + 8) <= washStart }) {
					var len = if(zv[1] < 0.4) { 16 } { 8 };
					vis.add((type: \reveal, name: \voice, voice: \micinst, a: zv[1], from: stp.(bar0, 0), to: stp.((bar0 + len).min(washStart), 0)));
					coolVoice = bar0 + len + 8;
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
			var z = 3.collect { rVisit.value }, zb = 2.collect { rBrake.value }, zf = rFreeze.value, zd = rDrone.value, zv = rVoice.value;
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
			// Or the voice has the space a drop of four bars or more leaves,
			// where it is not there already.
			if((zv < (xVoice * 0.5)) and: { (d[\to] - d[\from]) >= 64 }
					and: { vis.every { |g| (g[\voice] != \micinst) or: { g[\to] <= d[\from] } or: { g[\from] >= d[\to] } } }) {
				vis.add((type: \reveal, name: \voice, voice: \micinst, a: zv, from: d[\from], to: d[\to]));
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
			// (Not a drop in the wash or within three bars of it: the drop
			// is taken out later, and the headline was spoken in the wash,
			// ending before it began.)
			var rooms = out.select { |g| (g[\type] == \mute) and: { [\chordsout, \bassroom, \drumsbass, \drumsonly].includes(g[\name]) }
				and: { g[\from] < (stp.(washStart, 0) - 48) } };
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
				var bds = List.new, last = 0, b = 16, zl, zf, arcMain = nil;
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
				// Arc (`x_arc`): the breakdowns are placed. The last one
				// drawn is the main one and moves toward the sixteen-bar
				// line nearest three fifths of the way through; the first
				// of two or more toward a third of the way. From half the
				// dial the main one is the longest the dial allows and the
				// first the shortest. One that no longer has room before
				// the main one (a breakdown and its peak) is left out, so
				// the main drop is the track's last; and from half the
				// dial no dub drop falls in the sixteen bars before the
				// main breakdown begins.
				{
					var xArc = get.(\x_arc) ? 0;
					if((xArc > 0) and: { bds.notEmpty }) {
						var top = (((washStart - 16) div: 16) * 16).max(16);
						var line = { |f| ((((washStart * f) / 16) + 0.5).floor.asInteger * 16).clip(16, top) };
						var mv = { |p, q| p + (((((q - p) * xArc) / 16) + 0.5).floor.asInteger * 16) };
						var n = bds.size, buildOf = { |len| if(xBd < 0.35) { len.min(4) } { if(len >= 12) { 8 } { 4 } } };
						var main = bds[n - 1].copy, kept = List.new;
						main[\bar] = mv.(main[\bar], line.(0.6)).clip(16, top);
						if(xArc >= 0.5) { main[\len] = lens.maxItem };
						main[\len] = main[\len].min(main[\bar] - 8);
						main[\build] = buildOf.(main[\len]);
						(n - 1).do { |i|
							var d = bds[i].copy, clear;
							if(i == 0) {
								d[\bar] = mv.(d[\bar], line.(0.33)).clip(16, top);
								if(xArc >= 0.5) { d[\len] = lens.minItem };
							};
							d[\len] = d[\len].min(d[\bar] - 8);
							d[\build] = buildOf.(d[\len]);
							clear = { |o| ((d[\bar] + 16) <= (o[\bar] - o[\len])) or: { (d[\bar] - d[\len]) >= (o[\bar] + 16) } };
							if((d[\len] >= 4) and: { (d[\bar] + 16) <= (main[\bar] - main[\len]) } and: { kept.every(clear) }) { kept.add(d) };
						};
						kept.add(main);
						bds = kept.asArray.sort { |a, c| a[\bar] < c[\bar] }.asList;
						if(xArc >= 0.5) { arcMain = stp.(main[\bar] - main[\len], 0) };
					};
				}.value;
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
				if(arcMain.notNil) { out = removeDrops.(out, { |g| (g[\to] > (arcMain - 256)) and: { g[\from] < arcMain } }) };
			};
		}.value;

		// The Story dials (`STORY_PLAN.md`): passes of their own at the
		// end, each with nothing drawn at 0.
		{
			var four = (get.(\x_four_floor) ? 0) > 0.5;
			var clearTypes = [\strike, \sweep, \runaway, \brake, \freeze, \auxcatch, \catchcut, \smear, \recede, \stripsweep];
			var clears = { |g| clearTypes.includes(g[\type]) or: { [\feed, 'brake feed'].includes(g[\name]) } };
			var secNames = secNamesNow.();
			var listsOf = { |o| [o.select { |g| g[\type] == \breakdown },
				o.select { |g| (g[\type] == \mute) and: { secNames.includes(g[\name]) } and: { (g[\to] - g[\from]) >= 64 } }] };
			var xArc = get.(\x_arc) ? 0, xIn = get.(\x_intro) ? 0, xOut = get.(\x_outro) ? 0, xMo = get.(\x_motif) ? 0, xSwi = get.(\x_switch) ? 0;
			// The bars Arc adds to the front of its drop, for the last pass.
			var arcCuts = List.new;
			// Arc where there are no breakdowns: from half the dial the dub
			// drop nearest three fifths of the way through is made eight
			// bars long where the four bars before it are free, and no
			// other drop falls in the sixteen bars before it begins.
			if((xArc >= 0.5) and: { out.any { |g| g[\type] == \breakdown }.not }) {
				var ls = listsOf.(out), ts = candsOf.(riddim, ls[0], ls[1], false);
				var aim = (lifeEnd.(riddim) * 0.6).floor.asInteger, best = nil;
				ts.do { |c| if(best.isNil or: { (c[\to] - aim).abs < (best[\to] - aim).abs }) { best = c } };
				if(best.notNil) {
					var from = best[\from], to = best[\to], from2 = best[\from];
					if(((to - from) < 128) and: { (to - 128) >= 64 }
							and: { out.any { |g| (g[\type] == \mute) and: { ((g[\from] == from) and: { g[\to] == to }).not }
								and: { g[\from] < from } and: { g[\to] > (to - 128) } }.not }) {
						from2 = to - 128;
						out.do { |g| if((g[\type] == \mute) and: { g[\name] != \clearsub } and: { g[\from] == from } and: { g[\to] == to }) {
							g[\from] = from2;
							arcCuts.add((from: from2, to: from, end: to, voices: g[\voices]));
						} };
					};
					out = removeDrops.(out, { |g| ((g[\from] == from2) and: { g[\to] == to }).not and: { g[\to] > (from2 - 256) } and: { g[\from] < from2 } });
				};
			};
			// Intro (`x_intro`): the band comes in a voice at a time, and
			// the bass's entrance is the track's first build (a `mute`
			// named `intro` is a target: see `candsOf`). 4 bars under 35%,
			// 8 to 75%, 16 above where the track has 96; halved until no
			// breakdown begins within eight bars of its end. The script's
			// own drops and desk moves of those bars, and the drops that
			// begin in the eight bars after, are taken out.
			if((xIn > 0) and: { total >= 48 } and: { riddim[\mixIn].isNil }) {
				var len = if(xIn < 0.35) { 4 } { if((xIn < 0.75) or: { total < 96 }) { 8 } { 16 } };
				var bdFroms = out.select { |g| g[\type] == \breakdown }.collect { |g| g[\from] };
				var firstBd = if(bdFroms.isEmpty) { nil } { bdFroms.minItem };
				while { (len >= 4) and: { firstBd.notNil } and: { firstBd < stp.(len + 8, 0) } } { len = len div: 2 };
				if(len >= 4) {
					var to = stp.(len, 0);
					out = removeDrops.(out, { |g| g[\from] < (to + 128) });
					out = out.reject { |g| clears.(g) and: { g[\from] < to } }.asList;
					out.add((type: \mute, name: \intro, from: 0, to: to, voices: if(four) { basses ++ [\snare] } { basses }));
					out.add((type: \mute, name: 'intro layers', from: 0, to: to div: 2,
						voices: if(four) { chords } { if(xBreak > 0) { [\kick] } { [\organ, \stab] } }));
				};
			};
			// Outro (`x_outro`): eight bars before the wash (sixteen from
			// 75% where the track has 96), the band leaves: on a dub preset
			// the chords, on the others the bass and then the rest. Not
			// over a breakdown or its peak.
			if((xOut > 0) and: { total >= 64 } and: { riddim[\mixOut].isNil }) {
				var len = if((xOut >= 0.75) and: { total >= 96 }) { 16 } { 8 };
				var busy = { |o, l| o.any { |g| [\breakdown, \peak].includes(g[\type]) and: { g[\to] > stp.(washStart - l, 0) } } };
				if((len == 16) and: { busy.(out, len) }) { len = 8 };
				if(busy.(out, len).not) {
					var from = stp.(washStart - len, 0), to = stp.(washStart, 0), dub = four.not and: { xBreak <= 0 };
					out = removeDrops.(out, { |g| g[\to] > from });
					out = out.reject { |g| clears.(g) and: { g[\to] > from } }.asList;
					out.add((type: \mute, name: \outro, from: from, to: to, voices: if(dub) { chords } { basses }));
					if(dub.not) {
						out.add((type: \mute, name: 'outro layers', from: from + ((to - from) div: 2), to: to,
							voices: if(four) { chords ++ [\snare] } { [\kick] }));
					};
				};
			};
			// Signature move (`x_motif`): one figure of two bars belongs to
			// the track. A throw of one voice into one effect in the same
			// fourth bar of every sixteen, and after it nothing, the spring
			// struck on the next downbeat, or a sweep through the bar; in
			// the last third the throw goes to another effect. Four
			// numbers for the figure and one for every sixteen bars. The
			// script's own throws of those two bars stand down.
			if(xMo > 0) {
				var rm = rngMake.((sSeed * 73.0) + 5119), z = 4.collect { rm.value };
				var voice = [\snare, \stab, \skank][ix.(z[0], 3)], fxs = [\echo, \spring, \chamber], fx0 = [0, 0, 1, 2][ix.(z[1], 4)];
				var tail = ix.(z[3], 3), b = [3, 7, 11, 15][ix.(z[2], 4)];
				var keepNames = [\feed, 'brake feed', 'roll to echo', 'mc to echo'];
				while { (b + 2) <= washStart } {
					var zo = rm.value, hit = realHit.(voice, b);
					if((zo < xMo) and: { hit.notNil }) {
						var at = stp.(b, hit);
						var cut = out.any { |g| [\mute, \breakdown].includes(g[\type]) and: { (g[\voices] ? []).includes(voice) }
							and: { at >= g[\from] } and: { at < g[\to] } };
						if(cut.not) {
							var fx = fxs[(fx0 + if(varsAt.(riddim, start, b)[\version] == 2) { 1 } { 0 }) % 3], floor;
							out = out.reject { |g| ((g[\type] == \ghost) or: { (g[\type] == \throw) and: { keepNames.includes(g[\name]).not }
									and: { g[\name].asString.beginsWith("mic to").not } })
								and: { g[\from] >= (stp.(b, 0) - 1) } and: { g[\from] < stp.(b + 2, 0) } }.asList;
							out = out.reject { |g| (g[\name] == 'kick thinned') and: { g[\from] >= (stp.(b, 0) - 1) } and: { g[\from] < stp.(b + 2, 0) } }.asList;
							out.add((type: \throw, name: ("signature: " ++ voice ++ " to " ++ fx).asSymbol,
								key: (voice ++ ".throw_" ++ fx).asSymbol, voice: voice, from: at - 1, to: at + 2));
							floor = out.any { |g| [\breakdown, \peak].includes(g[\type]) and: { stp.(b + 1, 0) >= (g[\from] - 16) } and: { stp.(b, 0) < g[\to] } };
							if((tail == 1) and: { floor.not } and: { out.any { |g| (g[\type] == \strike) and: { g[\from] == stp.(b + 1, 0) } }.not }) {
								out.add((type: \strike, name: \strike, from: stp.(b + 1, 0), to: stp.(b + 1, 1)));
							} {
								if((tail == 2) and: { floor.not }
										and: { out.any { |g| (g[\type] == \sweep) and: { g[\from] < stp.(b + 1, 0) } and: { g[\to] > stp.(b, 0) } }.not }) {
									out.add((type: \sweep, name: \sweep, from: stp.(b, 0), to: stp.(b + 1, 0), top: 1400.0));
								};
							};
						};
					};
					b = b + 16;
				};
			};
			// Switch-up (`x_switch`) under a break: where the bass has come
			// back with its second phrase the break is the next of the six,
			// so the throws of the drums there are aimed at that one's hits.
			if((xSwi > 0) and: { xBreak > 0 }) {
				var ls = listsOf.(out), ts = candsOf.(riddim, ls[0], ls[1], false), kind2 = ((brkKind + 1) % 6) + ((brkKind div: 6) * 6);
				var hit2 = { |voice, bar|
					var lo = switch(voice, \kick, { 0 }, \snare, { 1 }, { 3 }), hi = switch(voice, \kick, { 0 }, \snare, { 1 }, { 5 });
					var cycle = if(brkDouble) { bar } { bar div: 2 }, from = if(brkDouble) { 0 } { (bar % 2) * 16 };
					var to = if(brkDouble) { 32 } { from + 16 }, best = nil;
					ctx[\breakBar].(nSeed0, cycle, kind2, xBreak, brkChop, 0).do { |e|
						if((e[1] >= lo) and: { e[1] <= hi } and: { e[0] >= from } and: { e[0] < to } and: { best.isNil or: { e[2] > best[2] } }) { best = e };
					};
					if(best.isNil) { nil } { if(brkDouble) { (best[0] / 2).floor.asInteger } { best[0].floor.asInteger % 16 } };
				};
				out.do { |g|
					var v = g[\voice];
					if((g[\type] == \throw) and: { [\kick, \snare, \hat].includes(v) } and: { g[\name] != 'roll to echo' } and: { (g[\to] - g[\from]) == 3 }) {
						var bar = (g[\from] + 1) div: 16;
						if(storyOf.(ts, riddim, bar)[\sw].notNil and: { sitting.(v, bar).not }) {
							var h = hit2.(v, bar);
							if(h.notNil) {
								var old = g[\from], at = stp.(bar, h);
								g[\from] = at - 1; g[\to] = at + 2;
								if(v == \kick) { out.do { |k| if((k[\name] == 'kick thinned') and: { k[\from] == old }) { k[\from] = at - 1; k[\to] = at + 5 } } };
							};
						};
					};
				};
			};
			// The throws that are not sent to a cut voice (`x_causal`) were
			// taken out before the passes above cut more: the intro, the
			// outro and the bars Arc put in front of its drop. The same
			// again for those, so that no throw is named that nobody hears
			// and no kick is thinned for one. Nothing is drawn.
			if(xCausal) {
				var cuts = out.select { |g| (g[\type] == \mute) and: { [\intro, 'intro layers', \outro, 'outro layers'].includes(g[\name]) } }
					++ arcCuts.select { |c| out.any { |g| (g[\type] == \mute) and: { g[\from] == c[\from] } and: { g[\to] == c[\end] } } };
				if(cuts.notEmpty) {
					var cutAt = { |voice, n| cuts.any { |d| d[\voices].includes(voice) and: { n >= d[\from] } and: { n < d[\to] } } };
					out = out.reject { |g|
						((g[\type] == \throw) and: { g[\name] != \feed } and: { cutAt.(g[\voice], g[\from] + 1) })
						or: { (g[\name] == 'kick thinned') and: { cutAt.(\kick, g[\from] + 1) } } }.asList;
				};
			};
		}.value;

		// Swells (with `x_fx_colour`, 2026-12-29): one of the effects a hand
		// has up (a phaser, the tunnel, the cloud, the ring modulator, the
		// chorus, the second head) rides up over two or four bars into a
		// line of four and drops back. More of them with the dial and with
		// tension, never two within sixteen bars, none in the first eight.
		// Random numbers of its own, and nothing drawn with the dial at 0
		// or with all of them off.
		{
			var colour = get.(\x_fx_colour) ? 0, ons = wanderKeys.select { |wk| wk[2].notNil and: { wanderOn.(wk[0]) } };
			if((colour > 0) and: { ons.notEmpty }) {
				var rSwell = rngMake.((sSeed * 79.0) + 5717), coolSw = 8, b0 = 0;
				while { (b0 + 4) <= washStart } {
					var z = 4.collect { rSwell.value };
					if((z[0] < (colour * 0.3 * (0.5 + varsAt.(riddim, start, b0)[\t]))) and: { b0 >= coolSw }) {
						var wk = ons[ix.(z[1], ons.size)], len = [2, 4, 4][ix.(z[2], 3)];
						out.add((type: \swell, name: (wk[2] ++ " swell").asSymbol, key: wk[0],
							from: stp.(b0 + 4 - len, 0), to: stp.(b0 + 4, 0), top: (0.4 + (0.5 * z[3])).round(0.01)));
						coolSw = b0 + 16;
					};
					b0 = b0 + 4;
				};
			};
		}.value;

		// Story 2.0 (MORE_CREATIVE_SOUNDS.md, batch 5; Eli, 2026-12-31:
		// "extend and expand the story part of the codebase. do more with
		// dropping in and out, bringing in this new voice instrument /
		// other instruments, more with volume"). A last pass, after every
		// drop is where it will be and after everything that clears a
		// drop's surroundings has run, so nothing here is taken out again.
		// Each of the four dials has a generator of its own and draws
		// nothing at 0. Two kinds of gesture are new:
		//   ride   the dry sound of some strips down by `depth` dB, their
		//          sends left alone. `shape` 0: down over the first
		//          quarter and back over the last; 1: at `depth` at the
		//          start and up to nothing by four fifths of the way; 2:
		//          from nothing down to `depth` at the end; 3: all the way
		//          down within a sixteenth of the length, and back at the end;
		//          4: all the way down from the first step, so that nothing
		//          on the one is heard, and back at the end
		//   flip   the sequencer plays the drums at half the pace (`mode`
		//          1: hats on the beats only, the snare on beat three
		//          only) or adds a hat between every two (`mode` 2)
		{
			var xSpot = get.(\x_spotlight) ? 0, xRelay = get.(\x_relay) ? 0, xVol = get.(\x_volume_story) ? 0, xTwist = get.(\x_plot_twist) ? 0;
			var chordsAll = [\stab, \skank, \organ], lows = [\bass, \growl, \mid];
			var busy = { |a, b|
				var fa = stp.(a, 0), fb = stp.(b, 0);
				out.any { |g| ([\mute, \breakdown, \peak, \ride, \flip, \wash].includes(g[\type]) or: { g[\name] == 'sit out' })
					and: { g[\from] < fb } and: { g[\to] > fa } };
			};
			var hasMic = ((ctx[\clipCount] !? { |f| f.(\mic) }) ? 0) > 0;
			// (The lead of this pass: the horn where the preset has no melodica.)
			var leadV = if((get.(\x_melodica) ? 0) > 0) { \melodica } { \horn };
			// (`side`: a relay's two voices have a side each, -1 the first's
			// and 1 the second's, which the sequencer places by
			// `x_relay_sides`. It is the gesture's `b`.)
			var reveal = { |v, a, f, t, side|
				var g = (type: \reveal, name: if(v == \micinst) { \voice } { if(v == \perc) { 'hand drums' } { v } }, voice: v, a: a, from: stp.(f, 0), to: stp.(t, 0));
				if(side.notNil) { g[\b] = side };
				out.add(g);
			};
			var ride = { |name, who, depth, shape, f, t|
				out.add((type: \ride, name: name, voices: who, depth: depth, shape: shape, from: f, to: t));
			};
			var longDrops = {
				out.select { |g| [\mute, \breakdown].includes(g[\type]) and: { g[\name] != \clearsub } and: { g[\name] != \intro } and: { g[\name] != 'intro layers' }
					and: { (g[\to] - g[\from]) >= 64 } and: { g[\to] <= stp.(washStart - 8, 0) } }.asArray.sort { |a, b| (a[\to] < b[\to]) or: { (a[\to] == b[\to]) and: { a[\from] < b[\from] } } };
			};
			// Plot twists (`x_plot_twist`): the dial is the odds that a
			// track has one, and it has one only. Four numbers.
			//   the fakeout   the main drop (a breakdown's, or the long
			//        drop nearest three fifths of the way through) lands a
			//        bar late, or two beats: for that long the dry band is
			//        60 dB down and what is heard is its echo
			//   the flip      for the eight bars after another long drop
			//        the drums are at half the pace (from 118 bpm up), or
			//        have a hat between every two (under it)
			//   three acts    over the middle third the echo's ping-pong
			//        and the space chopper come up (to 70% and 50% of the
			//        way from where they are to full), over the last the
			//        rough lead and the singing drums (80% and 60%)
			//   the false ending   sixteen bars before the wash, eight
			//        bars of the bass and the voice alone, then eight of
			//        everything with the lead
			if(xTwist > 0) {
				var rt = rngMake.((sSeed * 101.0) + 5413), z = 4.collect { rt.value };
				if(z[0] < xTwist) {
					var endBar = (out.select { |g| g[\name] == \outro }.collect { |g| g[\from] div: 16 } ++ [washStart]).minItem;
					var longs = longDrops.value, kind = ix.(z[1], 4);
					var main = longs.detect { |g| g[\type] == \breakdown } ? if(longs.notEmpty) { longs[(longs.size * 0.6).floor.asInteger.min(longs.size - 1)] } { nil };
					var other = longs.detect { |g| g !== main };
					if((kind == 0) and: { main.isNil }) { kind = 3 };
					if((kind == 1) and: { other.isNil }) { kind = 2 };
					// (The false ending has its sixteen bars to itself, before
					// the outro where there is one and else before the wash:
					// not where a breakdown or its peak is, and the drops that
					// fall there are taken out.)
					if((kind == 3) and: { (endBar < 48) or: { out.any { |g| [\breakdown, \peak, \ride, \flip].includes(g[\type])
						and: { g[\from] < stp.(endBar, 0) } and: { g[\to] > stp.(endBar - 16, 0) } } } }) { kind = if(main.notNil) { 0 } { 2 } };
					switch(kind,
						// (Eli, 2026-12-31, q262 and q291: "there was a brief bass
						// hit on the one at the front of that section and it
						// sounded weird". The whole band, the bass with it, and
						// down from the first step: shape 3 came down over a step
						// and let the one through. From a step before it, since a
						// strip's ride takes 60 ms to close.)
						0, { ride.('fakeout drop', voices, -60, 4, main[\to] - 1, main[\to] + if(z[2] < 0.5) { 16 } { 8 }) },
						1, {
							var fast = riddim[\bpm] >= 118;
							out.add((type: \flip, name: if(fast) { 'half-time flip' } { 'double-time flip' }, mode: if(fast) { 1 } { 2 },
								from: other[\to], to: (other[\to] + 128).min(stp.(washStart, 0))));
						},
						2, {
							var a2 = ((washStart / 3 / 4).round * 4).asInteger, a3 = ((washStart * 2 / 3 / 4).round * 4).asInteger;
							[['echo.pingpong', 0.7, 'second act: ping-pong echo'], [\x_space_chop, 0.5, 'second act: chopped space']].do { |e|
								out.add((type: \swell, name: e[2], key: e[0], top: e[1], from: stp.(a2, 0), to: stp.(a3, 0))) };
							[[\x_lead_rough, 0.8, 'third act: rough lead'], [\x_resonator, 0.6, 'third act: singing drums']].do { |e|
								out.add((type: \swell, name: e[2], key: e[0], top: e[1], from: stp.(a3, 0), to: stp.(washStart, 0))) };
						},
						3, {
							var b = endBar - 16;
							out = out.reject { |g| (g[\type] == \mute) and: { g[\from] < stp.(endBar, 0) } and: { g[\to] > stp.(b, 0) } }.asList;
							ride.('false ending', voices.reject { |v| lows.includes(v) }, -40, 3, stp.(b, 0), stp.(b + 8, 0));
							reveal.(\micinst, z[3], b, b + 8);
							reveal.(leadV, z[3], b + 8, b + 16);
						}
					);
				};
			};
			// Spotlights (`x_spotlight`): at an eight-bar line from the
			// sixteenth bar on, at 35% of the dial, twice a track at the
			// most and sixteen bars apart, where no drop, breakdown or
			// other move of this pass is. Three numbers a line. For four
			// or eight bars: the bass and the voice (the drums and the
			// chords 30 dB down, and the voice let in); the drums and the
			// lead (the chords and the bass 24 dB down, the lead let in);
			// the skeleton (the snare, the chords and the bass 30 dB down,
			// the voice let in); or, for two or four bars, shadows only
			// (every dry strip 32 dB down: what is heard is the echo, the
			// spring and the chamber).
			if(xSpot > 0) {
				var rs = rngMake.((sSeed * 83.0) + 5209), b = 16, count = 0, cool = 12;
				while { (b + 8) <= washStart } {
					var z = 3.collect { rs.value }, kind = ix.(z[1], 4);
					var len = if(kind == 3) { if(z[2] < 0.5) { 2 } { 4 } } { if(z[2] < 0.5) { 4 } { 8 } };
					if((z[0] < (xSpot * 0.35)) and: { count < 2 } and: { b >= cool } and: { busy.(b, b + len).not }) {
						ride.(['bass and voice', 'drums and lead', \skeleton, 'shadows only'][kind],
							[[\kick, \snare, \hat, \perc] ++ chordsAll, chordsAll ++ lows, [\snare] ++ chordsAll ++ lows, voices][kind],
							[-30, -24, -30, -32][kind], 3, stp.(b, 0), stp.(b + len, 0));
						if([0, 2].includes(kind)) { reveal.(\micinst, z[2], b, b + len) };
						if(kind == 1) { reveal.(leadV, z[2], b, b + len) };
						count = count + 1;
						cool = b + len + 16;
					};
					b = b + 8;
				};
			};
			// Relays (`x_relay`): at a sixteen-bar line from the sixteenth
			// bar on, at 45% of the dial, twice a track at the most. Two
			// numbers a line. One voice has eight bars, another answers for
			// eight, they trade two bars each for eight, and both play the
			// last four. The first is your voice where there are recordings
			// and the voice as an instrument is up, and then the lead
			// answers; else the lead, and the horn answers. Whatever else
			// the script had those two doing in the twenty-eight bars goes.
			if(xRelay > 0) {
				var rr = rngMake.((sSeed * 89.0) + 5303), b = 16, count = 0, cool = 16;
				var aV = if(hasMic and: { (get.(\x_mic_inst) ? 0) > 0 }) { \micinst } { \melodica }, bV = if(aV == \micinst) { leadV } { \horn };
				// (`x_relay_wide`: where no recording has the first voice,
				// the acid line has it where that is up (1), or else the
				// vocoder as an instrument (2), and the lead answers. Those
				// two always play, so the script says where each waits.)
				var part = if(((get.(\x_relay_wide) ? 0) >= 0.5) and: { aV != \micinst }) {
					if((get.(\x_seq) ? 0) > 0) { 1 } { if((get.(\x_vocode_inst) ? 0) > 0) { 2 } { 0 } } } { 0 };
				while { (b + 28) <= washStart } {
					var z = 2.collect { rr.value };
					if((z[0] < (xRelay * 0.45)) and: { count < 2 } and: { b >= cool }) {
						if(part > 0) {
							out = out.reject { |g| (g[\type] == \reveal) and: { g[\voice] == leadV } and: { g[\from] < stp.(b + 28, 0) } and: { g[\to] > stp.(b, 0) } }.asList;
							[[8, 16], [18, 20], [22, 24]].do { |e|
								out.add((type: \hold, name: if(part == 1) { 'the acid line waits' } { 'the vocoder waits' }, mode: part,
									from: stp.(b + e[0], 0), to: stp.(b + e[1], 0)));
							};
							[[8, 16], [18, 20], [22, 24], [24, 28]].do { |e| reveal.(leadV, z[1], b + e[0], b + e[1], 1.0) };
						} {
							out = out.reject { |g| (g[\type] == \reveal) and: { [aV, bV].includes(g[\voice]) } and: { g[\from] < stp.(b + 28, 0) } and: { g[\to] > stp.(b, 0) } }.asList;
							[[aV, 0, 8], [bV, 8, 16], [aV, 16, 18], [bV, 18, 20], [aV, 20, 22], [bV, 22, 24], [aV, 24, 28], [bV, 24, 28]].do { |e|
								reveal.(e[0], z[1], b + e[1], b + e[2], if(e[0] == aV) { -1.0 } { 1.0 }) };
						};
						count = count + 1;
						cool = b + 48;
					};
					b = b + 16;
				};
			};
			// The volume story (`x_volume_story`): eight numbers a track,
			// and each of three things at odds of the dial. One layer (the
			// pad's strip, the stab, the skank, the hats or all the chords)
			// creeps in from 18 dB down over twelve or sixteen bars and is
			// then cut for four. The chords come back 7 dB for sixteen bars
			// and then the hats and hand drums do for the next sixteen. And
			// over the four bars before the band is back from a long drop
			// the echo's and the chamber's returns are pulled down, by 6 dB
			// at full, and let go on the drop.
			if(xVol > 0) {
				var rv = rngMake.((sSeed * 97.0) + 5347), z = 8.collect { rv.value };
				if(z[0] < xVol) {
					var len = if(z[1] < 0.5) { 12 } { 16 }, lines = (washStart - len - 20) div: 16;
					if(lines >= 1) {
						var b = 16 + (ix.(z[2], lines) * 16), who = [[\organ], [\stab], [\skank], [\hat], chordsAll][ix.(z[3], 5)];
						ride.('creeping in', who, -18, 1, stp.(b, 0), stp.(b + len, 0));
						ride.(\cut, who, -40, 3, stp.(b + len, 0), stp.(b + len + 4, 0));
					};
				};
				if(z[4] < xVol) {
					var lines = (washStart - 48) div: 16;
					if(lines >= 1) {
						var b = 16 + (ix.(z[5], lines) * 16);
						ride.('chords back', chordsAll, -7, 0, stp.(b, 0), stp.(b + 16, 0));
						ride.('hats back', [\hat, \perc], -7, 0, stp.(b + 16, 0), stp.(b + 32, 0));
					};
				};
				if(z[6] < xVol) {
					longDrops.value.do { |g| ride.('room vacuum', [\echo, \chamber], -6 * xVol, 2, g[\to] - 64, g[\to]) };
				};
			};
			// Sitting out again (`x_sit_out`): the ones drawn with the
			// phrases are mostly cleared from around the drops (three were
			// left on a track of techno), so more are placed here, where
			// they stay: at an eight-bar line from the eighth bar on, at
			// 30% of the dial, where nothing of this pass and no drop is,
			// for four or eight bars, eight bars apart. Three numbers a line.
			{
				var xSit2 = get.(\x_sit_out) ? 0;
				if(xSit2 > 0) {
					var rs2 = rngMake.((sSeed * 103.0) + 5477), b = 8, cool = 8;
					while { (b + 8) <= washStart } {
						var z = 3.collect { rs2.value }, len = [4, 8][ix.(z[2], 2)];
						if((z[0] < (xSit2 * 0.3)) and: { b >= cool } and: { busy.(b - 4, b + len + 4).not }) {
							out.add((type: \recede, name: 'sit out', voices: [[\hat], chordsAll, [\snare], [\hat, \snare], [\skank, \organ], [\stab]][ix.(z[1], 6)],
								depth: -40, from: stp.(b, 0), to: stp.(b + len, 0)));
							cool = b + len + 8;
						};
						b = b + 8;
					};
				};
			}.value;
		}.value;

		// Wash out, then the airlock: the band is gone and the echo is left
		// turning until the next riddim comes in under it.
		// Mix (`x_mix`): in place of them, the way out into the next track
		// with the band going; and at the top, the way in from the last.
		if(riddim[\mixOut].notNil) {
			var m = riddim[\mixOut];
			out.add((type: \mixout, name: ("mix out: " ++ mixNames[m[\kind].min(4)]).asSymbol, val: m[\kind], from: stp.(washStart, 0), to: stp.(total, 0)));
		} {
			out.add((type: \wash, name: \washout, from: stp.(washStart, 0), to: stp.(total, 0)));
			out.add((type: \airlock, name: \airlock, from: stp.(total, 0), to: stp.(riddim[\bars], 0)));
		};
		if(riddim[\mixIn].notNil) {
			// (The echo is let down over half the bars; the rest take all.)
			var m = riddim[\mixIn], len = (if(m[\kind] == 3) { m[\bars] div: 2 } { m[\bars] }).min(washStart).max(1);
			out.add((type: \mixin, name: ("mix in: " ++ mixNames[m[\kind].min(4)]).asSymbol, val: m[\kind], from: 0, to: stp.(len, 0)));
		};
		out.asArray;
	};

	// The names of the dub drops a build may lead out of: the sub's own
	// return too from half the dub hand (`x_dub_build`), and the intro.
	secNamesNow = { if((get.(\x_dub_build) ? 0) >= 0.5) { [\bassdrop, \bassroom, \drumsonly, \intro, \subout] } { [\bassdrop, \bassroom, \drumsonly, \intro] } };
	// The targets of a script, of its breakdowns and its dub drops of four
	// bars or more: what a build leads out of (see `buildAt`).
	candsOf = { |riddim, bds, secs, withManual|
		var raw = [\x_snare_build, \x_build_filter, \x_pitch_riser, \x_drop_gap, \x_drop_impact].collect { |k| get.(k) ? 0 };
		var any = raw.any { |x| x > 0 }, life = lifeEnd.(riddim), cands = List.new;
		if(withManual) {
			manualBuilds.do { |m|
				cands.add((from: m[\from], to: m[\to], buildFrom: m[\to] - 64, peakTo: (m[\to] + 128).min(life), isFloor: true,
					manual: true, demo: m[\demo], voices: floorVoices, flavor: 0, intro: false));
			};
		};
		if(isAuto.()) {
			bds.do { |g|
				cands.add((from: g[\from], to: g[\to], buildFrom: g[\buildFrom], peakTo: (g[\to] + 256).min(life), isFloor: true,
					manual: false, demo: false, voices: g[\voices], flavor: g[\flavor], intro: false));
			};
			if(any) {
				secs.do { |g|
					// (Not within sixteen bars of a breakdown.)
					if((g[\to] < life) and: { bds.every { |b| (g[\to] <= (b[\from] - 256)) or: { g[\from] >= (b[\to] + 256) } } }) {
						cands.add((from: g[\from], to: g[\to], buildFrom: g[\to] - 64,
							peakTo: if(raw[4] > 0) { (g[\to] + 128).min(life) } { g[\to] }, isFloor: false,
							manual: false, demo: false, voices: [], flavor: 0, intro: g[\name] == \intro));
					};
				};
			};
		};
		cands;
	};
	// The track's main drop, of its targets: the step the band is back on.
	// With breakdowns it is the last one that still has 24 bars of track
	// after it, or the last. Without, the longest dub drop a build leads
	// out of, and of equals the one nearest three fifths of the way
	// through. The intro is never it. With Arc at a half or more (`arc`)
	// it is the dub drop nearest three fifths of the way whatever its
	// length: the one the Arc pass of the script chose by the same rule,
	// lengthened where it could, and cleared the bars before. (The longest
	// was once taken here too, and a long sub-out early in the track then
	// had the riser and the new bass while Arc pointed at another drop.)
	mainOf = { |ts, life, arc = false|
		var bds = ts.select { |c| c[\isFloor] and: { c[\manual].not } };
		if(bds.notEmpty) {
			var tos = bds.collect { |c| c[\to] }.asArray.sort, ok = tos.reverse.detect { |to| (to + 384) <= life };
			ok ? tos.last;
		} {
			var aim = (life * 0.6).floor.asInteger, best = nil;
			ts.do { |c|
				if(c[\manual].not and: { c[\intro].not }) {
					if(best.isNil) { best = c } {
						var lc = c[\to] - c[\from], lb = best[\to] - best[\from], dc = (c[\to] - aim).abs, db = (best[\to] - aim).abs;
						if(arc) {
							if(dc < db) { best = c };
						} {
							if((lc > lb) or: { (lc == lb) and: { (dc < db) or: { (dc == db) and: { c[\to] < best[\to] } } } }) { best = c };
						};
					};
				};
			};
			if(best.isNil) { nil } { best[\to] };
		};
	};
	// Remove the drops (`mute` gestures) that `pred` picks, and what the
	// script hung on each: the clean return of a sub, the strike on its
	// return, the siren, the brake and its feed, the catch, the freeze,
	// the drone and the hand drums over it, and a sweep or a runaway moved
	// onto its return. Answers a List.
	removeDrops = { |out, pred|
		var gone = out.select { |g| (g[\type] == \mute) and: { g[\name] != \clearsub } and: { pred.(g) } }.collect { |g| [g[\from], g[\to]] };
		if(gone.isEmpty) { out } {
			out.reject { |g|
				gone.any { |d|
					var from = d[0], to = d[1];
					switch(g[\type],
						\mute, { ((g[\from] == from) and: { g[\to] == to } and: { g[\name] != \clearsub }) or: { (g[\name] == \clearsub) and: { g[\from] == to } } },
						\strike, { g[\from] == to },
						\catchcut, { g[\from] == to },
						\brake, { g[\to] == to },
						\auxcatch, { g[\to] == to },
						\freeze, { g[\to] == to },
						\sweep, { (g[\to] == to) and: { g[\name].asString.endsWith("into the return") } },
						\runaway, { (g[\to] == to) and: { g[\name].asString.endsWith("into the return") } },
						\throw, { (g[\name] == 'brake feed') and: { g[\to] == (to - 12) } },
						\reveal, { ((g[\name] == \siren) and: { g[\to] == to })
							or: { [\drone, 'hand drums'].includes(g[\name]) and: { g[\from] == from } and: { g[\to] <= to } } },
						{ false });
				};
			}.asList;
		};
	};
	// Where a bar stands in the track's story, of a list of targets. Each
	// target makes its choices out of its one number, as a build does.
	// Switch-up and Triplet drop are the share of drops that get the
	// thing, and the main drop gets it first: its odds are twice the dial,
	// a lesser drop's twice the dial less one. The second phrase stays for
	// the peak (sixteen bars after a floor is cut, eight after a dub drop)
	// and from there until the plan's chapter ends. The triplets are four
	// bars after the main drop and two after another.
	storyOf = { |ts, riddim, bar|
		var xSw = get.(\x_switch) ? 0, xTr = get.(\x_drop_trip) ? 0, life = lifeEnd.(riddim), mainTo = mainOf.(ts, life, (get.(\x_arc) ? 0) >= 0.5);
		var st = (on: true, mainTo: mainTo, sw: nil, trip: false, tripFirst: false, intro: false, outro: false, eb: nil, half: false);
		var plan = riddim[\plan], chap = { |b| if(plan.isNil) { nil } { plan[(b div: 8).clip(0, plan.size - 1)][\chap] } }, best = nil;
		// The bass comes back on the echo's rhythm (`x_echo_bass`; "New
		// ground", batch 6): a share of the dub drops of four bars or more
		// equal to the dial, each by its one number, and only where the
		// script threw something into the echo in the two bars before the
		// band is back, so that the rhythm the bass takes up is one that
		// was just heard in the repeats. It is read from the script and
		// never from the sound. For the eight bars after the drop; such a
		// drop has no second phrase from Switch-up. Not a breakdown's drop,
		// and not the intro's.
		var xEb = get.(\x_echo_bass) ? 0, xHf = get.(\x_half_drop) ? 0;
		var hbOf = { |to| rngMake.(((riddim[\scriptSeed] ? riddim[\seed]) * 71.0) + 4817 + (to * 7919.0)).value };
		var ebAt = { |to| (xEb > 0) and: { ((hbOf.(to) * 47.3) % 1) < xEb }
			and: { secList.any { |g| (g[\to] == to) and: { g[\name] != \intro } } }
			and: { script.any { |g| (g[\type] == \throw) and: { g[\key].asString.endsWith("throw_echo") } and: { g[\from] >= (to - 32) } and: { g[\from] < to } } } };
		if((xEb > 0) and: { riddim[\catalog].isNil }) {
			secList.do { |g|
				var tb = g[\to] div: 16;
				if((g[\to] < life) and: { bar >= tb } and: { bar < (tb + 8) } and: { ebAt.(g[\to]) }) { st[\eb] = tb };
			};
		};
		if((xSw > 0) or: { xTr > 0 } or: { xHf > 0 }) {
			ts.do { |c|
				var tb = c[\to] div: 16;
				if(c[\intro].not and: { bar >= tb } and: { c[\to] < life }) {
					var main = c[\manual] or: { mainTo == c[\to] };
					var hb = rngMake.(((riddim[\scriptSeed] ? riddim[\seed]) * 71.0) + 4817 + (c[\to] * 7919.0)).value;
					var odds = { |x| if(main) { (2 * x).min(1) } { ((2 * x) - 1).max(0) } };
					var hold = if(c[\manual]) { 8 } { if(c[\isFloor]) { 16 } { 8 } };
					if((xTr > 0) and: { ((hb * 67.3) % 1) < odds.(xTr) } and: { bar < (tb + if(main) { 4 } { 2 }) }) {
						st[\trip] = true;
						if(bar == tb) { st[\tripFirst] = true };
					};
					if((xSw > 0) and: { ((hb * 83.1) % 1) < odds.(xSw) } and: { chap.(tb).notNil }
							and: { (bar < (tb + hold)) or: { c[\manual].not and: { chap.(bar) == chap.(tb) } } }
							and: { best.isNil or: { tb > best } } and: { c[\isFloor] or: { ebAt.(c[\to]).not } }) { best = tb };
					// Half-time drops (`x_half_drop`; "New ground", batch 8):
					// a share of the drops, drawn as Switch-up's are, after
					// which the drums play at half their pace for the peak
					// (or, under a break that is not at double time, twice).
					if((xHf > 0) and: { ((hb * 53.3) % 1) < odds.(xHf) } and: { bar < (tb + hold) }) { st[\half] = true };
				};
			};
			if(best.notNil) {
				var k = chap.(best);
				if(k.notNil and: { k < (riddim[\switches] ? []).size }) { st[\sw] = k };
			};
		};
		st;
	};
	// Key change (`x_key`; "New ground", batch 1, in spec.md): the key a bar
	// is in, in semitones from the riddim's own, of a list of targets. The
	// band comes back from a drop in another key. A share of the drops equal
	// to the dial draw a change, the main drop first, as Switch-up's do, each
	// out of its one number, so it is the same on every hearing; and since
	// it is worked out from the script and the bar and nothing remembered,
	// joining half way lands in the right key.
	//   The move (`x_key_move`): up a tone at 0, up a minor third at a half,
	// up a fourth at 1; between two the drop's own number picks.
	//   The sub: the riddim's root was drawn between the lowest note the sub
	// is allowed and A1. The move is up where the new root is at or under
	// B1; otherwise the same move an octave down, where that is at or over
	// the lowest note; otherwise the next smaller move. (Up a tone always
	// fits a root the generator drew.)
	//   How long: until the next drop that draws a change. From another key
	// that one goes home half the time and moves again the other half (home
	// too where the move it drew is the key it is in), so the band is never
	// further than a fourth from home. The wash and the airlock are in
	// whatever key the last drop left.
	//   A build asked for by hand is played as a main drop: its change lasts
	// its eight bars of peak, and from the key it found it goes home if it
	// drew that key again.
	//   The desk decides ("New ground", batch 6). The brake decides the key
	// (`x_brake_key`): a share of the script's tape brakes equal to the dial,
	// each by its one number, have the band come back in the key the brake
	// landed in: down, by a move read from the brake's `bend` (1 to 2: a
	// tone under a third of the way, a minor third to two thirds, a fourth
	// above). The sub, the other way up from the rule above: down where the
	// new root is at or over the lowest note; otherwise the same move an
	// octave up, where that is at or under B1; otherwise the next smaller
	// move, and then the next larger (D1 and Eb1 have no tone down that
	// fits, and take the minor third or the fourth an octave up). From a key
	// that is up, a brake is the way home; from one that is down it goes
	// home half the time. A braked drop this dial takes is decided here and
	// not by `x_key`. It is read from the script, as everything here is.
	//   The held chord leads the key (`x_hold_key`): the share of `x_key`'s
	// changes at a dub drop (not a breakdown's) that the cloud leads: see
	// `desired`. It changes how a key change is brought in, not how many
	// there are.
	//   Answers the key, and the last change before the bar: the step it
	// fell on, the key before and after, and who led it (`\drop`, `\brake`,
	// `\hold`).
	keyWalk = { |ts, riddim, bar, brakes|
		var xK = get.(\x_key) ? 0, xBK = get.(\x_brake_key) ? 0, xHK = get.(\x_hold_key) ? 0, key = 0, last = nil;
		if(((xK > 0) or: { xBK > 0 }) and: { riddim[\root].notNil }) {
			var life = lifeEnd.(riddim), mainTo = mainOf.(ts, life, (get.(\x_arc) ? 0) >= 0.5);
			var dial = (get.(\x_key_move) ? 0).clip(0, 1), root = riddim[\homeRoot] ? riddim[\root];
			var low = ctx[\band][\lowest].cpsmidi.ceil.asInteger;
			var fit = { |i| var sm = [2, 3, 5][i]; if((root + sm) <= 35) { sm } { if((root + sm - 12) >= low) { sm - 12 } { nil } } };
			var fitDown = { |i| var sm = [2, 3, 5][i]; if((root - sm) >= low) { sm.neg } { if((root - sm + 12) <= 35) { 12 - sm } { nil } } };
			var hbOf = { |to| rngMake.(((riddim[\scriptSeed] ? riddim[\seed]) * 71.0) + 4817 + (to * 7919.0)).value };
			// [the move in semitones or nil, a number for "home or on"].
			var draw = { |c, main|
				var hb = hbOf.(c[\to]);
				if(((hb * 91.7) % 1) < if(main) { (2 * xK).min(1) } { ((2 * xK) - 1).max(0) }) {
					var i = ((dial * 2) + 0.01 + (((hb * 59.9) % 1) * 0.98)).floor.asInteger.clip(0, 2), sm = nil;
					while { sm.isNil and: { i >= 0 } } { sm = fit.(i); i = i - 1 };
					[sm, (hb * 43.3) % 1];
				} { [nil, 0] };
			};
			var brakeDraw = { |g|
				var hb = hbOf.(g[\to]);
				if(((hb * 37.9) % 1) < xBK) {
					var i0 = (((g[\bend] ? 1) - 1) * 3).floor.asInteger.clip(0, 2), sm = nil;
					[i0, i0 - 1, i0 - 2, i0 + 1, i0 + 2].do { |i| if(sm.isNil and: { i >= 0 } and: { i <= 2 }) { sm = fitDown.(i) } };
					[sm, (hb * 43.3) % 1];
				} { [nil, 0] };
			};
			var isUp = { |k| [2, 3, 5].includes(k % 12) };
			var past = ts.select { |c| c[\intro].not and: { c[\to] < life } and: { bar >= (c[\to] div: 16) } };
			// [the step, the target or nil, the brake or nil], in time.
			var evs = past.select { |c| c[\manual].not }.asArray.collect { |c| [c[\to], c, nil] };
			if(xBK > 0) {
				(brakes ? []).do { |g|
					if((g[\to] < life) and: { bar >= (g[\to] div: 16) }) {
						var at = evs.detect { |ev| ev[0] == g[\to] };
						if(at.notNil) { at[2] = g } { evs = evs.add([g[\to], nil, g]) };
					};
				};
			};
			evs.sort { |a, b| a[0] < b[0] }.do { |ev|
				var c = ev[1], g = ev[2], was = key, by = nil;
				var d = if(g.notNil) { brakeDraw.(g) } { [nil, 0] };
				if(d[0].notNil) {
					key = if(key == 0) { d[0] } { if(isUp.(key) or: { d[1] < 0.5 } or: { d[0] == key }) { 0 } { d[0] } };
					by = \brake;
				} {
					if(c.notNil) {
						d = draw.(c, mainTo == c[\to]);
						if(d[0].notNil) {
							key = if(key == 0) { d[0] } { if((d[1] < 0.5) or: { d[0] == key }) { 0 } { d[0] } };
							by = if((xHK > 0) and: { c[\isFloor].not } and: { ((hbOf.(c[\to]) * 31.7) % 1) < xHK }) { \hold } { \drop };
						};
					};
				};
				if(by.notNil and: { key != was }) { last = (to: ev[0], was: was, key: key, by: by) };
			};
			past.select { |c| c[\manual] and: { bar < ((c[\to] div: 16) + 8) } }.do { |c|
				var d = draw.(c, true);
				if(d[0].notNil) { key = if(d[0] == key) { 0 } { d[0] } };
			};
		};
		(key: key, last: last);
	};
	keyOf = { |ts, riddim, bar, brakes| keyWalk.(ts, riddim, bar, brakes)[\key] };

	// Where a riddim's wash begins, in sixteenths: nothing of a build
	// happens from there on.
	// (Or the way out into the next track, `x_mix`, where the wash was.)
	lifeEnd = { |riddim|
		var total = riddim[\bars] - (riddim[\airlock] ? 0);
		(total - (riddim[\mixOut] !? { |m| m[\bars] } ? 8).min(total div: 4)) * 16;
	};
	// Whether a mix's gesture has a strip cut at step n (`x_mix`).
	//   The drum bridge (1): on the way out the bass is gone at once and
	// the chords after two bars (they are thrown into the echo for those
	// two), so that the last bars are the drums and the hand drums alone,
	// in no key; on the way in the drums are there from the one, the
	// chords from half way and the bass at the end.
	//   The echo over the beat (3): on the way out the bass leaves half
	// way and the chords at three quarters, into an echo that is held; on
	// the way in nothing pitched plays until the echo has been let down.
	//   The stop and jump (4): the last half bar is silence with the echo
	// ringing in it. (Build and drop, 2, is a build: `buildAt` has its
	// cuts.)
	//   (The tease, `x_mix_tease`: in the bridge's last bars the strip of
	// the next track's hook is let through.)
	// Where the tease begins in a way out: its last four bars, or its
	// last half where it has fewer than eight.
	teaseFrom = { |g| g[\to] - ((((g[\to] - g[\from]) div: 32).clip(1, 4)) * 16) };
	mixMute = { |g, voice, n|
		var x = (n - g[\from]) / (g[\to] - g[\from]).max(1);
		var teased = (g[\voice] == voice) and: { n >= teaseFrom.(g) };
		var bass = [\bass, \growl, \mid].includes(voice), chord = [\stab, \skank, \organ].includes(voice);
		var vis = [\melodica, \sigh, \siren, \horn, \drone].includes(voice), tune = chord or: { vis };
		if(g[\type] == \mixout) {
			switch(g[\val],
				1, { bass or: { vis and: { teased.not } } or: { chord and: { (n - g[\from]) >= 32 } } },
				3, { (bass and: { x >= 0.5 }) or: { tune and: { x >= 0.75 } } },
				4, { (g[\to] - n) <= 8 },
				{ false });
		} {
			switch(g[\val],
				1, { bass or: { tune and: { x < 0.5 } } },
				3, { bass or: { tune } },
				{ false });
		};
	};
	noBuild = (main: false, small: false, active: false, xd: 0, inThrow: false, throwSpring: false, inBreak: false, inBuild: false, inGap: false, inPeak: false, breakProg: 0, buildProg: 0,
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
		var mainTo;
		if(riddim.isNil or: { manualBuilds.isEmpty and: { auto.not or: { bdList.isEmpty and: { mixList.isEmpty } and: { any.not } } } }) { noBuild } {
			life = lifeEnd.(riddim);
			cands = if(n < life) { candsOf.(riddim, bdList, if(xd >= 0.5) { subList } { secList }, true) } { [] };
			mainTo = mainOf.(cands, life, (get.(\x_arc) ? 0) >= 0.5);
			// Mix (`x_mix`): build and drop is a build out of this track's
			// last bars whose drop is the next track's first step, and
			// that track (and one come into by a stop and jump) begins on
			// a drop with its peak. The kick plays through the build: the
			// beat does not stop. With every build dial at rest they are
			// the builds a hand's button plays. (The way out is after the
			// track's life: where the wash was.)
			if((n < ((riddim[\bars] - (riddim[\airlock] ? 0)) * 16)) and: { auto }) {
				mixList.do { |g|
					var c = if(g[\type] == \mixout) {
						(from: g[\from], to: g[\to], buildFrom: (g[\to] - 64).max(g[\from]), peakTo: g[\to])
					} { (from: (g[\to] - g[\from]).neg, to: 0, buildFrom: -64, peakTo: 128.min(life)) };
					c.putAll((isFloor: true, manual: false, demo: any.not, voices: [\bass, \growl, \mid], flavor: 0, intro: false, mix: true));
					cands = [c] ++ cands.asArray;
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
				// Once a track (`x_once`): a build that is not the main
				// drop's is, on a share of them equal to the dial, a small
				// one: the filter build at half its depth, no climbing
				// tone, a breath of half a beat with nothing alone in it;
				// and in the sequencer the roll without its ending, the
				// noise riser and the crash down.
				var main = c[\manual] or: { c[\mix] == true } or: { c[\intro].not and: { mainTo == c[\to] } };
				var xOnce = get.(\x_once) ? 0, small = main.not and: { xOnce > 0 } and: { ((hb * 47.9) % 1) < xOnce };
				// The breath: half a beat, a beat, or at the top of the dial
				// two beats before the return of a long one.
				var gap0 = case { xg <= 0 } { 0 } { xg < 0.35 } { 2 } { xg < 0.75 } { 4 }
					{ if((lenBars >= 8) and: { ((hb * 61.7) % 1) < 0.6 }) { 8 } { 4 } };
				var gap = if(small) { gap0.min(2) } { gap0 };
				var inBreak = t.notNil and: { n >= c[\from] } and: { n < c[\to] };
				var inGap = inBreak and: { n >= (c[\to] - gap) };
				// The dub hand's throw: on a share of the targets, the
				// last beat before the breath goes into the echo.
				var inThrow = inBreak and: { xd > 0 } and: { ((hb * 29.3) % 1) < xd } and: { n >= (c[\to] - gap - 4) } and: { n < (c[\to] - gap) };
				var cue = 0;
				if(small) { xf = xf * 0.5 };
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
					hb: hb, xs: xs, xf: xf, xp: if(small) { 0 } { raw[2] }, xg: xg, xi: xi, main: main, small: small,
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
		// (The echo's three sixteenths are the riddim's own; under the tempo
		// lift, `x_lift`, they are this part of the track's.)
		var out = IdentityDictionary.new, stepDur = seq.echoDur(n) ? (60 / riddim[\bpm] / 4);
		var v = varsAt.(riddim, start, n div: 16), active = List.new;
		// Beatless (`x_beatless`, the sequencer's): a throw of a drum that
		// is out for its line of sixteen bars is not thrown.
		var drumOut = { |key| ((get.(\x_beatless) ? 0) > 0) and: { ["kick", "snare", "hat"].includesEqual(key.asString.split($.)[0]) }
			and: { (ctx[\beatlessAt] !? { |f| f.(riddim, n div: 16) }) ? false } };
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
			// And the phasers, the tunnel, the cloud, the ring modulator,
			// the chorus and the second head, where a hand has them up: up
			// to 40% either way, each on a slow noise of its own. One that
			// is off stays off.
			wanderKeys.do { |wk|
				if(wanderOn.(wk[0])) {
					out[wk[0]] = (lend.(wk[0]) * (1 + (colour * 0.8 * (noise.(seed, wk[1], bar) - 0.5)))).clip(0.03, 1).round(0.01);
				};
			};
			// The phasers' speed, with any of the three up: from half to
			// twice where the hand left it.
			if([\x_phase_hat, \x_phase_chords, \x_phase_echo].any { |k| wanderOn.(k) }) {
				out[\x_phase_rate] = (lend.(\x_phase_rate) * (2 ** (colour * 2 * (noise.(seed, 20, bar) - 0.5)))).clip(0.03, 2).round(0.01);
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
		out['cloud.shift'] = 0;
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
					\throw, { if(drumOut.(g[\key]).not) { out[g[\key]] = 1 } },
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
					// A swell: the dial rides up from where it is, by the
					// square of the way, to `top` of the way from where the
					// hand left it to full, and drops back.
					\swell, {
						var b = lend.(g[\key]), cur = out[g[\key]] ? b;
						out[g[\key]] = lerp.(cur, cur.max(b + ((1 - b) * g[\top])), x.squared).round(0.01);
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
					// (Story 2.0: the dry sound of some strips down, their
					// sends left alone.)
					\ride, {
						var env = switch(g[\shape], 0, { (x * 4).min((1 - x) * 4).min(1) }, 1, { 1 - (x / 0.8).min(1) }, 2, { x }, 4, { ((1 - x) * 64).min(1) },
							{ (x * 16).min((1 - x) * 64).min(1) });
						g[\voices].do { |vc|
							var k = (vc ++ ".ride").asSymbol;
							out[k] = out[k].min((g[\depth] * env).round(0.5));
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
						// Every voice out for the last quarter, or for that
						// share of a quarter that Gap between tracks keeps.
						if(x >= (1 - (0.25 * (get.(\feel_gap) ? 1).clip(0, 1)))) {
							voices.do { |vc| out[(vc ++ ".mute").asSymbol] = 1 };
							out['echo.runaway'] = 1;
						};
					},
					\arrive, { out['echo.fb'] = lerp.(0.94, out['echo.fb'], x * x).round(0.02) },
					// Mix (`x_mix`): the cuts are `mixMute`'s. Besides them:
					\mixout, {
						var left = g[\to] - n, fbWas = out['echo.fb'], xEcho = (get.(\x_mix_echo) ? 0).clip(0, 1);
						voices.do { |vc| if(mixMute.(g, vc, n)) { out[(vc ++ ".mute").asSymbol] = 1 } };
						switch(g[\val],
							// The bridge: the chords go into the echo for
							// their two bars, and over the second half the
							// mix's high-pass climbs to 300 Hz. It lets go
							// a step before the next track's first, which
							// is the time the filter takes to come down.
							1, {
								if((n - g[\from]) < 32) { out['stab.throw_echo'] = 1; out['skank.throw_echo'] = 1 };
								if((x >= 0.5) and: { left > 1 }) { out[\bus_sweep] = (60 * (5 ** (((x - 0.5) * 2) ** 1.35))).round(1) };
							},
							// The echo over the beat: what plays a tune
							// goes further into the returns and the echo is
							// held, as in the wash; the drums stay dry.
							3, {
								sendKeys.do { |sk|
									var name = sk[0].asString;
									if(name.beginsWith("snare").not and: { name.beginsWith("hat").not }) { out[sk[0]] = lerp.(out[sk[0]], -8, (x * 2).min(1)).round(1) };
								};
								out['echo.fb'] = lerp.(out['echo.fb'], out['echo.fb'].max(0.9), (x * 2).min(1)).round(0.02);
							},
							// The stop and jump: the high-pass climbs to
							// 500 Hz over the two bars before the stop, the
							// last beat before it is thrown into the echo,
							// and the echo rings through the half bar.
							4, {
								if((left > 8) and: { left <= 40 }) { out[\bus_sweep] = (60 * ((500 / 60) ** (((40 - left) / 32) ** 1.35))).round(1) };
								if((left > 8) and: { left <= 12 }) { ['snare.throw_echo', 'stab.throw_echo', 'skank.throw_echo'].do { |k| out[k] = 1 } };
								if(left <= 12) { out['echo.fb'] = out['echo.fb'].max(0.8) };
							});
						// More echo over a mix (`x_mix_echo`; Eli, 2027-01-01:
						// "a bit of an increase in echo just to help cover
						// up the transition"), whatever its kind. On the
						// way out the echo's feedback climbs over the first
						// half to 0.55 at the least and 0.9 at the most, and
						// the last beat's snare and hat are thrown into it
						// (from half the dial, the last beat of every fourth
						// bar too); on the way in it is let down.
						if(xEcho > 0) {
							var top = fbWas.max(0.55 + (0.35 * xEcho));
							out['echo.fb'] = out['echo.fb'].max(lerp.(fbWas, top, (x * 2).min(1)).round(0.02));
							if((g[\val] != 4) and: { (left <= 4) or: { (xEcho >= 0.5) and: { ((n - g[\from]) % 64) >= 60 } } }) {
								out['snare.throw_echo'] = 1; out['hat.throw_echo'] = 1;
							};
						};
					},
					\mixin, {
						var fbWas = out['echo.fb'], xEcho = (get.(\x_mix_echo) ? 0).clip(0, 1);
						voices.do { |vc| if(mixMute.(g, vc, n)) { out[(vc ++ ".mute").asSymbol] = 1 } };
						// (The echo let down under the next track's drums.)
						if(g[\val] == 3) { out['echo.fb'] = lerp.(0.9, out['echo.fb'], x * x).round(0.02) };
						// (And with `x_mix_echo`, from where the way out left it.)
						if(xEcho > 0) { out['echo.fb'] = out['echo.fb'].max(lerp.(fbWas.max(0.55 + (0.35 * xEcho)), fbWas, x * x).round(0.02)) };
					},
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
		// The desk decides ("New ground", batch 6). The held chord leads the
		// key (`x_hold_key`): at a key change it leads (see `keyWalk`), the
		// cloud stops listening for the bar before the drop, so that it holds
		// the chord, and over the second half of that bar what it holds is
		// slid to the new key (`cloud.shift`, in semitones, the nearest way
		// round); the band comes back under it, and a bar later the cloud is
		// let go and emptied. With the cloud down (`x_cloud`) nothing is
		// heard of it. And the brake that decides the key (`x_brake_key`) is
		// named for the panel, from its bar to the bar after.
		if(((get.(\x_brake_key) ? 0) > 0) or: { ((get.(\x_hold_key) ? 0) > 0) and: { (get.(\x_key) ? 0) > 0 } }) {
			var bar = n div: 16, ts = candsOf.(riddim, bdList, if((get.(\x_dub_build) ? 0) >= 0.5) { subList } { secList }, true);
			var next = keyWalk.(ts, riddim, bar + 1, brakeList)[\last], w = nil, before = false;
			if(next.notNil and: { next[\to] == ((bar + 1) * 16) }) { w = next; before = true } {
				var now = keyWalk.(ts, riddim, bar, brakeList)[\last];
				if(now.notNil and: { now[\to] == (bar * 16) }) { w = now };
			};
			if(w.notNil) {
				if(w[\by] == \hold) {
					var d = ((w[\key] - w[\was] + 6) % 12) - 6;
					active.add('held chord leads the key');
					out['cloud.freeze'] = 1;
					out['cloud.shift'] = if(before) { (d * ((((n % 16) / 16) - 0.5) * 2).clip(0, 1)).round(0.25) } { d };
				};
				if(w[\by] == \brake) {
					active.add(if(w[\key] == 0) { 'the brake takes it home' } {
						("the brake takes it down " ++ ((10: "a tone", 9: "a minor third", 7: "a fourth")[w[\key] % 12] ? "")).asSymbol });
				};
			};
		};
		// Builds and drops: what the build at this step does to the desk.
		{
			var bi = buildAt.(riddim, n), bf = bi[\xf];
			var xRw = get.(\x_rewind) ? 0, rw = (xRw > 0) and: { (((bi[\hb] ? 0) * 71.3) % 1) < xRw } and: { bi[\small].not };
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

	// The tease (`x_mix_tease`; spec.md, "Mix between tracks";
	// `tease_into` in the browser engine's conductor.rs is the same): where
	// a track leaves by a drum bridge, the next track's first hook (the
	// first reveal of its script that is a melodica, a horn or a sigh, and
	// two bars or more) is written on the way out: which voice, its `a`,
	// and the step of the next track it begins on (`b`). The sequencer
	// plays it over the bridge's last bars (`teaseFrom`) from the next
	// track's own record, in its key, and `mixMute` lets that voice's
	// strip through there. Answers the next track, or nil where nothing is
	// teased: the dial at rest, another kind of mix, no such visitor.
	teaseInto = { |sc, riddim, start|
		var m = riddim[\mixOut], next = nil;
		if(((get.(\x_mix_tease) ? 0) > 0) and: { m.notNil } and: { m[\kind] == 1 }) {
			var end = start + ctx[\riddimSeconds].(riddim);
			var e = ctx[\schedule].(end + 1, seq.running.not);
			if(e[\riddim][\mixIn].notNil and: { (e[\start] - end).abs <= 0.5 }) {
				var hook = nil, g = sc.detect { |x| x[\type] == \mixout };
				makeScript.(e[\riddim], e[\start]).do { |x|
					if((x[\type] == \reveal) and: { [\melodica, \horn, \sigh].includes(x[\voice]) } and: { (x[\to] - x[\from]) >= 32 }
						and: { hook.isNil or: { x[\from] < hook[\from] } }) { hook = x };
				};
				if(hook.notNil and: { g.notNil }) {
					g[\voice] = hook[\voice];
					g[\a] = hook[\a];
					g[\b] = hook[\from].asFloat;
					g[\name] = (g[\name] ++ ", and the next track's " ++ hook[\voice]).asSymbol;
					next = e[\riddim];
				};
			};
		};
		next;
	};

	ensure = { |riddim, start|
		var key = [riddim[\seed], riddim[\scriptSeed], riddim[\bars], start, get.(\cond_density), get.(\cond_wetness), get.(\cond_tension), get.(\lean_on),
			(get.(\feel_sparse) ? 0).round(0.05), riddim[\feel]]
			++ [\mixIn, \mixOut].collect { |k| riddim[k] !? { |m| [m[\kind], m[\bars], m[\bpm], m[\glide]] } }
			++ [\x_bass_throw, \x_kick_throw, \x_strip_sweep, \x_recede, \x_causal, \x_news_drops,
				\x_melodica, \x_perc, \x_sigh, \x_siren, \x_brake, \x_versions, \x_horn, \x_freeze, \x_drone, \x_stutter, \x_aux_catch, \x_mc, \x_mic_more, \x_tight_drops, \x_triplets, \x_house_chords, \x_riff_busy, \x_breakdown,
				\x_break, \x_break_double, \x_break_kind, \x_break_chop, \x_rave, \x_mc_fast, \x_break_set, \x_mic_inst, \x_sit_out, \x_horn_alone, \x_spotlight, \x_relay, \x_volume_story, \x_plot_twist].collect { |k| (get.(k) ? 0).round(0.02) }
			// (What a wide relay would pair: nought with `x_relay_wide` down.)
			++ [if((get.(\x_relay_wide) ? 0) >= 0.5) { (if((get.(\x_seq) ? 0) > 0) { 1 } { 0 }) + (if((get.(\x_vocode_inst) ? 0) > 0) { 2 } { 0 }) } { 0 }]
			// (The tease: whether it is up, which is written into the script.
			// How loud is read as it plays.)
			++ [(get.(\x_mix_tease) ? 0) > 0];
		// The Story dials that write the script; and, where a pass reads
		// the script's targets, what makes a drop a target.
		var reads = ((get.(\x_arc) ? 0) > 0) or: { (get.(\x_switch) ? 0) > 0 };
		key = key ++ [\x_intro, \x_arc, \x_outro, \x_motif, \x_switch].collect { |k| (get.(k) ? 0).round(0.02) }
			++ [reads and: { [\x_snare_build, \x_build_filter, \x_pitch_riser, \x_drop_gap, \x_drop_impact].any { |k| (get.(k) ? 0) > 0 } },
				reads and: { (get.(\x_dub_build) ? 0) >= 0.5 }, if(reads) { (get.(\x_drop_trip) ? 0).round(0.02) } { 0 }]
			// The swells: the colour dial, and which of the effects are up.
			++ if((get.(\x_fx_colour) ? 0) > 0) {
				[(get.(\x_fx_colour) ? 0).round(0.02)] ++ wanderKeys.collect { |wk| wk[2].notNil and: { wanderOn.(wk[0]) } }
			} { [0] };
		if(key != scriptKey) {
			// The lean is read here and held for the life of the script:
			// it changes by the hour, and a script should not be rewritten
			// under a riddim because the sun came out.
			leanSnap = if(get.(\lean_on) > 0.5) {
				(d: get.(\lean_density), w: get.(\lean_wetness), t: get.(\lean_tension))
			} { (d: 0, w: 0, t: 0) };
			script = makeScript.(riddim, start);
			teaseNext = teaseInto.(script, riddim, start);
			scriptKey = key;
			bdList = script.select { |g| g[\type] == \breakdown };
			mixList = script.select { |g| ((g[\type] == \mixout) and: { g[\val] == 2 }) or: { (g[\type] == \mixin) and: { [2, 4].includes(g[\val]) } } };
			secList = script.select { |g| (g[\type] == \mute) and: { [\bassdrop, \bassroom, \drumsonly, \intro].includes(g[\name]) }
				and: { (g[\to] - g[\from]) >= 64 } };
			subList = script.select { |g| (g[\type] == \mute) and: { [\bassdrop, \bassroom, \drumsonly, \intro, \subout].includes(g[\name]) }
				and: { (g[\to] - g[\from]) >= 64 } };
			brakeList = script.select { |g| g[\type] == \brake };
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
				// The whole mix's high-pass lets go ahead of its step for the
				// same reason, and by more: the desk's filter takes 80 ms to
				// come down, and let go on the step it took the front off
				// the kick and the bass of the one the sweep was leading to
				// (the first 60 ms of it were 30 dB down; Eli's mark of
				// 2026-12-29, "thin": the bass came back and sounded off the
				// beat). Never by more than three quarters of a step, so
				// that it lands after the step before's own move.
				var open = (key == \bus_sweep) and: { val <= 20 } and: { (applied[key] ? 20) > 20 };
				var ahead = if(early) { 0.02 } { if(open) { 0.08.min((seq.stepDur ? 0.1) * 0.75) } { 0 } };
				applied[key] = val;
				// Not after Stop, or after the conductor is switched off.
				SystemClock.sched((when - ahead).max(0), { if((e == epoch) and: { overrides.includes(key).not }) { set.(key, val) }; nil });
			};
		};
	};

	hook = { |riddim, n, when|
		case
		{ n == \stop } {
			// Let go of everything momentary and bring the band back.
			applied.keysValuesDo { |key, val|
				if(key.asString.endsWith(".mute") or: { key.asString.contains("throw_") }
						or: { key == 'echo.runaway' } or: { key == 'cloud.freeze' } or: { key == 'cloud.shift' }) { set.(key, 0) };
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
		{ n == \remap } {
			// The time of the steps has moved under a riddim in play (a
			// dial of time, or the main drop that the lift turns on): the
			// moves on their way were timed by the old map and must not
			// land after the next step's. A Build & drop in hand stays.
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
			lastActive.collect(_.asString).join(", "),
			// Which controls are in the hand, for the board's marks.
			overrides.asArray.collect(_.asString).sort.join(","),
			// Which dials lean on this riddim (Between tracks), and how, in words.
			*((ctx[\leanInfo] !? { |f| f.value }) ? ["", ""]));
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
					set.('cloud.shift', 0);
					(voices ++ fxNames).do { |vc| set.((vc ++ ".ride").asSymbol, 0) };
				};
			});
			// The reveals in the script at step n, for the sequencer, which
			// plays the visitors' notes. None with the conductor off.
			// The tease at step n (`x_mix_tease`): the way out that has one,
			// where n is in its bars, and the next track.
			ctx[\teaseAt] = { |n|
				if(isAuto.() and: { (get.(\x_mix_tease) ? 0) > 0 } and: { teaseNext.notNil }) {
					script.detect { |g| (g[\type] == \mixout) and: { g[\voice].notNil } and: { n >= teaseFrom.(g) } and: { n < g[\to] } }
						!? { |g| [g, teaseNext, teaseFrom.(g)] };
				} { nil };
			};
			ctx[\revealsAt] = { |n|
				if(isAuto.()) { script.select { |g| (g[\type] == \reveal) and: { n >= g[\from] } and: { n < g[\to] } } } { [] };
			};
			// Story 2.0: how the drums are flipped at a step (0 not, 1 at
			// half the pace, 2 a hat between every two), and the names of
			// this pass's moves in play, for "Now playing".
			ctx[\flipAt] = { |n|
				if(isAuto.()) { (script.detect { |g| (g[\type] == \flip) and: { n >= g[\from] } and: { n < g[\to] } } !? { |g| g[\mode] }) ? 0 } { 0 };
			};
			// Whether a throw into the echo lands half a bar after step n:
			// the tape's backwards ghost (`x_tape_ghost`) starts here.
			// (`ahead` 0: one starts on this step. For the ring modulator's
			// flare, `x_listen_throws`.)
			ctx[\ghostAt] = { |n, ahead = 8|
				isAuto.() and: { script.any { |g| (g[\type] == \throw) and: { g[\name] != \feed } and: { g[\name] != 'brake feed' }
					and: { g[\key].asString.endsWith("throw_echo") } and: { (g[\from] + 1) == (n + ahead) } } };
			};
			// (A relay's waiting part, `x_relay_wide`: 1 the acid line, 2 the
			// vocoder as an instrument, 0 neither.)
			ctx[\holdAt] = { |n|
				if(isAuto.()) { (script.detect { |g| (g[\type] == \hold) and: { n >= g[\from] } and: { n < g[\to] } } !? { |g| g[\mode] }) ? 0 } { 0 };
			};
			// (Whether the wash that ends the riddim has begun.)
			ctx[\washAt] = { |n|
				isAuto.() and: { script.any { |g| (g[\type] == \wash) and: { n >= g[\from] } and: { n < g[\to] } } };
			};
			ctx[\story2At] = { |n|
				if(isAuto.()) {
					script.select { |g| ([\ride, \flip, \hold].includes(g[\type]) or: { g[\name].asString.beginsWith("second act") } or: { g[\name].asString.beginsWith("third act") })
						and: { n >= g[\from] } and: { n < g[\to] } }.collect { |g| g[\name].asString }.asSet.asArray.sort;
				} { [] };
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
					var drops = script.select { |g| (g[\type] == \mute) and: { g[\name] != \clearsub } and: { g[\name].asString.beginsWith("outro").not } and: { (g[\to] - g[\from]) >= 32 } };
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
								\mixout, { mixMute.(g, voice, n) },
								\mixin, { mixMute.(g, voice, n) },
								\wash, { (x >= (1 - (0.25 * (get.(\feel_gap) ? 1).clip(0, 1)))) or: { (x >= 0.5) and: { [\bass, \growl, \mid, \kick].includes(voice) } } },
								\airlock, { true },
								{ false });
						};
					} };
				};
			};
			// Where step n of this riddim stands in a build: see `buildAt`.
			// (Asked once a step by the sequencer: a build asked for by hand
			// is forgotten here when its peak is over.)
			// (The same for a step that is not the one being played: nothing
			// is forgotten by the asking.)
			ctx[\buildPeek] = { |riddim, n| buildAt.(riddim, n) };
			ctx[\buildInfo] = { |riddim, n|
				if(manualBuilds.notEmpty) { manualBuilds = manualBuilds.reject { |m| n >= (m[\to] + 128) } };
				buildAt.(riddim, n);
			};
			// Where a bar of the riddim in play stands in its story (the
			// Story dials): see `storyOf`. With every one at rest, nothing.
			ctx[\storyAt] = { |riddim, bar|
				if(isAuto.().not or: { script.isNil }
						or: { [\x_once, \x_switch, \x_drop_trip, \x_intro, \x_arc, \x_saved, \x_outro, \x_motif, \x_echo_bass, \x_half_drop].every { |k| (get.(k) ? 0) <= 0 } }) {
					(on: false, trip: false, tripFirst: false, intro: false, outro: false, eb: nil, half: false);
				} {
					var ts = candsOf.(riddim, bdList, if((get.(\x_dub_build) ? 0) >= 0.5) { subList } { secList }, true);
					var st = storyOf.(ts, riddim, bar), n = bar * 16;
					st[\intro] = script.any { |g| (g[\type] == \mute) and: { g[\name] == \intro } and: { n >= g[\from] } and: { n < g[\to] } };
					st[\outro] = script.any { |g| (g[\type] == \mute) and: { g[\name] == \outro } and: { n >= g[\from] } and: { n < g[\to] } };
					st;
				};
			};
			// The key a bar of the riddim in play is in, in semitones from
			// the riddim's own (`x_key`): see `keyOf`. At rest, 0.
			ctx[\keyAt] = { |riddim, bar|
				if((((get.(\x_key) ? 0) <= 0) and: { (get.(\x_brake_key) ? 0) <= 0 }) or: { isAuto.().not } or: { script.isNil }
					// (A line of the catalog stays in the key it was given: a copy
					// with its root moved may have a note the sub is not allowed.)
					or: { riddim[\catalog].notNil }) { 0 } {
					keyOf.(candsOf.(riddim, bdList, if((get.(\x_dub_build) ? 0) >= 0.5) { subList } { secList }, true), riddim, bar, brakeList);
				};
			};
			// The step the band is back on at the main drop of the riddim
			// in play, or nil: the tempo lift (`x_lift`, the sequencer's)
			// turns on it.
			ctx[\mainAt] = { |riddim|
				if(isAuto.().not or: { script.isNil }) { nil } {
					mainOf.(candsOf.(riddim, bdList, if((get.(\x_dub_build) ? 0) >= 0.5) { subList } { secList }, false), lifeEnd.(riddim), (get.(\x_arc) ? 0) >= 0.5);
				};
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
			ctx[\deskAdd].(\x_sit_out, 0, 1, 0, regen);
			[\x_spotlight, \x_relay, \x_volume_story, \x_plot_twist, \x_relay_wide].do { |k| ctx[\deskAdd].(k, 0, 1, 0, regen) };
			ctx[\deskAdd].(\x_causal, 0, 1, 0, regen);
			ctx[\deskAdd].(\x_news_drops, 0, 1, 0, regen);
			ctx[\deskAdd].(\x_fx_colour, 0, 1, 0, { });
			// Between tracks (desk.scd): off at 0.
			ctx[\deskAdd].(\x_between, 0, 1, 0, { });
			// Wander, and the movement inside a track (desk.scd, "wander"): off at 0.
			ctx[\deskAdd].(\x_wander, 0, 1, 0, { });
			ctx[\deskAdd].(\x_wander_move, 0, 1, 0, { });
			// What wanders with it is sound and nothing else (desk.scd, `dialKind`).
			wanderKeys.do { |wk|
				if(((ctx[\dialKind] !? { |f| f.(wk[0]) }) ? 0) != 0) { ("conductor: " ++ wk[0] ++ " is not a dial of sound and must not wander").warn };
			};
			// The second batch: how often each visitor is let in, how
			// often a drop ends in a tape brake, and how far apart the
			// riddim's three thirds are. All off at 0.
			[\x_melodica, \x_perc, \x_sigh, \x_siren, \x_brake, \x_versions].do { |k| ctx[\deskAdd].(k, 0, 1, 0, regen) };
			// The third batch: how often the horn answers the melodica.
			ctx[\deskAdd].(\x_horn, 0, 1, 0, regen);
			ctx[\deskAdd].(\x_horn_alone, 0, 1, 0, regen);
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
			// Story (`STORY_PLAN.md`): one main drop a track, and what
			// points at it. The five that write the script deal it again.
			[\x_once, \x_drop_trip, \x_saved].do { |k| ctx[\deskAdd].(k, 0, 1, 0, { }) };
			[\x_switch, \x_intro, \x_arc, \x_outro, \x_motif].do { |k| ctx[\deskAdd].(k, 0, 1, 0, regen) };
			// Key change (`keyOf`): how many drops the band comes back from
			// in another key, and which move. Read at every step from the
			// script as it stands, so nothing is dealt again.
			[\x_key, \x_key_move].do { |k| ctx[\deskAdd].(k, 0, 1, 0, { }) };
			// The desk decides (`keyWalk`, `storyOf`): the share of the tape
			// brakes the band follows down in key, the share of the key
			// changes a held chord leads, and the share of the dub drops the
			// bass comes back from on the echo's rhythm. And half-time drops
			// (batch 8). All read at every step from the script as it stands.
			[\x_brake_key, \x_hold_key, \x_echo_bass, \x_half_drop].do { |k| ctx[\deskAdd].(k, 0, 1, 0, { }) };
			// "Build & drop now": a breakdown from the next bar line, four
			// bars of build, the breath, the drop on a four-bar line, and
			// eight bars of peak.
			// With every build dial at rest it plays a build of its own
			// (see `buildAt`). Not where one is already going, nor into the
			// wash. Not saved.
			ctx[\deskAdd].(\build_now, 0, 1, 0, { |x|
				if((x > 0.5) and: { seq.running }) {
					var r = seq.riddim, from = ((seq.nextStep + 1) / 16).ceil.asInteger * 16;
					// The drop is on a four-bar line: the first that leaves the
					// build its four bars, so the floor is out for four to seven.
					var to = ((from + 64) / 64).ceil.asInteger * 64;
					if(r.notNil and: { to <= lifeEnd.(r) } and: { manualBuilds.every { |m| from >= (m[\to] + 128) } }) {
						var demo = [\x_snare_build, \x_build_filter, \x_pitch_riser, \x_riser, \x_drop_gap].every { |k| (get.(k) ? 0) <= 0 };
						manualBuilds = manualBuilds.add((from: from, to: to, demo: demo));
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
			// One just given back and not yet landed (for a sixth of a
			// second the desk still has the gesture's value): where the
			// hand left it, or nil. And the desk setting such a one
			// itself: what was coming would have landed over it.
			ctx[\condResting] = { |key| restoring[key] };
			ctx[\condForget] = { |key| restoring.removeAt(key) };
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
				// (And nothing is the conductor's until it borrows again: a
				// control it had at the moment of a preset load, and that the
				// new preset never borrows, was its own for good, and the
				// station never moved it again.)
				owned = IdentitySet.new;
				epoch = epoch + 1;
				(voices ++ fxNames).do { |vc| set.((vc ++ ".ride").asSymbol, 0) };
				manualBuilds = [];
				set.('cloud.freeze', 0);
				set.('cloud.shift', 0);
				set.(\cloud_freeze_now, 0);
			};
			// The visualizer's half of the conductor (VISUALIZER_SPEC.md,
			// section 11). Nothing here is run until a score is asked for
			// (`/sd/viz/get`, in seq.scd), but `vizCondKey`, which is what
			// the sequencer compares twice a second to know that a score
			// would say something else: the script's key, the builds asked
			// for by hand, and the dials that move a build, the story's
			// half-time or the key without writing the script again.
			// `vizCond` answers the builds, the gestures and the key changes
			// of the riddim in play, as data: it asks `buildAt` nothing (that
			// is for one step), forgets nothing, and makes the same choices
			// out of each target's one number. A gesture goes out as its
			// type, its two ends and the few things listed there; a `mic` or
			// a `news` as its type and its ends and nothing else. No name,
			// key, label or text of a gesture is read into it. This repo is
			// public: recordings and headlines are not.
			{
				var typeOk = IdentitySet[\arrive, \mute, \throw, \strike, \runaway, \smear, \sweep, \stripsweep, \swell, \recede, \ghost,
					\brake, \freeze, \auxcatch, \catchcut, \reveal, \mic, \news, \wash, \airlock, \breakdown, \peak, \ride, \flip, \hold,
					// (The mix between tracks: where this one gives way to the next, and where it came in over the last.)
					\mixout, \mixin];
				var voiceOk = IdentitySet.newFrom(voices ++ [\mic, \news, \micinst]);
				var buildKeys = [\x_snare_build, \x_build_filter, \x_pitch_riser, \x_drop_gap, \x_drop_impact];
				// (And the dials the drums as played are read from: `drumsAt`
				// in seq.scd.)
				var drumKeys = [\x_kick_ver, \x_beatless, \x_switch, \x_break, \x_break_kind, \x_break_set, \x_break_double, \x_break_chop, \x_break_squash, \x_break_clap];
				var dialKeys = [\cond_auto, \x_dub_build, \x_once, \x_arc, \x_half_drop, \x_key, \x_brake_key, \x_hold_key, \x_key_move] ++ buildKeys ++ drumKeys;
				ctx[\vizCondKey] = { [scriptKey, manualBuilds.collect { |m| m[\from] }, dialKeys.collect { |k| get.(k) ? 0 }] };
				ctx[\vizCond] = { |riddim|
					var auto = isAuto.(), sc = if(auto) { script ? [] } { [] }, life = lifeEnd.(riddim);
					var xd = get.(\x_dub_build) ? 0, xHf = if(auto) { get.(\x_half_drop) ? 0 } { 0 };
					var cands = candsOf.(riddim, bdList, if(xd >= 0.5) { subList } { secList }, true).asArray;
					var mainTo = mainOf.(cands, life, (get.(\x_arc) ? 0) >= 0.5), keys = List.new, was = 0;
					// Each target as `buildAt` has the last step before its
					// return: the breath, the main drop and the small build
					// are its own. A target whose last step another has (the
					// first that holds a step is the one played), or that
					// ends in the wash, plays no build and is left out.
					var builds = cands.collect { |c|
						var bi = buildAt.(riddim, c[\to] - 1);
						if(bi[\active].not or: { bi[\sinceDrop] != -1 } or: { bi[\manual] != c[\manual] }) { nil } {
							// (Half-time, as `storyOf` draws it for this target.)
							var main = c[\manual] or: { mainTo == c[\to] };
							var hb = rngMake.(((riddim[\scriptSeed] ? riddim[\seed]) * 71.0) + 4817 + (c[\to] * 7919.0)).value;
							var odds = if(main) { (2 * xHf).min(1) } { ((2 * xHf) - 1).max(0) };
							// (The fakeout: the whole band's ride from a step
							// before the return.)
							var fk = sc.detect { |g| (g[\type] == \ride) and: { g[\name] == 'fakeout drop' } and: { g[\from] == (c[\to] - 1) } };
							(f: c[\from], bf: c[\buildFrom], to: c[\to], pe: c[\peakTo].max(c[\to]), gap: bi[\gapSteps],
								fl: c[\flavor], main: bi[\main], small: bi[\small], manual: c[\manual], intro: c[\intro],
								half: ((xHf > 0) and: { c[\intro].not } and: { c[\to] < life } and: { ((hb * 53.3) % 1) < odds }),
								fake: if(fk.isNil) { 0 } { (fk[\to] - c[\to]).max(0) });
						};
					}.reject { |b| b.isNil }.sort { |a, b|
						if(a[\f] != b[\f]) { a[\f] < b[\f] } { if(a[\to] != b[\to]) { a[\to] < b[\to] } { a[\manual].not or: { b[\manual] } } };
					};
					var gestures = List.new;
					sc.do { |g|
						var t = g[\type];
						if(typeOk.includes(t)) {
							var e = (t: t, f: g[\from], e: g[\to]);
							if((t != \mic) and: { t != \news }) {
								var vs = g[\voices], v = g[\voice] ? (if(vs.isKindOf(SequenceableCollection) and: { vs.size == 1 }) { vs[0] } { nil });
								if(v.notNil and: { voiceOk.includes(v) }) { e[\v] = v };
								switch(t,
									\breakdown, { e[\bf] = g[\buildFrom] ? g[\from]; e[\fl] = g[\flavor] ? 0 },
									\brake, { e[\d] = g[\bend] ? 1 },
									\recede, { e[\d] = g[\depth] ? 0 },
									\flip, { e[\m] = (g[\mode] ? 0).asInteger },
									\hold, { e[\m] = (g[\mode] ? 0).asInteger },
									\ride, { if(g[\name] == 'fakeout drop') { e[\k] = 1 } },
									\mute, { e[\n] = (vs ? []).size });
							};
							gestures.add(e);
						};
					};
					if(auto and: { ((get.(\x_key) ? 0) > 0) or: { (get.(\x_brake_key) ? 0) > 0 } } and: { script.notNil }) {
						var ts = candsOf.(riddim, bdList, if(xd >= 0.5) { subList } { secList }, true);
						riddim[\bars].do { |b|
							var k = keyOf.(ts, riddim, b, brakeList);
							if(k != was) { keys.add([b * 16, k]); was = k };
						};
					};
					(builds: builds, gestures: gestures.asArray, keys: keys.asArray);
				};
			}.value;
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
					// (Dealt for the dials as they stand: a dump asked for
					// straight after a dial moved was the day before it,
					// whenever the engine was a quarter of a second late.)
					var pick = ctx[\schedule].(seq.now, seq.running.not), r = pick[\riddim];
					// (Between tracks: the riddim's lean goes on the desk for
					// the dump, as it does when the riddim starts, and is
					// posted at the end. Nothing with the dial at rest.)
					var leant = ctx[\riddimDials] !? { |f| f.(pick, true, false); ctx[\leanList].value };
					var sc = { var s = makeScript.(r, pick[\start]); teaseInto.(s, r, pick[\start]); s }.value;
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
					// (Switch-up, `x_switch`: every chapter's second phrase.
					// Nothing is posted with the dial at rest.)
					if((get.(\x_switch) ? 0) > 0) {
						(r[\switches] ? []).do { |p, k| "DUMP switch % | %".format(k, fmt.(p)).postln };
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
					// (Key change, `x_key`: every bar the key changes at, and
				// the key from there. Nothing is posted with the dial at
				// rest.)
				if((((get.(\x_key) ? 0) > 0) or: { (get.(\x_brake_key) ? 0) > 0 }) and: { isAuto.() }) {
					var bds = sc.select { |g| g[\type] == \breakdown };
					var secs = sc.select { |g| (g[\type] == \mute) and: { secNamesNow.().includes(g[\name]) } and: { (g[\to] - g[\from]) >= 64 } };
					var ts = candsOf.(r, bds, secs, false), was = 0;
					r[\bars].do { |b|
						var k = keyOf.(ts, r, b, sc.select { |g| g[\type] == \brake });
						if(k != was) { "DUMP key bar % semis %".format(b, k).postln; was = k };
					};
				};
				(leant ? []).do { |e| "DUMP lean % %".format(e[0], e[1].asFloat.round(0.0001)).postln };
				if((leant ? []).notEmpty) { "DUMP this track: %".format(ctx[\leanInfo].value[1]).postln };
				ctx[\leanClear] !? { |f| f.value };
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
