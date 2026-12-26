// spacedub riddims. A riddim is a small data record that fully describes a
// piece of music: key, tempo, feel, chords, and a pattern for each voice.
// seq.scd plays one; the conductor dubs it.
//
// The record:
//   name     for the panel
//   seed     the number it was generated from (0 for the hand-written one)
//   root     MIDI note of the key's root in the bass octave (D1 = 26, A1 = 33)
//   bpm      tempo of the grid. The pulse is felt at half of it.
//   swing    how late the odd sixteenths are, as a share of a sixteenth
//   lag      seconds the drummer sits behind the beat
//   skeleton \onedrop, \rockers or \steppers
//   chords   lists of semitones above the root
//   chordBars  which chord each bar of the cycle uses
//   patterns   voice -> list of bars -> list of events. A bar is 16 steps.
//       bass:   [step, semitones above root, length in steps, level, slide]
//       kick:   [step, level]
//       snare:  [step, level, tone]      tone 0 rim .. 1 snare
//       hat:    [step, level, decay]
//       stab, skank, organ: [step, level, length in steps]
//   bars     how long it lives, in bars
//   airlock  how many of those bars, at the end, are silence from the band:
//            about 20 seconds for the returns and the room tone to clear
//
// The function returns an Event with `hand`, the hand-written riddim of
// milestone 2, and `make`, which makes a riddim from a seed. The same
// seed always gives the same riddim.
{ |ctx|
	var modulus = 2147483647.0;
	var lowest = ctx[\lowestHz] ? 36.7;
	var names = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
	var rngMake, bassRhythms, sparseRhythms, generate;

	// The generator's own random numbers (Park-Miller, exact in floats).
	// Never the language's global generator: that would not repeat.
	rngMake = { |seed|
		var st = (seed.abs % (modulus - 1)) + 1;
		3.do { st = (st * 48271.0) % modulus };
		{ st = (st * 48271.0) % modulus; st / modulus };
	};
	ctx[\rngMake] = rngMake;
	// Mix two numbers into a new seed.
	ctx[\seedMix] = { |a, b|
		// The generator is linear, so neighbouring inputs would give
		// seeds in a regular row. The product of the two halves breaks
		// that up. Everything stays small enough to be exact.
		var s = ((a * 16807.0) + (b * 69621.0) + 12345) % modulus;
		var f = rngMake.((((s div: 65536) + 1) * ((s % 65536) + 7)) + s);
		(f.value * (modulus - 2)).floor + 1;
	};

	// Bass rhythms: [step, length in steps]. The first note is the downbeat.
	bassRhythms = [
		[[0, 3], [4, 1.5], [6, 2], [10, 2], [12, 3]],
		[[0, 4], [6, 2], [10, 1.5], [12, 2], [14, 1.5]],
		[[0, 2], [2, 2], [6, 2], [11, 1], [12, 3]],
		[[0, 6], [10, 2], [12, 3]],
		[[0, 3], [3, 3], [6, 2], [12, 2], [14, 2]],
		[[0, 5], [6, 1.5], [8, 3], [12, 3]],
		[[0, 2.5], [3, 1], [4, 3], [10, 2], [13, 2.5]],
		[[0, 7], [8, 2], [11, 1], [12, 3]]
	];

	// Sparse bass rhythms, for the Sparser dial: one to three notes a bar.
	sparseRhythms = [
		[[0, 6]],
		[[0, 4], [10, 3]],
		[[0, 3], [6, 2.5]],
		[[0, 9]],
		[[0, 5], [12, 3]],
		[[0, 2], [3, 5]],
		[[0, 3], [8, 2], [11, 3]],
		[[0, 2.5], [14, 1.5]]
	];

	// The character dials that shape the notes, each 0 to 1. At 0 the
	// generator writes what it wrote before the dials existed.
	//   slow    the tempo, down to 55% of the old range
	//   sparse  fewer hats, chops, bubbles and bass notes
	//   static  less melody: one chord, a bass that stays on the root
	ctx[\feelDefault] = (slow: 0.65, sparse: 0.65, static: 0.7);

	// `tint` is nil, or [warm, light], each 0 to 1: a lean on the key from
	// outside (see "Outside inputs" in spec.md). Warm days lean dorian,
	// light days lean to the higher roots. `feel` is the character dials
	// above, or nil for their defaults. Each has random numbers of its own,
	// and the seed's own are always drawn in the same order, so moving a
	// dial changes what it names and leaves the rest of the riddim alone.
	generate = { |seed, tint, feel|
		var rnd = rngMake.(seed), pick, chance, r = ();
		var rf = rngMake.(ctx[\seedMix].(seed, 6160));
		var slow, sparse, still;
		var lowMidi = lowest.cpsmidi.ceil.asInteger, roots, scale, degree2, chordOn;
		var cycle, barDur, minutes, lifeBars, rhythm, contour, bassBar, tones;
		var stabSteps, hatBar, kickBar, snareBars, organBar, skankBar, low;
		var u, bars2, vary, restOdd, top, fill;

		feel = feel ? ctx[\feelDefault];
		slow = feel[\slow].clip(0, 1); sparse = feel[\sparse].clip(0, 1); still = feel[\static].clip(0, 1);
		pick = { |list| list[(rnd.value * list.size).floor.asInteger.min(list.size - 1)] };
		chance = { |p| rnd.value < p };

		// Key: the root is a note the sub plays well, leaning to the low
		// ones. Nothing below the lowest usable frequency from calibration
		// is ever chosen.
		roots = (lowMidi .. 33).select { |m| m.midicps >= (lowest * 0.995) };
		if(roots.isEmpty) { roots = [33] };
		r[\root] = pick.(roots ++ roots.select { |m| m <= 29 });
		r[\mode] = pick.([\aeolian, \aeolian, \dorian]);
		if(tint.notNil) {
			var t = rngMake.(ctx[\seedMix].(seed, 5150)), sorted = roots.copy.sort, u;
			r[\mode] = if(t.value < (0.1 + (0.5 * tint[0].clip(0, 1)))) { \dorian } { \aeolian };
			u = t.value ** (2 ** ((0.5 - tint[1].clip(0, 1)) * 2));
			r[\root] = sorted[(u * sorted.size).floor.asInteger.min(sorted.size - 1)];
		};
		scale = if(r[\mode] == \dorian) { [0, 2, 3, 5, 7, 9, 10] } { [0, 2, 3, 5, 7, 8, 10] };
		r[\bpm] = ((116 + (rnd.value * 29).floor) * (1 - (0.45 * slow))).round;
		r[\skeleton] = pick.([\onedrop, \onedrop, \rockers, \steppers]);
		// Sparser: four kicks a bar become two, and two become one.
		u = rf.value;
		if((r[\skeleton] == \steppers) and: { u < sparse }) { r[\skeleton] = \rockers };
		if((r[\skeleton] == \rockers) and: { u < (sparse * 0.5) }) { r[\skeleton] = \onedrop };
		r[\swing] = (0.04 + (rnd.value * 0.12)).round(0.01);
		r[\lag] = (0.004 + (rnd.value * 0.008)).round(0.001);
		r[\seed] = seed;

		// One or two chords, built in thirds on a degree of the scale.
		// Less melodic: more riddims never leave the first chord.
		chordOn = { |d| 4.collect { |i|
			var idx = d + (i * 2);
			scale[idx % 7] + (12 * (idx div: 7));
		} };
		u = rnd.value;
		degree2 = pick.([3, 3, 6, 6, 4, 5]);
		bars2 = pick.([[0, 0, 1, 1], [0, 0, 0, 1], [0, 1, 0, 1], [0, 0, 1, 0]]);
		if(u < (0.4 + (0.55 * still))) {
			r[\chords] = [chordOn.(0)];
			r[\chordBars] = [0, 0];
		} {
			r[\chords] = [chordOn.(0), chordOn.(degree2)];
			r[\chordBars] = bars2;
		};
		cycle = r[\chordBars].size;

		// Bass: one rhythm and one contour for the riddim, sung over
		// whichever chord the bar has. Odd bars vary the ending. The
		// contour is in chord tones: 0 root, 1 third, 2 fifth, 3 seventh,
		// 4 the root an octave up. Less melodic: more of the notes are the
		// root or the fifth, the odd bars stop wandering and the line
		// stays in its bottom octave.
		rhythm = pick.(bassRhythms);
		contour = 5.collect { |i|
			var c = if(i == 0) { if(chance.(0.88)) { 0 } { 2 } } { pick.([0, 0, 1, 2, 2, 3, 4, 1]) };
			var a = rf.value, b = rf.value;
			if((i > 0) and: { a < still }) { c = if(b < 0.75) { 0 } { 2 } };
			c;
		};
		u = rf.value;
		if(rf.value < sparse) {
			rhythm = sparseRhythms[(u * sparseRhythms.size).floor.asInteger.min(sparseRhythms.size - 1)];
		};
		vary = rf.value >= still;
		// Sparser: in some riddims every other bar is the downbeat alone.
		restOdd = rf.value < (sparse * 0.4);
		low = lowMidi - r[\root];  // how far below the root the sub allows
		top = low + (19 - (7 * still)).round.asInteger;
		tones = { |chord|
			// The chord's notes as semitones from the key's root, placed
			// as low as the sub allows.
			var base = chord[0] % 12;
			while { (base - 12) >= low } { base = base - 12 };
			chord.collect { |c| base + (c - chord[0]) } ++ [base + 12];
		};
		bassBar = { |bar|
			var tn = tones.(r[\chords][r[\chordBars][bar % cycle]]);
			var evs = rhythm.collect { |ev, i|
				var idx = contour[i], semi;
				// Odd bars: the last note or two go somewhere else.
				if(vary and: { bar.odd } and: { i > 0 } and: { i >= (rhythm.size - 2) }) {
					idx = (idx + 1 + (bar % 3)) % 5;
				};
				// Too high: the same note an octave down.
				semi = tn[idx];
				while { semi > top } { semi = semi - 12 };
				[ev[0], semi.max(low), ev[1], if(i == 0) { 1 } { 0.8 + ((i % 3) * 0.06) },
					if((i > 0) and: { (i + bar) % 4 == 3 }) { 1 } { 0 }];
			};
			if(restOdd and: { bar.odd }) { evs.keep(1) } { evs };
		};

		// Drums, by skeleton.
		kickBar = switch(r[\skeleton],
			\onedrop, { [[8, 1]] },
			\rockers, { [[0, 1], [8, 0.95]] },
			\steppers, { [[0, 1], [4, 0.9], [8, 1], [12, 0.9]] }
		);
		snareBars = [[[8, 1, pick.([0.2, 0.4, 0.4, 0.7])]]];
		fill = [[pick.([15, 14, 6]), 0.45, 0.2]];
		// Sparser: the fill in the fourth bar goes.
		if(rf.value < sparse) { fill = [] };
		snareBars = snareBars ++ snareBars ++ snareBars ++ [snareBars[0] ++ fill];
		hatBar = if(chance.(0.6)) {
			8.collect { |i| [i * 2, if(i.odd) { 0.8 } { 0.5 }, 0.03] };
		} {
			8.collect { |i| [i * 2, if(i.odd) { 0.8 } { 0.5 }, 0.03] } ++ [[3, 0.35, 0.02], [11, 0.35, 0.02]];
		};
		// Sparser: the hat keeps only its offbeats, or two of them, or
		// goes altogether.
		u = rf.value;
		case
		{ u < (sparse * 0.3) } { hatBar = [] }
		{ u < (sparse * 0.65) } { hatBar = [[6, 0.7, 0.03], [14, 0.8, 0.03]] }
		{ u < (sparse * 1.15) } { hatBar = [2, 6, 10, 14].collect { |st| [st, 0.8, 0.03] } };
		hatBar = hatBar.sort { |a, b| a[0] < b[0] };

		// The chords: skank on the offbeats, a bubble some of the time,
		// and a stab or two per cycle somewhere off the beat. Sparser: the
		// skank loses a chop or goes, and the bubble is rare.
		skankBar = pick.([[[4, 1, 1], [12, 0.9, 1]], [[4, 1, 1], [12, 0.9, 1]],
			[[4, 1, 1], [5, 0.5, 1], [12, 0.9, 1], [13, 0.5, 1]]]);
		u = rf.value;
		case
		{ u < (sparse * 0.3) } { skankBar = [] }
		{ u < (sparse * 0.5) } { skankBar = [[4, 1, 1]] }
		{ u < (sparse * 0.75) } { skankBar = [[12, 0.9, 1]] };
		organBar = pick.([
			[[2, 0.8, 1], [3, 0.5, 0.7], [6, 0.8, 1], [7, 0.5, 0.7], [10, 0.8, 1], [11, 0.5, 0.7], [14, 0.8, 1], [15, 0.5, 0.7]],
			[[2, 0.8, 1], [6, 0.8, 1], [10, 0.8, 1], [14, 0.8, 1]],
			[[2, 0.8, 1], [3, 0.5, 0.7], [10, 0.8, 1], [11, 0.5, 0.7]],
			[]
		]);
		if(rf.value < sparse) { organBar = [] };
		stabSteps = [3, 6, 7, 10, 11, 14];

		r[\patterns] = (
			bass: cycle.max(2).collect { |bar| bassBar.(bar) },
			kick: [kickBar],
			snare: snareBars,
			hat: [hatBar, hatBar, hatBar, hatBar.collect { |e| if(e[0] == 14) { [14, 0.9, 0.2] } { e } }],
			skank: [skankBar],
			organ: [organBar],
			stab: 4.collect { |bar|
				var a = rnd.value, st = pick.(stabSteps), lv = 0.7 + (rnd.value * 0.25);
				if(a < if(bar == 0) { 0.8 } { 0.35 * (1 - (sparse * 0.7)) }) { [[st, lv, 2]] } { [] };
			}
		);

		// Life: 10 to 20 minutes, in whole phrases, and then the airlock.
		barDur = 240 / r[\bpm];
		minutes = 10 + (rnd.value * 10);
		r[\airlock] = ((15 + (rnd.value * 15)) / barDur).ceil.asInteger;
		lifeBars = ((minutes * 60 / barDur) / 16).round.asInteger * 16;
		r[\bars] = lifeBars + r[\airlock];
		r[\name] = "% in % %".format(
			(onedrop: "one-drop", rockers: "rockers", steppers: "steppers")[r[\skeleton]],
			names[r[\root] % 12], if(r[\mode] == \dorian) { "minor (dorian)" } { "minor" });
		r;
	};

	(
		make: { |self, seed, tint, feel| generate.(seed, tint, feel) },
		hand: {
			(
				name: "hand one-drop in G minor",
				seed: 0,
				root: 31,
				bpm: 132,
				swing: 0.1,
				lag: 0.008,
				skeleton: \onedrop,
				chords: [[0, 3, 7, 10], [5, 8, 12, 15]],
				chordBars: [0, 0, 1, 1],
				bars: 400,
				airlock: 11,
				patterns: (
					bass: [
						[[0, 0, 3, 1, 0], [4, 0, 1.5, 0.8, 0], [6, 3, 2, 0.9, 0], [10, 5, 2, 0.9, 0], [12, 7, 3, 1, 1]],
						[[0, 0, 3, 1, 0], [4, 0, 1.5, 0.8, 0], [6, 3, 2, 0.9, 0], [11, 3, 1, 0.7, 0], [12, 0, 2.5, 1, 0]],
						[[0, 5, 3, 1, 1], [4, 5, 1.5, 0.8, 0], [6, 8, 2, 0.9, 0], [10, 7, 2, 0.9, 0], [12, 5, 3, 1, 0]],
						[[0, 5, 3, 1, 0], [4, 5, 1.5, 0.8, 0], [6, 3, 2, 0.9, 0], [10, 0, 2, 0.9, 0], [13, -2, 2.5, 0.9, 1]]
					],
					kick: [[[8, 1]]],
					snare: [[[8, 1, 0.4]], [[8, 1, 0.4]], [[8, 1, 0.4]], [[8, 1, 0.4], [15, 0.45, 0.2]]],
					hat: [
						[[0, 0.5, 0.03], [2, 0.8, 0.03], [4, 0.5, 0.03], [6, 0.8, 0.03],
							[8, 0.5, 0.03], [10, 0.8, 0.03], [12, 0.5, 0.03], [14, 0.8, 0.03]],
						[[0, 0.5, 0.03], [2, 0.8, 0.03], [4, 0.5, 0.03], [6, 0.8, 0.03],
							[8, 0.5, 0.03], [10, 0.8, 0.03], [12, 0.5, 0.03], [14, 0.9, 0.2]]
					],
					stab: [[[7, 0.9, 2]], [], [[7, 0.8, 2]], [[14, 0.7, 2]]],
					skank: [[[4, 1, 1], [12, 0.9, 1]]],
					organ: [[[2, 0.8, 1], [3, 0.5, 0.7], [6, 0.8, 1], [7, 0.5, 0.7],
						[10, 0.8, 1], [11, 0.5, 0.7], [14, 0.8, 1], [15, 0.5, 0.7]]]
				)
			);
		}
	);
}
