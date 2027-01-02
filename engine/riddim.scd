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
//               slide 0 is none; otherwise the glide from the note before,
//               in steps (times 0.45)
//       kick:   [step, level]
//       snare:  [step, level, tone]      tone 0 rim .. 1 snare
//       hat:    [step, level, decay]
//       stab, skank, organ: [step, level, length in steps]
//   bars     how long it lives, in bars
//   plan     one entry for each block of eight bars: which bass phrase,
//            whether the second bass plays, which instruments sit out,
//            the character the bass leans to and how hard it plays
//            (absent in the hand riddim)
//   bassPhrases, midPhrases   the phrases the plan points at
//   airlock  how many of those bars, at the end, have the band out: a
//            few seconds in which the echo carries on by itself
//
// The function returns an Event with `hand`, the hand-written riddim of
// milestone 2, and `make`, which makes a riddim from a seed. The same
// seed always gives the same riddim.
{ |ctx|
	var modulus = 2147483647.0;
	var lowest = ctx[\lowestHz] ? 36.7;
	var names = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
	var rngMake, bassRhythms, generate;
	// Classic basslines (below, after the generator).
	var catScale, catLine, catRead, catRoot, catChords, catPattern, catPick, catApply, catShipped, catUse = 1, catOther = nil;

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

	// The character dials that shape the notes, each 0 to 1. At 0 the
	// generator writes what it wrote before the dials existed.
	//   slow    the tempo, down to 55% of the old range
	//   sparse  fewer hats, chops, bubbles and bass notes
	//   static  less melody: one chord, a bass that stays on the root
	//   bass    how the bass is written: 0 the seed's choice, 1 to 5 a style
	//   restless  how fast the plan's novelty budget fills (see the plan)
	// The experiments (the panel's Experiments section), each the odds of
	// something, 0 to 1. At their defaults the generator writes what it
	// wrote before they existed:
	//   phrygian  how many natural minors become phrygian (0.2: one in five)
	//   offbeat   bass phrases that start off the one
	//   phrase4   bass phrases of four bars, the fourth empty
	//   poly      bass figures of three bars, or of five beats
	//   fourFloor four-on-the-floor kick, 2 & 4 snare, zero swing/lag
	//   fast      tempo boost up to +25% (up to 145-180 BPM at Slower 0)
	//   dancehall dembow 3-3-2 snare (3, 6, 11, 14), 4/4 kick, tight bounce
	//   houseBpm  the tempo is drawn from 120 to 128 and not 116 to 144
	//   major     how many riddims are in a major key (`x_major`): ionian one
	//             time in three, mixolydian two
	// Two dials read the other way up from what the code calls them:
	// Synth (`feel_synth`) is 1 less `organic`, and Melodic (`feel_melodic`)
	// 1 less `static`. To four places, as a preset is written, so that a
	// preset turned over plays exactly as it did.
	ctx[\feelFlip] = { |x| ((1 - x) * 10000).round / 10000 };
	ctx[\feelDefault] = (slow: 0.65, sparse: 0.65, static: 0.7, bass: 0, restless: 0.5,
		phrygian: 0.2, offbeat: 0, phrase4: 0, poly: 0, fourFloor: 0, fast: 0, dancehall: 0, houseBpm: 0, gap: 1, major: 0, steppers: 0);

	// `tint` is nil, or [warm, light], each 0 to 1: a lean on the key from
	// outside (see "Outside inputs" in spec.md). Warm days lean dorian,
	// light days lean to the higher roots. `feel` is the character dials
	// above, or nil for their defaults. Each has random numbers of its own,
	// and the seed's own are always drawn in the same order, so moving a
	// dial changes what it names and leaves the rest of the riddim alone.
	generate = { |seed, tint, feel|
		var rnd = rngMake.(seed), pick, chance, r = ();
		var rf = rngMake.(ctx[\seedMix].(seed, 6160));
		var slow, sparse, still, tune;
		var lowMidi = lowest.cpsmidi.ceil.asInteger, roots, scale, degree2, chordOn;
		var cycle, barDur, minutes, lifeBars, rhythm, contour, tones;
		var stabSteps, hatBar, kickBar, snareBars, organBar, skankBar, low;
		var u, bars2, vary, restOdd, top, fill, asked, choose, fit, ix, altOf, basePhrase, render;
		var xPhryg, xOff, xFour, xPoly, xFourFloor, xFast, xDancehall, xShort, xSubj, xHouseBpm, offbeat, pin, xMajor, hm, xSteppers, xAB;
		// BASSLINE_VARIETY.md: each 0 is the riddim as it was.
		var xUnlock, xNotes, xKind, xTurn, xChords, presetBass;
		var xJoin = (feel[\join] ? 0).clip(0, 1), bassPool, within = false, rw;
		// The bass style's own random numbers.
		var rb = rngMake.(ctx[\seedMix].(seed, 7270)), q = 8.collect { rb.value };

		feel = feel ? ctx[\feelDefault];
		slow = feel[\slow].clip(0, 1); sparse = feel[\sparse].clip(0, 1); still = feel[\static].clip(0, 1);
		// How far the dial is below its default, toward melody: 0 to 1.
		tune = ((0.7 - still) / 0.7).clip(0, 1);
		xPhryg = (feel[\phrygian] ? 0.2).clip(0, 1); xOff = (feel[\offbeat] ? 0).clip(0, 1);
		xFour = (feel[\phrase4] ? 0).clip(0, 1); xPoly = (feel[\poly] ? 0).clip(0, 1);
		xFourFloor = (feel[\fourFloor] ? 0) > 0.5;
		xFast = (feel[\fast] ? 0).clip(0, 1);
		xShort = (feel[\short] ? 0).clip(0, 1);
		xSubj = (feel[\subject] ? 0).clip(0, 1);
		xAB = (feel[\ab] ? 0) > 0.5;
		xDancehall = (feel[\dancehall] ? 0) > 0.5;
		xMajor = (feel[\major] ? 0).clip(0, 1);
		xSteppers = (feel[\steppers] ? 0).clip(0, 1);
		xUnlock = (feel[\unlock] ? 0).clip(0, 1); xNotes = (feel[\notes] ? 0).clip(0, 1); xKind = (feel[\notesKind] ? 0).clip(0, 1);
		xTurn = (feel[\turn] ? 0).clip(0, 1); xChords = (feel[\chords] ? 0).clip(0, 1);
		// (A tempo pin, `x_tempo_pin`, rides in House tempo's slot: 60 or
		// more is a tempo in BPM, and Slower, Faster and House tempo are
		// then left out.)
		pin = if((feel[\houseBpm] ? 0) >= 60) { feel[\houseBpm].round } { 0 };
		xHouseBpm = (pin == 0) and: { (feel[\houseBpm] ? 0) > 0.5 };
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
		// Phrygian, the flat second: darker. At the dial's default about
		// one natural minor in five, and more of them when the lean is
		// cold (from half the dial's odds on a warm day to twice on a cold
		// one). It has a generator of its own, so nothing else about the
		// riddim moves. (Its seed was once the same as `rf`'s, whose first
		// number also thins the kick: every phrygian riddim was then one
		// that Sparser had thinned, and hardly any was a steppers.)
		if((r[\mode] == \aeolian) and: { rngMake.(ctx[\seedMix].(seed, 6161)).value
				< if(tint.notNil) { xPhryg * (0.5 + (1.5 * (1 - tint[0].clip(0, 1)))) } { xPhryg } }) { r[\mode] = \phrygian };
		// Major keys (`x_major`): the odds that the riddim is major, whatever
		// minor it had drawn: ionian one time in three, mixolydian (the flat
		// seventh: the major key of reggae and of disco) two. One number
		// from a generator of its own, and the choice of the two made out
		// of it, so at 0 nothing else about any riddim moves.
		hm = rngMake.(ctx[\seedMix].(seed, 6163)).value;
		if(hm < xMajor) { r[\mode] = if(((hm * 61.7) % 1) < (1 / 3)) { \ionian } { \mixolydian } };
		scale = switch(r[\mode],
			\dorian, { [0, 2, 3, 5, 7, 9, 10] },
			\phrygian, { [0, 1, 3, 5, 7, 8, 10] },
			\ionian, { [0, 2, 4, 5, 7, 9, 11] },
			\mixolydian, { [0, 2, 4, 5, 7, 9, 10] },
			{ [0, 2, 3, 5, 7, 8, 10] });
		// (House tempo, `x_house_bpm`: the same draw gives 120 to 128.)
		r[\bpm] = rnd.value;
		r[\bpm] = if(pin > 0) { (pin * (0.97 + (0.06 * r[\bpm]))).round } {
			(if(xHouseBpm) { 120 + (r[\bpm] * 9).floor } { 116 + (r[\bpm] * 29).floor } * (1 - (0.45 * slow))
				* if(xFast > 0) { 1 + (0.25 * xFast) } { 1 }).round };
		r[\skeleton] = pick.([\onedrop, \onedrop, \rockers, \steppers]);
		// Sparser: four kicks a bar become two, and two become one.
		u = rf.value;
		if((r[\skeleton] == \steppers) and: { u < sparse }) { r[\skeleton] = \rockers };
		if((r[\skeleton] == \rockers) and: { u < (sparse * 0.5) }) { r[\skeleton] = \onedrop };
		// Steppers (`x_steppers`): the odds that the riddim is a steppers,
		// four kicks to the bar, whatever it had drawn and whatever Sparser
		// made of it. Only the kick: the snare stays on three and the swing
		// and the lag are the riddim's own, which Four on the floor takes
		// away. One number from a generator of its own, so at 0 nothing
		// about any riddim moves.
		if(rngMake.(ctx[\seedMix].(seed, 6164)).value < xSteppers) { r[\skeleton] = \steppers };
		r[\swing] = (0.04 + (rnd.value * 0.12)).round(0.01);
		r[\lag] = (0.004 + (rnd.value * 0.008)).round(0.001);
		// Four on the floor (`x_four_floor`) or dancehall (`x_dancehall`):
		// steppers 4/4 kick, machine-tight pocket.
		if(xFourFloor or: { xDancehall }) { r[\skeleton] = \steppers; r[\swing] = 0.0; r[\lag] = 0.0 };
		r[\seed] = seed;

		// One or two chords, built in thirds on a degree of the scale.
		// Melodic down: more riddims never leave the first chord.
		chordOn = { |d| 4.collect { |i|
			var idx = d + (i * 2);
			scale[idx % 7] + (12 * (idx div: 7));
		} };
		u = rnd.value;
		degree2 = pick.([3, 3, 6, 6, 4, 5]);
		// (In ionian the chord on the seventh degree is diminished: the
		// second's, a minor chord, is played in its place.)
		if((r[\mode] == \ionian) and: { degree2 == 6 }) { degree2 = 1 };
		bars2 = pick.([[0, 0, 1, 1], [0, 0, 0, 1], [0, 1, 0, 1], [0, 0, 1, 0]]);
		// Below the default the odds of a single chord fall away to none.
		if(u < if(still >= 0.7) { 0.4 + (0.55 * still) } { 0.785 * ((still / 0.7) ** 1.5) }) {
			r[\chords] = [chordOn.(0)];
			r[\chordBars] = [0, 0];
		} {
			r[\chords] = [chordOn.(0), chordOn.(degree2)];
			r[\chordBars] = bars2;
		};
		// More chords (`x_chords_more`; BASSLINE_VARIETY.md): the odds that
		// the riddim has three or four chords over four bars, whatever
		// Melodic made of it (with Melodic low nearly every riddim was one
		// chord, so a bass that is held to its root never left one note).
		// One number from a generator of its own, and which progression is
		// made out of it, so at 0 nothing about any riddim moves. Each
		// mode has its own four, none with a diminished chord in it: the
		// minors go to the sixth and the seventh, the dorian to its major
		// fourth, the phrygian to its flat second, the majors to the
		// fourth and the fifth.
		{
			var hc = rngMake.(ctx[\seedMix].(seed, 9940)).value;
			if(hc < xChords) {
				var progs = switch(r[\mode],
					\dorian, { [[0, 0, 3, 6], [0, 3, 6, 3], [0, 6, 3, 0], [0, 0, 6, 3]] },
					\phrygian, { [[0, 0, 5, 6], [0, 1, 0, 6], [0, 5, 1, 0], [0, 0, 1, 6]] },
					\ionian, { [[0, 0, 3, 4], [0, 3, 0, 4], [0, 5, 3, 4], [0, 3, 4, 3]] },
					\mixolydian, { [[0, 0, 3, 4], [0, 3, 0, 4], [0, 5, 3, 4], [0, 6, 3, 0]] },
					{ [[0, 0, 5, 6], [0, 3, 5, 4], [0, 5, 3, 6], [0, 0, 3, 4]] });
				var prog = progs[((((hc / xChords) * 61.7) % 1) * 4).floor.asInteger.min(3)], degs = [];
				prog.do { |d| if(degs.includes(d).not) { degs = degs.add(d) } };
				r[\chords] = degs.collect { |d| chordOn.(d) };
				r[\chordBars] = prog.collect { |d| degs.indexOf(d) };
			};
		}.value;
		cycle = r[\chordBars].size;

		// Bass: one rhythm and one contour for the riddim, sung over
		// whichever chord the bar has. Odd bars vary the ending. The
		// contour is in chord tones: 0 root, 1 third, 2 fifth, 3 seventh,
		// 4 the root an octave up. Melodic down: more of the notes are the
		// root or the fifth, the odd bars stop wandering and the line
		// stays in its bottom octave.
		rhythm = pick.(bassRhythms);
		contour = 5.collect { |i|
			var c = if(i == 0) { if(chance.(0.88)) { 0 } { 2 } } { pick.([0, 0, 1, 2, 2, 3, 4, 1]) };
			var a = rf.value, b = rf.value;
			if((i > 0) and: { a < still }) { c = if(b < 0.75) { 0 } { 2 } };
			c;
		};
		// (Two numbers that once chose a sparse rhythm: still drawn, so
		// the rest of the riddim stays where it was.)
		rf.value; rf.value;
		vary = rf.value >= still;
		// Sparser: in some riddims every other bar is the downbeat alone.
		restOdd = rf.value < (sparse * 0.4);
		asked = (feel[\bass] ? 0).round.asInteger.clip(0, 20);
		// A bass style drawn for the track (`feel_bass_b`, `feel_bass_c`;
		// BASSLINE_VARIETY.md, step 4): the riddim draws among the
		// preset's style, which counts twice, and the others that are up.
		// Here, before anything is made of the style, and from a generator
		// of its own: the riddim's length, tempo and drums are not its.
		presetBass = asked;
		{
			var pool = [asked, asked] ++ [(feel[\bassB] ? 0).round.asInteger.clip(0, 20), (feel[\bassC] ? 0).round.asInteger.clip(0, 20), (feel[\bassD] ? 0).round.asInteger.clip(0, 20)].select { |x| x > 0 };
			if(pool.size > 2) { asked = pool[(rngMake.(ctx[\seedMix].(seed, 9950)).value * pool.size).floor.asInteger.min(pool.size - 1)] };
			bassPool = pool;
		}.value;
		// Styles inside a track (`x_bass_within`; Eli, 2027-01-01, q314, of
		// tech house's three: "love em. wander between and also within"):
		// the dial is the share of the tracks that have styles to draw
		// from (`feel_bass_b` and the others) in which the style changes
		// as the track goes. On such a track every chapter after the first
		// draws another of those styles than the one before it (the
		// preset's counts twice, as it does for the track), and a chapter
		// is four to six blocks of eight bars where it was six to twelve,
		// so that a track has three or four. The first chapter is the
		// style the track drew. Two generators of its own: nothing else
		// of the riddim moves. At 0 every track keeps one style.
		within = ((feel[\within] ? 0) > 0) and: { bassPool.size > 2 }
			and: { rngMake.(ctx[\seedMix].(seed, 9951)).value < (feel[\within] ? 0).clip(0, 1) };
		rw = rngMake.(ctx[\seedMix].(seed, 9952));
		low = lowMidi - r[\root];  // how far below the root the sub allows
		top = low + (19 - (7 * still)).round.asInteger;
		// House bass styles (`house roll`, `organ house`, `deep sub`) rely on
		// octave jumps (`+12`); never fold them back down to the root.
		if(asked >= 11) { top = top.max(12) };
		// (And a locked style that is unlocked, `x_bass_unlock`: its turn
		// to the fifth or the octave was folded back down onto the root.)
		if((xUnlock > 0) and: { asked >= 6 }) { top = top.max(12) };
		tones = { |chord|
			// The chord's notes as semitones from the key's root, placed
			// as low as the sub allows.
			var base = chord[0] % 12;
			while { (base - 12) >= low } { base = base - 12 };
			chord.collect { |c| base + (c - chord[0]) } ++ [base + 12];
		};
		// Too high: the same note an octave down.
		fit = { |semi| while { semi > top } { semi = semi - 12 }; semi.max(low) };

		// The bass is the protagonist. It has five ways of being written:
		//   1 drone   one long root a bar
		//   2 answer  a long root, and in the next bar a short figure back
		//   3 pulse   short hits on the root, a rhythm more than a line
		//   4 slide   long notes that glide into each other
		//   5 walk    the first generator's line of four or five notes
		//   6 on the beat     four-on-the-floor driving techno bass (beats 1-4)
		//   7 rolling 16ths   psytrance K-B-B-B rolling 16th-note bass
		//   8 offbeat pump    driving K-B-K-B techno offbeat bass (steps 2, 6, 10, 14)
		//   9 dark gallop     forest psy / industrial K-.-B-B double-16th gallop
		//   10 dancehall      dembow 3-3-2 syncopated bass bounce
		//   11 house roll     tech house: short notes between the kicks, one
		//                     of them an octave up
		//   12 organ house    a tune of five or six notes round the kick,
		//                     with the octave, the fifth and the seventh
		//   13 deep sub       deep house: three or four long round notes
		// Where a style leaves the root, Melodic decides how far:
		// high, the fifth or the octave; low, thirds and sevenths.
		// A style gives a phrase of two bars, and the planner below then
		// changes that phrase a little at a time. The Bass buttons hold
		// one style; otherwise the style changes every few minutes.
		choose = { |v|
			var w = [1, 1.2, 1, 0.8, 1.5 * (1 - sparse)], x = v * w.sum, i = 0;
			while { (i < 4) and: { x >= w[i] } } { x = x - w[i]; i = i + 1 };
			i + 1;
		};
		ix = { |v, n| (v * n).floor.asInteger.min(n - 1) };
		altOf = { |v, w| if(v < still) { [2, 4][ix.(w, 2)] } { [1, 3, 1, 3, 2][ix.(w, 5)] } };
		// A phrase: two bars of [step, chord tone 0 to 4, length, level,
		// glide]. `q` is eight random numbers.
		basePhrase = { |style, q|
			var a1 = altOf.(q[1], q[2]), a2 = altOf.(q[3], q[4]);
			var ph = 2.collect { |bar|
				var odd = bar.odd;
				switch(style,
					1, { [[0, 0, [6, 9, 12, 4][ix.(q[5], 4)], 1, 0]] },
					2, {
						if(odd.not) { [[0, 0, 5 + ix.(q[5], 4), 1, 0]] } {
							var fig = [[[8, 2], [11, 2], [14, 2]], [[10, 2], [12, 3]], [[6, 2], [9, 2], [12, 3]],
								[[11, 1.5], [14, 2]]][ix.(q[6], 4)];
							[[0, 0, 3, 1, 0]] ++ fig.collect { |f, i|
								var last = i == (fig.size - 1);
								var idx = if(last) { if(q[7] < 0.5) { 0 } { a2 } } { if(i == 0) { a1 } { a2 } };
								[f[0], idx, f[1], 0.85, if(last) { 1 } { 0 }];
							};
						};
					},
					3, {
						var steps = [[0, 3, 6], [0, 6, 8], [0, 3, 8, 11], [0, 2, 8], [0, 10, 12]][ix.(q[5], 5)];
						steps.collect { |st, i|
							var away = odd and: { i == (steps.size - 1) } and: { q[6] >= still };
							[st, if(away) { a1 } { 0 }, 1.3, [1, 0.75, 0.88, 0.7][i], 0];
						};
					},
					4, {
						// The fifth field is the glide's length, in steps.
						if(odd.not) { [[0, 0, 7, 1, 0], [8, a1, 6, 0.9, 5]] } {
							[[0, 0, 5, 1, 0], [6, a2, 4, 0.85, 3], [11, 0, 4, 0.9, 5]];
						};
					},
					5, {
						rhythm.collect { |ev, i|
							var idx = contour[i];
							// The second bar: the last note or two go somewhere else.
							if(vary and: { odd } and: { i > 0 } and: { i >= (rhythm.size - 2) }) { idx = (idx + 2) % 5 };
							[ev[0], idx, ev[1], if(i == 0) { 1 } { 0.8 + ((i % 3) * 0.06) },
								if((i > 0) and: { (i + bar) % 4 == 3 }) { 1 } { 0 }];
						};
					},
					6, {
						var len = [2.8, 3.4, 2.2, 3.6][ix.(q[5], 4)];
						[0, 4, 8, 12].collect { |st, i|
							var away = odd and: { i == 3 } and: { q[6] >= still };
							[st, if(away) { a1 } { 0 }, len, [1, 0.9, 0.96, 0.9][i], 0];
						};
					},
					7, {
						var len = [0.7, 0.8, 0.85, 0.65][ix.(q[5], 4)];
						[1, 2, 3, 5, 6, 7, 9, 10, 11, 13, 14, 15].collect { |st, i|
							var away = odd and: { i == 11 } and: { q[6] >= still };
							[st, if(away) { a1 } { 0 }, len, [0.82, 0.96, 0.88][i % 3], 0];
						};
					},
					8, {
						var len = [1.4, 1.8, 2.0, 1.2][ix.(q[5], 4)];
						[2, 6, 10, 14].collect { |st, i|
							var away = odd and: { i == 3 } and: { q[6] >= still };
							[st, if(away) { a1 } { 0 }, len, [0.92, 0.98, 0.94, 1][i], 0];
						};
					},
					9, {
						var len = [0.72, 0.82, 0.88, 0.68][ix.(q[5], 4)];
						[2, 3, 6, 7, 10, 11, 14, 15].collect { |st, i|
							var away = odd and: { i == 7 } and: { q[6] >= still };
							[st, if(away) { a1 } { 0 }, len, [0.96, 0.84][i % 2], 0];
						};
					},
					10, {
						var pat = [
							[[0, 2.5], [3, 2.2], [6, 1.6], [8, 2.5], [11, 2.2], [14, 1.6]],
							[[0, 3.0], [6, 1.8], [8, 3.0], [11, 1.8], [14, 1.8]],
							[[0, 2.2], [3, 1.8], [6, 1.8], [10, 1.8], [12, 1.8], [14, 1.5]]
						][ix.(q[5], 3)];
						pat.collect { |ev, i|
							var last = i == (pat.size - 1);
							var away = odd and: { last } and: { q[6] >= still };
							[ev[0], if(away) { a1 } { 0 }, ev[1], [1, 0.86, 0.95, 0.96, 0.86, 0.95][i % 6], 0];
						};
					},
					// The house styles: [step, length, chord tone]. The last
					// note of the second bar may go somewhere else, as in
					// the other locked styles.
					{
						// And the styles of the eighth batch ("Jungle and drum
						// and bass" in spec.md): 14 the sub roller, two or
						// three long notes a bar, the first sliding in; 15
						// reese steps, a note of a bar and a half and then two
						// or three short ones in the second bar; 16 the wobble,
						// one held note a bar, the second bar sometimes two.
						// And three of "New ground", batch 5: 17 grime, two
						// or three short stabs of a note and then a bar of
						// rest or one held note (the planner gives it a new
						// figure every block of eight bars); 18 log drum,
						// two bars of short notes that answer each other,
						// with the octave and the fifth; 19 slides, one or
						// two long notes a bar, each sliding into the next.
						// And one of MORE_BASS.md: 20 deep space, one
						// held anchor, an answer after the halftime snare
						// or on a pickup, and the end of the second bar
						// left empty.
						var pat = switch(style,
							20, { [
								[[[0, 7.0, 0], [10, 2.5, 2]], [[0, 5.0, 0], [10, 2.0, 0]]],
								[[[0, 6.0, 0], [14, 1.5, 2]], [[0, 7.0, 0]]],
								[[[0, 7.5, 0]], [[2, 4.0, 0], [10, 2.5, 4]]],
								[[[0, 6.0, 0], [10, 2.0, 0], [13, 1.5, 2]], [[0, 8.0, 0]]]
							][ix.(q[5], 4)][bar] },
							17, { if(odd.not) { [
								[[0, 1.5, 0], [3, 1.5, 0], [6, 2.0, 0]],
								[[0, 1.5, 0], [2, 1.5, 0], [8, 2.0, 0]],
								[[0, 2.0, 0], [6, 1.5, 0], [10, 2.0, 0]],
								[[0, 1.5, 0], [3, 2.0, 0]],
								[[0, 1.5, 0], [4, 1.5, 0], [7, 2.0, 2]],
								[[0, 2.0, 0], [10, 1.5, 0], [13, 1.5, 0]]
							][ix.(q[5], 6)] } { [
								[], [], [[0, 9.0, 0]], [[0, 6.0, 0]]
							][ix.((q[5] * 61.7) % 1, 4)] } },
							18, { [
								[[[0, 1.5, 0], [3, 1.2, 0], [6, 1.5, 4], [10, 1.2, 0], [13, 1.5, 2]],
									[[2, 1.2, 0], [5, 1.5, 2], [8, 1.2, 0], [11, 1.5, 4], [14, 1.2, 0]]],
								[[[0, 1.5, 0], [4, 1.2, 2], [7, 1.5, 0], [11, 1.5, 4]],
									[[1, 1.2, 0], [4, 1.5, 4], [7, 1.2, 2], [10, 1.5, 0], [14, 1.5, 0]]],
								[[[0, 1.2, 0], [2, 1.2, 0], [5, 1.5, 4], [8, 1.2, 0], [11, 1.5, 2], [14, 1.2, 0]],
									[[3, 1.5, 0], [6, 1.2, 2], [9, 1.5, 4], [12, 1.5, 0]]],
								[[[0, 1.5, 0], [3, 1.5, 4], [7, 1.2, 0], [10, 1.5, 2], [14, 1.2, 0]],
									[[0, 1.2, 0], [3, 1.2, 2], [6, 1.5, 0], [9, 1.2, 4], [13, 1.5, 0]]]
							][ix.(q[5], 4)][bar] },
							19, { [
								[[[0, 9.0, 0], [10, 5.5, 4]], [[0, 7.5, 2], [8, 7.5, 0]]],
								[[[0, 15.5, 0]], [[0, 7.5, 4], [8, 7.5, 0]]],
								[[[0, 7.5, 0], [8, 7.5, 2]], [[0, 11.5, 4], [12, 3.5, 0]]],
								[[[0, 11.5, 0], [12, 3.5, 2]], [[0, 15.5, 4]]]
							][ix.(q[5], 4)][bar] },
							14, { [
								[[0, 7.0, 0], [8, 4.0, 0], [12, 3.5, 2]],
								[[0, 5.0, 0], [6, 6.0, 0], [12, 3.5, 1]],
								[[0, 3.0, 0], [4, 7.0, 0], [12, 3.5, 2]],
								[[0, 7.0, 0], [10, 5.5, 0]]
							][ix.(q[5], 4)] },
							15, { if(odd.not) { [[0, 22.0, 0]] } { [
								[[8, 1.5, 1], [11, 1.5, 1], [14, 1.5, 2]],
								[[10, 1.5, 2], [13, 2.0, 1], [15, 1.0, 0]],
								[[8, 2.0, 1], [12, 1.5, 2], [14, 1.5, 1]],
								[[6, 1.5, 2], [12, 2.0, 1], [14, 1.5, 0]]
							][ix.(q[5], 4)] } },
							16, { if(odd.not) { [[0, 15.5, 0]] } { [
								[[0, 15.5, 0]],
								[[0, 7.5, 0], [8, 7.5, 2]],
								[[0, 11.5, 0], [12, 3.5, 1]],
								[[0, 7.5, 0], [8, 7.5, 4]]
							][ix.(q[5], 4)] } },
							11, { [
								[[2, 0.9, 0], [3, 0.9, 0], [6, 1.2, 0], [10, 0.9, 0], [11, 0.9, 4], [14, 1.4, 0]],
								[[3, 1.0, 0], [6, 1.0, 0], [7, 0.9, 4], [10, 1.2, 0], [14, 1.0, 0], [15, 0.8, 0]],
								[[2, 1.2, 0], [5, 0.9, 0], [7, 0.9, 0], [10, 1.2, 4], [13, 0.9, 0], [15, 0.8, 0]],
								[[1, 0.8, 0], [3, 1.0, 0], [6, 1.4, 0], [9, 0.8, 0], [11, 1.0, 4], [14, 1.4, 0]]
							][ix.(q[5], 4)] },
							12, { [
								[[0, 2.4, 0], [3, 2.4, 0], [6, 2.5, 4], [10, 2.4, 0], [13, 2.2, 2]],
								[[0, 2.4, 0], [3, 2.6, 4], [7, 2.4, 0], [10, 2.6, 2], [14, 1.8, 0]],
								[[0, 1.6, 0], [2, 1.6, 0], [6, 1.6, 4], [8, 1.8, 0], [11, 1.8, 0], [14, 1.6, 3]],
								[[0, 2.4, 0], [3, 1.6, 0], [6, 1.8, 3], [8, 2.4, 4], [11, 2.4, 0], [14, 1.6, 2]]
							][ix.(q[5], 4)] },
							{ [
								[[0, 3.0, 0], [7, 2.0, 0], [10, 3.5, 0]],
								[[0, 5.0, 0], [11, 2.0, 0], [14, 1.8, 4]],
								[[3, 3.0, 0], [8, 2.5, 0], [11, 3.0, 0]],
								[[0, 2.0, 0], [3, 4.0, 0], [10, 2.0, 0], [13, 2.5, 0]]
							][ix.(q[5], 4)] }
						);
						pat.collect { |ev, i|
							var last = i == (pat.size - 1);
							var away = odd and: { last } and: { q[6] >= still };
							[ev[0], if(away) { a1 } { ev[2] }, ev[1], [1, 0.88, 0.95, 0.9, 0.96, 0.88][i % 6], if((style == 14) and: { i == 0 }) { 1 } { if(style == 19) { 4 } { 0 } }];
						};
					}
				);
			};
			// More melodic. The thresholds above only move the odds, and
			// for many a riddim the whole range of the dial gave the same
			// line (Eli, 2026-12-26: "largely the same"). So below the
			// default, roots and octaves after a bar's first note turn
			// into thirds and sevenths, more of them the further it goes.
			if(tune > 0) {
				ph = ph.collect { |evs, bar|
					evs.collect { |e, i|
						var h = ((q[(i + (bar * 3)) % 8] * 7.13) + (i * 0.37) + (bar * 0.61)) % 1;
						if((i > 0) and: { [0, 4].includes(e[1]) } and: { h < (tune * 0.8) }) {
							[e[0], if(((h * 97) % 1) < 0.5) { 1 } { 3 }, e[2], e[3], e[4]];
						} { e };
					};
				};
			};
			if(restOdd and: { [1, 3, 5].includes(style) }) { ph[1] = ph[1].keep(1) };
			ph;
		};
		// Off the one: a bar's downbeat note waits for the "and" of one or
		// for beat two, and is that much shorter. A bar whose next note is
		// already there keeps its downbeat. `v` and `w` are random numbers.
		offbeat = { |ph, v, w|
			ph.collect { |bar, bi|
				var to = if(v < 0.5) { 2 } { 4 }, first = bar.detect { |e| e[0] == 0 };
				if(first.notNil and: { (bi == 0) or: { w < 0.6 } }
						and: { bar.every { |e| (e === first) or: { e[0] > to } } }) {
					bar.collect { |e| if(e === first) { [to, e[1], (e[2] - to).max(1), e[3], e[4]] } { e } };
				} { bar };
			};
		};
		// A phrase as notes: one bar for each bar of the chord cycle, in
		// semitones from the key's root. `up` lifts it for the second bass.
		// `form` is how the two bars are laid over the riddim:
		//   0  as they are, round and round
		//   4  four bars: the first, the second, the first, and an empty
		//      bar for the echo to answer in
		//   3  a cycle of three bars (first, second, first) against the
		//      drums' four and the plan's eight
		//   5  a figure of five beats: the first bar and the next downbeat,
		//      twenty sixteenths, round and round across the bar lines
		// The sequencer plays bar (n mod the pattern's length), so each
		// form is written out until it meets the chord cycle again.
		render = { |ph, up = 0, form = 0|
			var note = { |e, bar, st|
				var tn = tones.(r[\chords][r[\chordBars][bar % cycle]]);
				[st, fit.(tn[e[1]]) + up, e[2], e[3], e[4]];
			};
			switch(form,
				4, { 4.collect { |bar| if(bar == 3) { [] } { ph[bar % 2].collect { |e| note.(e, bar, e[0]) } } } },
				3, { (3 * cycle.max(2)).collect { |bar| [ph[0], ph[1], ph[0]][bar % 3].collect { |e| note.(e, bar, e[0]) } } },
				5, {
					var fig = ph[0] ++ ph[1].select { |e| e[0] < 4 }.collect { |e| [e[0] + 16] ++ e.drop(1) };
					var bars = Array.fill(5 * cycle.max(2), { List.new });
					(4 * cycle.max(2)).do { |k| fig.do { |e|
						var st = (k * 20) + e[0], bar = (st / 16).floor.asInteger;
						bars[bar].add(note.(e, bar, st - (bar * 16)));
					} };
					bars.collect(_.asArray);
				},
				{
					cycle.max(2).collect { |bar|
						var tn = tones.(r[\chords][r[\chordBars][bar % cycle]]);
						ph[bar % 2].collect { |e| [e[0], fit.(tn[e[1]]) + up, e[2], e[3], e[4]] };
					};
				}
			);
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
		if(xFourFloor and: { xDancehall.not }) {
			var st = snareBars[0][0][2];
			var baseSn = [[4, 0.85, st], [12, 0.9, st]];
			snareBars = [baseSn, baseSn, baseSn, baseSn ++ fill];
		};
		if(xDancehall) {
			var st = snareBars[0][0][2].max(0.55);
			var dembow = [[3, 0.85, st * 0.7], [6, 1.0, st], [11, 0.85, st * 0.7], [14, 1.0, st]];
			snareBars = [dembow, dembow, dembow, dembow ++ [[15, 0.5, 0.3]]];
		};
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
		if(xDancehall) {
			hatBar = 8.collect { |i| [i * 2, if(i.odd) { 0.85 } { 0.45 }, 0.03] } ++ [[15, 0.4, 0.02]];
		};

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
			bass: render.(basePhrase.(if(asked > 0) { asked } { choose.(q[0]) }, q)),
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

		// Life: 10 to 20 minutes, in whole phrases, and then the airlock: a
		// few bars with the band out and the echo still turning, never
		// silence.
		barDur = 240 / r[\bpm];
		// Shorter songs (`feel_short`) brings that down, to 3 to 6 at 1.
		minutes = (10 - (7 * xShort)) * (1 + rnd.value);
		// Gap between tracks (`feel_gap`) is the share of those 5 to 9
		// seconds that is kept, never less than a bar: at 1 it is what it
		// was.
		r[\airlock] = (((5 + (rnd.value * 4)) * (feel[\gap] ? 1).clip(0, 1)) / barDur).ceil.asInteger.max(1);
		lifeBars = ((minutes * 60 / barDur) / 16).round.asInteger * 16;
		r[\bars] = lifeBars + r[\airlock];
		r[\name] = "% in % %".format(
			(onedrop: "one-drop", rockers: "rockers", steppers: "steppers")[r[\skeleton]],
			names[r[\root] % 12], (dorian: "minor (dorian)", phrygian: "phrygian", ionian: "major", mixolydian: "major (mixolydian)")[r[\mode]] ? "minor");
		// ---- the plan -------------------------------------------------
		// The riddim is planned in blocks of eight bars. The plan is the
		// machine's model of boredom. It keeps, for six dimensions of the
		// music, how many blocks each has gone without changing:
		//   pitch     which notes the bass phrase uses
		//   place     where in the bar they fall
		//   dur       how long they are
		//   spectrum  which of the bass's characters it leans to
		//   dyn       how hard the bass plays
		//   density   which instruments play, and whether a second bass does
		// The longer a dimension has stood still the more it wants to
		// move. But each change costs one from a novelty budget that fills
		// slowly (the Restless dial sets how slowly), so the dimensions
		// compete and only one or two move at a time. The bass phrase is
		// never written afresh inside a chapter: one note moves, splits,
		// merges with its neighbour, is dropped, or a quiet passing note
		// arrives and grows into the phrase. Every phrase is remembered,
		// and now and then one from minutes ago comes back.
		{
			var rp = rngMake.(ctx[\seedMix].(seed, 8380)), u = { rp.value };
			var restless = (feel[\restless] ? 0.5).clip(0, 1);
			var nBlocks = (lifeBars / 8).ceil.asInteger + 1;
			var dims = [\pitch, \place, \dur, \spectrum, \dyn, \density];
			var stale = IdentityDictionary.new, budget = 0;
			var style = 0, phrase, left = 0, history = List.new, phrases = List.new, mids = List.new;
			var off = [], lean = -1, dyn = 1, duet = 0, duetKind = 0, midPh;
			// The experiments' own random numbers: five for every chapter,
			// drawn whether or not a dial asks for anything, so that moving
			// one dial leaves what the others chose alone.
			var rx = rngMake.(ctx[\seedMix].(seed, 9490)), form = 0, offOne = false;
			var layers = [\hat, \skank, \organ, \stab];
			// Switch-up (`x_switch`): every chapter gets a second phrase,
			// which the bass may come back from a drop with. A generator
			// of its own, twenty-eight numbers a chapter whatever is made
			// of them, so the plan is what it was.
			var rs = rngMake.(ctx[\seedMix].(seed, 9900)), switches = List.new;
			var topTone = r[\chords].collect(_.size).minItem;
			// The bass's subject (`x_subject`). A phrase has two or three
			// landmarks: its first note, its last (the late answer), and
			// its longest. For the first blocks of a chapter (two at the
			// least, six with the dial full) they are left alone, no old
			// phrase is brought back over them, and the notes around them
			// change one at a time, so that there is something to know the
			// phrase by while it develops. At 0 the plan is as it was.
			// `marks` holds [bar, step] pairs.
			var marks = [], age = 0, kept = false, moves = 0;
			// The soft half of a locked style's accent, as [bar, step]: the
			// rule that grows a passing note leaves these as the chapter
			// wrote them.
			var soft = [];
			// Grime (`feel_bass` 17) has a new figure every block: eight
			// numbers a block from a generator of its own, drawn only
			// under that style.
			var rg = rngMake.(ctx[\seedMix].(seed, 9960)), grimeFig = -1;
			var grime = {
				var q = 8.collect { rg.value }, i = ix.(q[5], 6);
				// (Never the figure of the block before.)
				if(i == grimeFig) { i = (i + 1) % 6; q[5] = (i + ((q[5] * 6) % 1)) / 6 };
				grimeFig = i;
				basePhrase.(17, q);
			};
			// Grime in eight-bar A and B (`x_grime_ab`; MORE_BASS.md): one
			// figure for the chapter, A, in every other block, and between
			// them B, which is A with one thing changed: its first stab two
			// sixteenths late, an early cut to silence, or a slide up into
			// its last note. The same eight numbers a block.
			var grimeA, grimeN = 0;
			var grimeB = { |q|
				var k = ix.(q[7], 3), b, tries = 0;
				while { b.isNil and: { tries < 3 } } {
					var c = grimeA.collect { |bar| bar.collect { |e| e.copy } };
					switch((k + tries) % 3,
						0, { if(c[0].notEmpty and: { c[0][0][0] == 0 } and: { c[0].drop(1).every { |e| e[0] >= 3.5 } }) { c[0][0][0] = 2 } },
						1, { c[0] = c[0].select { |e| e[0] < 6 }; c[1] = [] },
						{ if(c[0].size > 1) { c[0].last[1] = topTone; c[0].last[4] = 2 } });
					if(c != grimeA) { b = c };
					tries = tries + 1;
				};
				b ? grimeA.collect { |bar| bar.collect { |e| e.copy } };
			};
			var grimeAB = {
				var q = 8.collect { rg.value };
				if(grimeA.isNil) { grimeA = basePhrase.(17, q); grimeN = 0 };
				grimeN = grimeN + 1;
				if(grimeN.odd) { grimeA.collect { |bar| bar.collect { |e| e.copy } } } { grimeB.(q) };
			};
			var isMark = { |bi, st| kept and: { marks.any { |m| (m[0] == bi) and: { m[1] == st } } } };
			var copy = { |ph| ph.collect { |bar| bar.collect { |e| e.copy } } };
			var count = { |ph| ph[0].size + ph[1].size };
			var free = { |bar, st| bar.every { |e| (e[0] - st).abs >= 1 } };
			var sort = { |ph| ph.collect { |bar| bar.sort { |a, b| a[0] < b[0] } } };
			// Any note but a downbeat: [bar, index], or nil.
			var anyNote = { |ph|
				var c = List.new;
				ph.do { |bar, bi| bar.do { |e, i| if((e[0] > 0) and: { isMark.(bi, e[0]).not }) { c.add([bi, i]) } } };
				if(c.isEmpty) { nil } { c[ix.(u.(), c.size)] };
			};
			var passing = { |ph|
				var bi = ix.(u.(), 2), st = [3, 6, 7, 10, 11, 13, 14][ix.(u.(), 7)];
				if(free.(ph[bi], st) and: { ph[bi].size < 5 }) {
					ph[bi] = ph[bi].add([st, altOf.(u.(), u.()), 1.5, 0.4, 0]);
				};
			};
			var mutate = { |dim|
				var ph = copy.(phrase), at = anyNote.(ph), e;
				if(at.notNil) { e = ph[at[0]][at[1]] };
				if(style >= 6) {
					// Locked techno / psytrance bass: never move, merge, drop or duet
					// away from the grid; evolve length, dynamics, timbre and
					// upper-layer density instead.
					switch(dim,
						\pitch, {
							var lastIdx = if(style >= 10) { ph[1].size - 1 } { switch(style, 7, { 11 }, 9, { 7 }, { 3 }) };
							if(kept.not and: { u.() >= still } and: { lastIdx >= 0 } and: { ph[1].size > lastIdx }) {
								var to = altOf.(u.(), u.());
								ph[1][lastIdx][1] = if(ph[1][lastIdx][1] == 0) { to } { 0 };
							};
						},
						\place, { },
						\dur, {
							// (Reese steps and the wobble are their lengths: a
							// long note and short ones. Nothing is drawn.)
							if(style >= 15) { } {
							if((style >= 10) or: { xSubj > 0 }) {
								var mul = [0.78, 0.92, 1.0, 1.15][ix.(u.(), 4)];
								var loD = if([7, 9].includes(style)) { 0.55 } { if(style == 11) { 0.6 } { if(style == 14) { 2.5 } { 0.8 } } };
								var hiD = switch(style, 13, { 5.5 }, 14, { 7.5 }, 15, { 22 }, 16, { 15.5 }, 7, { 0.95 }, 9, { 0.95 }, 6, { 3.6 }, 8, { 2.2 }, { 3.4 });
								ph = ph.collect { |bar| bar.collect { |x| [x[0], x[1], (x[2] * mul).clip(loD, hiD).round(0.1), x[3], x[4]] } };
							} {
								var len = switch(style,
									6, { [2.0, 2.6, 3.2, 3.6][ix.(u.(), 4)] },
									8, { [1.2, 1.5, 1.8, 2.0][ix.(u.(), 4)] },
									{ [0.65, 0.75, 0.85, 0.92][ix.(u.(), 4)] }
								);
								ph = ph.collect { |bar| bar.collect { |x| [x[0], x[1], len, x[3], x[4]] } };
							};
							};
						},
						\density, {
							var who = layers[ix.(u.(), layers.size)];
							if(off.includes(who)) {
								if(u.() > (sparse * 0.6)) { off = off.reject { |x| x == who } };
							} {
								if(off.size < 2) { off = off ++ [who] };
							};
						},
						\spectrum, { lean = (lean + 1 + ix.(u.(), 4)) % 5 },
						\dyn, { dyn = [0.8, 0.88, 0.95, 1, 1.05][ix.(u.(), 5)] }
					);
				} {
					switch(dim,
						\pitch, {
							if(e.isNil or: { u.() < 0.4 }) { passing.(ph) } {
								var to = altOf.(u.(), u.());
								e[1] = if(to != e[1]) { to } { if(e[1] == 0) { 2 } { 0 } };
							};
						},
						\place, {
							if(e.isNil or: { u.() < 0.3 }) {
								// Anticipate: a pickup into the next downbeat.
								if(free.(ph[1], 15)) { ph[1] = ph[1].add([15, 0, 1, 0.8, 0]) };
							} {
								var to = (e[0] + if(u.() < 0.5) { -1 } { 1 }).clip(1, 15);
								if(free.(ph[at[0]], to)) { e[0] = to };
							};
						},
						\dur, {
							var bi = ix.(u.(), 2), bar = ph[bi], v = u.(), long = bar.detect { |x| (x[2] >= 4) and: { isMark.(bi, x[0]).not } };
							case
							{ (v < 0.35) and: { long.notNil } and: { bar.size < 5 } } {
								// Split a long note in two.
								var half = (long[2] / 2).round(0.5), st = long[0] + half.ceil;
								if((st <= 15) and: { free.(bar, st) }) {
									long[2] = half;
									ph[bi] = bar.add([st, long[1], half, long[3] * 0.85, 0]);
								};
							}
							{ (v < 0.65) and: { bar.size >= 2 } } {
								// Merge a note with the one after it.
								var i = ix.(u.(), bar.size - 1);
								if(isMark.(bi, bar[i][0]).not and: { isMark.(bi, bar[i + 1][0]).not }) {
									bar[i][2] = (bar[i + 1][0] - bar[i][0]) + bar[i + 1][2];
									bar.removeAt(i + 1);
								};
							}
							{ if(e.notNil) { e[2] = (e[2] * if(u.() < 0.5) { 1.6 } { 0.6 }).clip(1, 12).round(0.5) } };
						},
						\density, {
							var v = u.();
							case
							{ (v < 0.3) and: { at.notNil } and: { count.(ph) > 2 } } {
								// Drop a note the listener has learned to expect.
								ph[at[0]].removeAt(at[1]);
							}
							{ v < 0.5 } { passing.(ph) }
							{ v < 0.7 } { duet = 2; duetKind = ix.(u.(), 2) }
							{
								// An instrument leaves or comes back. Sparser
								// makes leaving the likelier.
								var who = layers[ix.(u.(), layers.size)];
								if(off.includes(who)) {
									if(u.() > (sparse * 0.6)) { off = off.reject { |x| x == who } };
								} {
									if(off.size < 2) { off = off ++ [who] };
								};
							};
						},
						\spectrum, { lean = (lean + 1 + ix.(u.(), 4)) % 5 },
						\dyn, { dyn = [0.8, 0.88, 0.95, 1, 1.05][ix.(u.(), 5)] }
					);
				};
				phrase = sort.(ph);
			};

			// ---- BASSLINE_VARIETY.md ---------------------------------------
			// Unlock (`x_bass_unlock`, step 2): a locked style keeps its
			// rhythm and is let to change pitch. Every `unlEvery` blocks (4
			// at a touch of the dial, 1 with it and Restless full) the end
			// of the second bar goes to another note of the chord for a
			// block or two and comes back: a turnaround. What plays it is a
			// copy: the plan's phrase is not touched. Three kinds: the last
			// beat (all of it, so four sixteenths of a rolling bass move
			// together); the last beat and the one before, to two notes;
			// and, over half the dial, the first half of the second bar
			// from the root to the fifth or the seventh. A chapter's first
			// is always the first kind. Four numbers a block from a
			// generator of its own. Not grime, which has a new figure
			// every block.
			var ru = rngMake.(ctx[\seedMix].(seed, 9970)), unlWait = 0, unlLeft = 0, unlKind = 0, unlTo = 2, unlTo2 = 4, unlN = 0, unlOn = false;
			var unlEvery = (4 - (3 * xUnlock * (0.4 + (0.6 * restless)))).round.asInteger.clip(1, 4);
			var unlock = { |ph|
				var c = copy.(ph), z = 4.collect { ru.value }, tail;
				if(unlLeft <= 0) {
					if(unlWait <= 0) {
						unlKind = if(unlN == 0) { 0 } { if(z[0] < 0.45) { 0 } { if((z[0] < 0.8) or: { xUnlock <= 0.5 }) { 1 } { 2 } } };
						unlTo = altOf.(z[1], z[2]).min(topTone);
						unlTo2 = if(unlTo == 2) { 4.min(topTone) } { 2 };
						unlLeft = if((unlEvery >= 2) and: { z[3] < 0.35 }) { 2 } { 1 };
						unlWait = unlEvery - unlLeft;
						unlN = unlN + 1;
					} { unlWait = unlWait - 1 };
				};
				unlOn = (unlLeft > 0) and: { c[1].notEmpty };
				if(unlLeft > 0) { unlLeft = unlLeft - 1 };
				if(unlOn) {
					tail = c[1].select { |e| e[0] >= 12 };
					if(tail.isEmpty) { tail = [c[1].last] };
					if(unlKind == 2) {
						c[1].do { |e| if((e[0] < 8) and: { e[1] == 0 }) { e[1] = if(unlTo == 2) { 2 } { 3.min(topTone) } } };
					} {
						tail.do { |e| e[1] = if(e[1] == unlTo) { 0 } { unlTo } };
						if(unlKind == 1) {
							// (Not a note the first part has just moved: where
							// the bar ends in its third beat that note is the tail.)
							c[1].do { |e| if((e[0] >= 8) and: { e[0] < 12 } and: { tail.any { |t| t === e }.not }) { e[1] = if(e[1] == unlTo2) { 0 } { unlTo2 } } };
						};
					};
					c;
				} { ph };
			};
			// More notes (`x_bass_notes`, step 3): a pass over a phrase as
			// it is played, so it is the same for every style. It adds
			// notes that are not the chord's:
			//   an approach   a short note a semitone under or over a note,
			//        on the sixteenth before it: into the next bar's first
			//        note (half the bars at full, and half again as often
			//        where the chord changes there), or into a note of this
			//        bar (a quarter). Into a bar line the dub and dubstep
			//        styles may take the flat seventh, a tone under.
			//   a passing note   between two notes a third or more apart
			//        with three sixteenths or more between them, a note of
			//        the scale that is between them (half the bars).
			//   an octave   a note of the second half of a bar up an
			//        octave, or down where up is too high (a bar in four).
			// `x_bass_notes_kind` picks: under a quarter all three, then
			// approaches only, passing notes only, octaves only. An added
			// note is short (three quarters of a sixteenth, a passing note
			// one) and quiet (0.7 or 0.65 of the note it leads to). The
			// note that was sounding there is cut to make room; where a
			// short note already has the sixteenth, that note takes the
			// pitch and nothing is added (a rolling bass has no room).
			// A locked style gets nothing new on a step its kick has.
			// Nothing is added under a note held over from the bar before,
			// or where the kick lands under a long note, or into a note
			// that is slid into. Nothing goes under the riddim's lowest
			// note but one, or over its highest. Eight numbers a bar from
			// a generator of its own (Switch-up's phrases have another).
			var rn = rngMake.(ctx[\seedMix].(seed, 9980)), rn2 = rngMake.(ctx[\seedMix].(seed, 9981));
			var floorOf = low + 1, ceilOf = low + 19, kickSteps = kickBar.collect { |e| e[0] };
			var more = { |pat, gen, style|
				var n = pat.size, out = pat.collect { |bar| bar.collect { |e| e.copy } };
				var doApp = xKind < 0.5, doPass = (xKind < 0.25) or: { (xKind >= 0.5) and: { xKind < 0.75 } }, doOct = (xKind < 0.25) or: { xKind >= 0.75 };
				var dubFam = (style <= 5) or: { [14, 15, 16, 19, 20].includes(style) };
				var put = { |bi, slot, semi, lvl, len|
					var at = out[bi].detect { |e| (e[0] - slot).abs < 1 }, held = out[bi].detect { |e| (e[0] < slot) and: { (e[0] + e[2]) > slot } };
					var ok = out[(bi - 1) % n].any { |e| ((e[0] + e[2]) - 16) > slot }.not;
					// (Where two notes are already sounding, a slide into a
					// slide, there is no room to make.)
					if(out[bi].count { |e| (e[0] < slot) and: { (e[0] + e[2]) > slot } } > 1) { ok = false };
					if(ok and: { at.notNil }) {
						if((at[2] <= 1.2) and: { at[0] > 0 } and: { at[4] == 0 }) { at[1] = semi };
						ok = false;
					};
					// (A locked style is its rhythm: nothing new where its
					// kick lands, and in the two rolling ones nothing new
					// at all, only a sixteenth that takes another pitch.)
					if(ok and: { style >= 6 } and: { [7, 9].includes(style) or: { kickSteps.any { |s| s == slot } } }) { ok = false };
					// (A held note gives up four tenths of its length at the
					// most: a drone cut in half is not a drone.)
					if(ok and: { held.notNil }) {
						if(((held[2] >= 4) and: { kickSteps.any { |s| s == slot } }) or: { (slot - held[0]) < 0.5 } or: { (slot - held[0]) < (0.6 * held[2]) }) { ok = false } { held[2] = slot - held[0] };
					};
					if(ok) { out[bi] = out[bi].add([slot, semi, len, lvl.round(0.01), 0]).sort { |a, b| a[0] < b[0] } };
				};
				var near = { |p, z, line|
					var dn = (p - 1) >= floorOf, up = (p + 1) <= ceilOf;
					if(line and: { dubFam } and: { z < 0.3 } and: { (p - 2) >= floorOf }) { p - 2 } {
						if(dn and: { up.not or: { ((z * 7.3) % 1) < 0.6 } }) { p - 1 } { if(up) { p + 1 } { nil } } };
				};
				n.do { |bi|
					var z = 8.collect { gen.value }, nb = out[(bi + 1) % n], was;
					if(doOct and: { z[0] < (xNotes * 0.25) }) {
						var c = out[bi].select { |e| (e[0] >= 8) and: { e[4] == 0 } };
						if(c.notEmpty) {
							var e = c[ix.(z[1], c.size)];
							if((e[1] + 12) <= ceilOf) { e[1] = e[1] + 12 } { if((e[1] - 12) >= floorOf) { e[1] = e[1] - 12 } };
						};
					};
					// (What is led to and passed between is the phrase's own
					// notes, as they stand here, not one this pass has added.)
					was = out[bi].collect { |e| e.copy };
					// (Joined, `x_bass_join`; Eli, 2027-01-01, q310, of more
					// chords on dub plate: "maybe passing notes when the end
					// of one is the same as the start of the next?". Where
					// the bass says the same note on both sides of a bar
					// line, the sixteenth before the line leads into the
					// new bar, as an approach does, in the dial's share of
					// such places and whatever More notes and its kinds
					// are. The reading is the agent's: the last note of a
					// bar and the first of the next, whether or not the
					// chord changes there (it is one bar line in 45 of
					// those where it does). At 0 nothing.)
					if((nb.notEmpty and: { nb[0][0] == 0 } and: { nb[0][4] == 0 }) and: {
							var change = r[\chordBars][bi % cycle] != r[\chordBars][(bi + 1) % cycle];
							((xJoin > 0) and: { was.notEmpty } and: { was.last[1] == nb[0][1] } and: { was.last[0] < 15 } and: { z[7] < xJoin })
							or: { doApp and: { z[2] < (xNotes * 0.5 * if(change) { 1.5 } { 1 }) } } }) {
						var s = near.(nb[0][1], z[5], true);
						if(s.notNil) { put.(bi, 15, s, nb[0][3] * 0.7, 0.75) };
					};
					if(doApp and: { z[3] < (xNotes * 0.25) }) {
						var c = was.select { |e| (e[0] >= 2) and: { e[0] == e[0].floor } and: { e[4] == 0 } };
						if(c.notEmpty) {
							var e = c[ix.(z[4], c.size)], s = near.(e[1], (z[5] * 3.7) % 1, false);
							if(s.notNil) { put.(bi, e[0] - 1, s, e[3] * 0.7, 0.75) };
						};
					};
					if(doPass and: { z[6] < (xNotes * 0.5) }) {
						var bar = was, done = false;
						(bar.size - 1).do { |i|
							var a = bar[i], b = bar[i + 1];
							if(done.not and: { (b[1] - a[1]).abs >= 3 } and: { (b[0] - a[0]) >= 3 } and: { b[4] == 0 }) {
								var lo = a[1].min(b[1]), hi = a[1].max(b[1]), mid = (a[1] + b[1]) / 2, best = nil;
								((lo + 1) .. (hi - 1)).do { |s|
									if(scale.includes(s.asInteger % 12) and: { best.isNil or: { (s - mid).abs < (best - mid).abs } }) { best = s } };
								if(best.notNil) { put.(bi, a[0].floor + ((b[0] - a[0]) / 2).floor, best, b[3] * 0.65, 1); done = true };
							};
						};
					};
				};
				out;
			};
			// The turnaround bar (`x_bass_turn`): the phrase is two bars,
			// so it began again every two. With this up a block's phrase
			// is written out to eight bars (under half the dial) or four
			// (from half), and the last of them is another bar: its second
			// half a fifth up (a fourth down where that is too high); or
			// its last beat left empty but for a pickup into the one; or
			// its last beat a fill of three sixteenths, the middle one an
			// octave or a fifth up. One kind for the chapter. The dial is
			// the share of blocks that have it (twice the dial under a
			// half). One number a chapter and two a block from a generator
			// of its own. Only a phrase laid out as it is or in threes (not
			// four bars, whose fourth is empty, or five beats).
			var rt = rngMake.(ctx[\seedMix].(seed, 9990)), turnKind = 0, turnOn = false;
			var turn = { |pat, len|
				var n = pat.size;
				if(((len % n) != 0) or: { pat.every { |b| b.isEmpty } }) { turnOn = false; pat } {
					var out = len.collect { |i| pat[i % n].collect { |e| e.copy } }, last, tries = 0, same = true;
					var lift = { |p, by| if((p + by) <= ceilOf) { p + by } { if((p + by - 12) >= floorOf) { p + by - 12 } { p } } };
					// (A kind that leaves this bar as it was, a fifth up where
					// the bar has one note on the one, gives way to the next.)
					while { same and: { tries < 4 } } {
					last = out[len - 1].collect { |e| e.copy };
					switch((turnKind + tries) % 4,
						0, { last.do { |e| if((e[0] >= 8) and: { e[4] == 0 }) { e[1] = lift.(e[1], 7) } } },
						1, {
							var first = out[0].detect { |e| e[0] == 0 };
							last = last.select { |e| e[0] < 12 };
							last.do { |e| if((e[0] + e[2]) > 12) { e[2] = (12 - e[0]).max(0.5) } };
							if(first.notNil) { last = last.add([15, first[1], 0.75, (first[3] * 0.7).round(0.01), 0]) };
						},
						{
							var before = last.select { |e| e[0] < 12 }, ref = if(before.notEmpty) { before.last } { last.first };
							last = before;
							last.do { |e| if((e[0] + e[2]) > 12) { e[2] = (12 - e[0]).max(0.5) } };
							if(ref.notNil) {
								last = last ++ [[12, ref[1], 0.8, (ref[3] * 0.8).round(0.01), 0],
									[13, lift.(ref[1], if(((turnKind + tries) % 4) == 2) { 12 } { 7 }), 0.8, (ref[3] * 0.7).round(0.01), 0],
									[14, ref[1], 0.8, (ref[3] * 0.85).round(0.01), 0]];
							};
						});
					same = last == out[len - 1];
					tries = tries + 1;
					};
					out[len - 1] = last;
					out;
				};
			};
			// What a block's phrase goes through on its way out.
			var fin = { |pat, style, form|
				var p = pat;
				if((xNotes > 0) or: { xJoin > 0 }) { p = more.(p, rn, style) };
				if(xTurn > 0) {
					var z = 2.collect { rt.value };
					turnOn = ((form == 0) or: { form == 3 }) and: { z[0] < if(xTurn < 0.5) { xTurn * 2 } { xTurn } };
					// (In threes the phrase is six bars or twelve already:
					// its last bar is the one.)
					if(turnOn) { p = turn.(p, if(form == 3) { p.size } { if(xTurn < 0.5) { 8 } { 4 } }) };
				};
				p;
			};
			var chapStyles = List.new, played;

			dims.do { |d| stale[d] = 0 };
			r[\plan] = nBlocks.collect { |k|
				var label, n = 0, applied = 0, ranked;
				if(left <= 0) {
					// A new chapter: another style, and a phrase from it.
					var was = style, q8, zOff = 0;
					style = if(asked > 0) { asked } { choose.(u.()) };
					if((asked == 0) and: { style == was }) { style = choose.(u.()) };
					if(within and: { chapStyles.notEmpty }) {
						var others = bassPool.select { |s| (s > 0) and: { s != was } };
						if(others.notEmpty) { style = others[ix.(rw.value, others.size)] };
					};
					q8 = 8.collect { u.() };
					grimeA = nil;
					phrase = basePhrase.(style, q8);
					left = 6 + ix.(u.(), 7);
					if(within) { left = 4 + ((left - 6) div: 3) };
					{
						var z = 5.collect { rx.value };
						form = if(z[0] < xPoly) { if(z[1] < 0.5) { 3 } { 5 } } { if(z[2] < xFour) { 4 } { 0 } };
						offOne = z[3] < xOff;
						// The locked styles keep every onset: a four-bar form
						// would empty their fourth bar, five beats would walk
						// the figure round the meter, and off the one would
						// move the downbeat. ("In threes" only reorders whole
						// bars, so it stays.)
						if(style >= 6) {
							if((form == 4) or: { form == 5 }) { form = 0 };
							offOne = false;
						};
						if(offOne) { phrase = offbeat.(phrase, z[4], (z[4] * 7.3) % 1) };
						zOff = z[4];
					}.value;
					[\pitch, \place, \dur].do { |d| stale[d] = 0 };
					marks = []; soft = []; age = 0; kept = false;
					unlWait = (unlEvery - 1).max(1); unlLeft = 0; unlN = 0;
					if(xTurn > 0) { turnKind = ix.(rt.value, 4) };
					chapStyles.add(style);
					if((xSubj > 0) and: { style < 6 }) {
						var long = nil;
						if(phrase[0].notEmpty) { marks = marks.add([0, phrase[0].first[0]]) };
						if(phrase[1].notEmpty) { marks = marks.add([1, phrase[1].last[0]]) };
						phrase.do { |bar, bi| bar.do { |e| if(long.isNil or: { e[2] > long[2] }) { long = [bi, e[0], e[2]] } } };
						if(long.notNil and: { marks.any { |m| (m[0] == long[0]) and: { m[1] == long[1] } }.not }) {
							marks = marks.add([long[0], long[1]]);
						};
					};
					// Locked styles (`feel_bass` 6 to 13): a subject is a
					// recurring 2-bar accent and length contour imprinted at
					// chapter start and preserved by proportional `dur` edits.
					if((xSubj > 0) and: { style >= 6 } and: { phrase[0].notEmpty } and: { phrase[1].notEmpty }) {
						var s0 = ix.(q8[7], phrase[0].size), s1 = ix.((q8[7] * 13.7) % 1, phrase[1].size);
						var loD = if([7, 9].includes(style)) { 0.55 } { 0.6 };
						phrase = copy.(phrase);
						phrase[0][s0][3] = (phrase[0][s0][3] * (1 + (0.14 * xSubj))).min(1.12).round(0.01);
						if(phrase[0].size >= 2) {
							var b0 = (s0 + 1) % phrase[0].size;
							phrase[0][b0][3] = (phrase[0][b0][3] * (1 - (0.22 * xSubj))).max(0.55).round(0.01);
							phrase[0][b0][2] = (phrase[0][b0][2] * (1 - (0.18 * xSubj))).max(loD).round(0.1);
							soft = soft.add([0, phrase[0][b0][0]]);
						};
						phrase[1][s1][3] = (phrase[1][s1][3] * (1 - (0.20 * xSubj))).max(0.55).round(0.01);
						phrase[1][s1][2] = (phrase[1][s1][2] * (1 - (0.15 * xSubj))).max(loD).round(0.1);
						soft = soft.add([1, phrase[1][s1][0]]);
					};
					// The chapter's second phrase: the first of these that is
					// other notes than the phrase once both are written out (a
					// change of octave may fold back onto the same note). A
					// free style first tries three fresh phrases of the same
					// style, each bar's first note put where this phrase has
					// it, so that the drop lands where the drop lands. Then,
					// and for a locked style, which is its grid, the phrase
					// keeps its onsets and one thing on them changes: one of
					// three by the chapter's numbers (the last beat of the
					// second bar answers on another note of the chord; every
					// fourth note that is on the root goes up an octave; the
					// last beat of the second bar is left empty), then the
					// answer on each note of the chord in turn, then the empty
					// beat.
					{
						var zs = 28.collect { rs.value }, alt = altOf.(zs[25], zs[26]), cands = List.new, own, sw, found = false;
						var answer = { |ph, force|
							var a = copy.(ph), to = { |cur| if(force.notNil) { force } { if(alt != cur) { alt } { if(cur == 0) { 2 } { 0 } } } };
							case
							{ a[1].any { |e| e[0] >= 12 } } { a[1].do { |e| if(e[0] >= 12) { e[1] = to.(e[1]) } } }
							{ a[1].notEmpty and: { a[1].last[0] > 0 } } { a[1].last[1] = to.(a[1].last[1]) }
							{ style < 6 } { a[1] = a[1] ++ [[12, to.(0), 2, 0.9, 0]] };
							a;
						};
						var space = { |ph|
							var a = copy.(ph);
							if(a[1].any { |e| e[0] < 12 }) { a[1] = a[1].select { |e| e[0] < 12 } };
							a;
						};
						var notes = { |p| p.collect { |bar| bar.collect { |e| [e[0], e[1]] } } };
						if(style < 6) {
							3.do { |j|
								var cnd = copy.(basePhrase.(style, zs.copyRange(j * 8, (j * 8) + 7)));
								if(offOne) { cnd = copy.(offbeat.(cnd, zOff, (zOff * 7.3) % 1)) };
								2.do { |b|
									if(phrase[b].notEmpty and: { cnd[b].notEmpty }
											and: { cnd[b].drop(1).every { |e| e[0] > phrase[b][0][0] } }) {
										cnd[b][0][0] = phrase[b][0][0];
									};
								};
								cands.add(cnd);
							};
						};
						cands.add(switch(ix.(zs[24], 3),
							1, {
								var c = copy.(phrase), i = 0;
								c.do { |bar| bar.do { |e|
									if((i % 4) == 3) { if(e[1] == 0) { e[1] = topTone } { if(e[1] == topTone) { e[1] = 0 } } };
									i = i + 1;
								} };
								c;
							},
							2, { space.(phrase) },
							{ answer.(phrase, nil) }));
						cands.add(answer.(phrase, nil));
						[2, 1, 3].do { |tn| cands.add(answer.(phrase, tn.min(topTone))) };
						cands.add(space.(phrase));
						own = notes.(render.(phrase, 0, form));
						sw = render.(cands.last, 0, form);
						cands.do { |c|
							if(found.not) {
								var p = render.(c, 0, form);
								if(notes.(p) != own) { sw = p; found = true };
							};
						};
						switches.add(sw);
					}.value;
				} {
					age = age + 1;
					kept = (xSubj > 0) and: { age <= (2 + (4 * xSubj)).round.asInteger };
					moves = 0;
					budget = (budget + 0.25 + (restless * 1.1) + (u.() * 0.3)).min(2);
					dims.do { |d| stale[d] = stale[d] + 1 };
					// A passing note that has stayed grows into the phrase.
					// (Not the soft half of a locked style's accent, which is
					// the subject: it was back at the level of its
					// neighbours after one block.)
					phrase = phrase.collect { |bar, bi| bar.collect { |e|
						if((e[3] < 0.8) and: { soft.any { |m| (m[0] == bi) and: { m[1] == e[0] } }.not }) { [e[0], e[1], e[2], e[3] + 0.15, e[4]] } { e } } };
					if(kept.not and: { budget >= 1 } and: { history.size >= 10 } and: { u.() < 0.14 }) {
						// Memory: a phrase from at least eight blocks ago.
						phrase = copy.(history[ix.(u.(), history.size - 8)]);
						budget = budget - 1;
						[\pitch, \place, \dur].do { |d| stale[d] = 0 };
						label = "an old phrase back";
					} {
						ranked = dims.collect { |d| [d, stale[d] * (0.5 + u.())] }.sort { |a, b| a[1] > b[1] };
						while { (budget >= 1) and: { applied < 2 } and: { n < ranked.size } and: { ranked[n][1] > 1.6 } } {
							// (The subject: one change to the notes at a time;
							// a skipped second note dim leaves the spare budget
							// free for spectrum, dynamics or density.)
							var noteDim = (xSubj > 0) and: { style < 6 } and: { [\pitch, \place, \dur].includes(ranked[n][0]) };
							if(noteDim and: { moves >= 1 }) { n = n + 1 } {
								if(noteDim) { moves = moves + 1 };
								mutate.(ranked[n][0]);
								stale[ranked[n][0]] = 0;
								budget = budget - 1;
								applied = applied + 1;
								n = n + 1;
							};
						};
					};
				};
				left = left - 1;
				if(style == 17) {
					if(xAB) {
						phrase = grimeAB.value;
						// (Switch-up's phrase for the chapter is a B of this
						// A: a drop and the plan make the same contrast.)
						if((grimeN == 1) and: { switches.notEmpty }) {
							switches[switches.size - 1] = render.(grimeB.([0, 0, 0, 0, 0, 0, 0, 0.5]), 0, form) };
					} { phrase = grime.value };
				};
				history.add(copy.(phrase));
				// (What is played: the plan's phrase, or a locked style's
				// with its turnaround.)
				unlOn = false; turnOn = false;
				played = if((xUnlock > 0) and: { style >= 6 } and: { style != 17 }) { unlock.(phrase) } { phrase };
				// Two basses: the first holds a long fundamental while a
				// second, an octave up and with no sub in it, takes the
				// phrase; or the second holds and the first keeps moving.
				midPh = nil;
				if(duet > 0) {
					var moving = played.collect { |bar| bar.select { |e| e[0] > 0 } };
					var hold = 2.collect { [[0, 0, 12, 1, 0]] };
					if(count.(moving) < 2) { moving = [[[6, 2, 2, 0.8, 0], [10, 0, 2, 0.8, 0]], [[11, 4, 1.5, 0.8, 0], [14, 2, 2, 0.8, 1]]] };
					if(duetKind == 0) {
						phrases.add(render.(hold)); midPh = render.(moving, 12, form);
					} {
						phrases.add(fin.(render.(played, 0, form), style, form)); midPh = render.(2.collect { [[2, 2, 11, 0.8, 0]] }, 12);
					};
					duet = duet - 1;
				} {
					phrases.add(fin.(render.(played, 0, form), style, form));
				};
				mids.add(midPh);
				(bass: k, mid: if(midPh.notNil) { 1 } { 0 }, off: off, lean: lean, dyn: dyn, style: style, chap: (switches.size - 1).max(0),
					label: ["drone", "answer", "pulse", "slide", "walk", "on the beat", "rolling 16ths", "offbeat pump", "dark gallop", "dancehall", "house roll", "organ house", "deep sub", "sub roller", "reese steps", "wobble", "grime", "log drum", "slides", "deep space"][style - 1] ++ " bass"
						++ if((style == 17) and: { xAB }) { if(grimeN.odd) { ", A" } { ", B" } } { "" }
						++ if(midPh.notNil) { ", two basses" } { "" } ++ if(label.notNil) { ", " ++ label } { "" }
						++ if(unlOn) { ", its end on another note" } { "" } ++ if(turnOn) { ", a turnaround bar" } { "" }
						++ ["", "", "", ", in threes", ", four bars", ", in five beats"][form]
						++ if(offOne) { ", off the one" } { "" });
			};
			r[\bassPhrases] = phrases.asArray;
			r[\midPhrases] = mids.asArray;
			// (Switch-up's phrases get the added notes too, or the bass
			// would come back from a drop barer than it left.)
			if((xNotes > 0) or: { xJoin > 0 }) { switches = switches.collect { |sw, i| more.(sw, rn2, chapStyles[i] ? 1) } };
			r[\switches] = switches.asArray;
			// (The style the track drew, where it is not the preset's.)
			if(asked != presetBass) { r[\bassDrawn] = asked };
		}.value;
		// What the dials were, so the sequencer can tell a riddim that
		// has been written again from the one it is playing.
		r[\feel] = [slow, sparse, still, asked, (feel[\restless] ? 0.5), xPhryg, xOff, xFour, xPoly, if(xFourFloor) { 1 } { 0 }, xFast, if(xDancehall) { 1 } { 0 }, xShort, xSubj, if(pin > 0) { pin } { if(xHouseBpm) { 1 } { 0 } }, (feel[\gap] ? 1).clip(0, 1), xMajor, xSteppers, if(xAB) { 1 } { 0 },
			xUnlock, xNotes, xKind, xTurn, xChords, presetBass];
		r;
	};

	// ---- classic basslines ------------------------------------------------
	// The catalog (`config/riddims.tsv`, whose first lines say how a line
	// is written down), who may draw from it, and what a track that has
	// drawn a line is made of. `music/catalog.rs` in the browser engine is
	// the same; spec.md, "Classic basslines", says what is heard.
	//   A line is an approved phrase: its notes, their order, their rhythm
	// and the place the loop turns are played as they are written, moved
	// as one to a key the sub is allowed. A line that would need a note of
	// its own moved to fit is not played.
	catScale = { |mode|
		switch(mode,
			\dorian, { [0, 2, 3, 5, 7, 9, 10] },
			\phrygian, { [0, 1, 3, 5, 7, 8, 10] },
			\ionian, { [0, 2, 4, 5, 7, 9, 11] },
			\mixolydian, { [0, 2, 4, 5, 7, 9, 10] },
			{ [0, 2, 3, 5, 7, 8, 10] });
	};
	// One line of the file, or a string that says why it is not played.
	// The events are checked as they are read: an onset that is not a
	// whole sixteenth cannot be written in a pattern as it is, so the line
	// is refused and never rounded.
	catLine = { |f|
		var err = nil, bad = { |why| if(err.isNil) { err = why } };
		var num = { |s| s = s.stripWhiteSpace; if("^-?[0-9]+(\\.[0-9]+)?$".matchRegexp(s)) { s.asFloat } { bad.("% is not a number".format(s)); 0.0 } };
		var whole = { |s| var v = num.(s); if(v != v.floor) { bad.("% is not whole".format(s)) }; v.floor.asInteger };
		var tonic, mode, bars = 0, span = 0, bpm, chords = nil, notes = List.new, lo, hi;
		if(f.size != 12) { bad.("% fields, not 12".format(f.size)) } {
			tonic = names.indexOfEqual(f[3]);
			if(tonic.isNil) { bad.("% is not a note".format(f[3])) };
			mode = [\ionian, \mixolydian, \aeolian, \dorian, \phrygian].detect { |m| m.asString == f[4] };
			if(mode.isNil) { bad.("% is not a mode".format(f[4])) };
			bars = whole.(f[5]);
			if([1, 2, 4, 8].includes(bars).not) { bad.("% bars: a phrase is 1, 2, 4 or 8, which a block of eight holds whole".format(bars)) };
			span = bars * 16;
			if(whole.(f[6]) != span) { bad.("the loop turns at % and the phrase is % sixteenths".format(f[6], span)) };
			if(f[7] != "4/4") { bad.("% is not a meter the band plays".format(f[7])) };
			bpm = [num.(f[8]), num.(f[9])];
			if(((bpm[0] > 0) and: { bpm[0] <= bpm[1] }).not) { bad.("the tempos are not a range") };
			if(f[10] != "-") {
				chords = f[10].as(Array).select { |c| c.isDecDigit and: { (c.digit >= 1) and: { c.digit <= 7 } } }.collect { |c| c.digit - 1 };
				if((chords.size != bars) or: { chords.size != f[10].size }) { bad.("% is not a chord for each of % bars".format(f[10], bars)) };
			};
			f[11].split($ ).reject(_.isEmpty).do { |w|
				var p = w.split($:), at, len, level, slide;
				if((p.size < 3) or: { p.size > 5 }) { bad.("% is not onset:length:pitch, with a level and a slide after it or neither".format(w)) } {
					at = whole.(p[0]);
					if((at < -16) or: { at >= span }) { bad.("the onset % is outside the loop".format(at)) };
					len = num.(p[1]);
					level = if(p.size >= 4) { num.(p[3]) } { 0.9 };
					slide = if(p.size == 5) { num.(p[4]) } { 0 };
					if(((len > 0) and: { len <= span } and: { level >= 0.5 } and: { level <= 1 }).not) { bad.("%: a length over 0, a level from 0.5 to 1".format(w)) };
					if((slide < 0) or: { slide > 8 }) { bad.("%: a slide is 0 to 8 sixteenths".format(w)) };
					notes.add((onset: at % span.max(1), len: len, pitch: whole.(p[2]), level: level, slide: slide, pickup: at < 0));
				};
			};
			notes = notes.asArray.sort { |a, b| a[\onset] < b[\onset] };
			if((notes.size < 3) or: { notes.size > 20 }) { bad.("% notes: a line is 3 to 20".format(notes.size)) } {
				if((notes.size - 1).collect { |i| notes[i][\onset] == notes[i + 1][\onset] }.includes(true)) { bad.("two notes on one sixteenth") };
				lo = notes.collect { |n| n[\pitch] }.minItem; hi = notes.collect { |n| n[\pitch] }.maxItem;
				if((hi - lo) > 19) { bad.("% semitones from its lowest note to its highest: the bass has 19".format(hi - lo)) };
			};
		};
		err ? (id: f[1], title: f[2], tonic: tonic, mode: mode, bars: bars, bpm: bpm, chords: chords, notes: notes);
	};
	catRead = { |path|
		var c = (version: 0, odds: [1, 3], presets: List.new, lines: List.new, refused: List.new);
		if(File.exists(path)) {
			File.readAllString(path).split($\n).do { |line|
				var f = line.split($\t);
				if(line.stripWhiteSpace.notEmpty and: { line[0] != $# }) {
					switch(f[0],
						"version", { c[\version] = (f[1] ? "0").asFloat },
						"odds", { if(f.size >= 3) { var a = f[1].asFloat, b = f[2].asFloat; if((a >= 0) and: { b > 0 }) { c[\odds] = [a, b] } } },
						"preset", { if(f.size > 1) { c[\presets].add(f[1].stripWhiteSpace) } },
						"riddim", {
							var l = catLine.(f);
							if(l.isString) { c[\refused].add("%: %".format(f[1] ? "?", l)) } {
								if(c[\lines].any { |x| x[\id] == l[\id] }) { c[\refused].add("%: named twice".format(l[\id])) } { c[\lines].add(l) } };
						},
						{ c[\refused].add("% is not a kind of line".format(f[0])) });
				};
			};
		} { "CATALOG: % is not there: every track is the generator's".format(path).postln };
		c[\refused].do { |why| ("CATALOG: left out: " ++ why).postln };
		"CATALOG % lines, version %, for % presets".format(c[\lines].size, c[\version], c[\presets].size).postln;
		c;
	};
	// The phrase as the sequencer plays a bass pattern: a bar for each bar
	// of the loop, each event [step, semitones above the root, length,
	// level, slide]. (The slide is the file's, whole: the sequencer plays
	// as much of it as `x_line_slide` says.)
	catPattern = { |line|
		line[\bars].collect { |b| line[\notes].select { |n| (n[\onset] div: 16) == b }.collect { |n| [n[\onset] % 16, n[\pitch], n[\len], n[\level], n[\slide]] } };
	};
	// The root a line is played on, or nil where no root holds every note:
	// the tonic it is known in where the sub allows it, and otherwise the
	// nearest allowed to the root the track had drawn.
	catRoot = { |line, drawn|
		var low = lowest.cpsmidi.ceil.asInteger, ps = line[\notes].collect { |n| n[\pitch] };
		var a = (low - ps.minItem).max(low), b = (low + 19 - ps.maxItem).min(low + 11);
		if(a > b) { nil } { (a .. b).detect { |r| (r % 12) == line[\tonic] } ? drawn.clip(a, b) };
	};
	// A chord for each bar of the phrase, as degrees of the scale: the
	// file's, or for each bar the chord most of its bass is in (a note on
	// the chord's root counts twice its length, one on its third or fifth
	// once; the first of I, IV, V, VI, II, VII, III to score the most; a
	// chord with a flat fifth is never chosen; an empty bar keeps the
	// chord before it).
	catChords = { |line|
		if(line[\chords].notNil) { line[\chords] } {
			var scale = catScale.(line[\mode]), was = 0;
			line[\bars].collect { |bar|
				var here = line[\notes].select { |n| (n[\onset] div: 16) == bar }, best = was, top = -1;
				if(here.notEmpty) {
					[0, 3, 4, 5, 1, 6, 2].do { |d|
						var tri = [scale[d], scale[(d + 2) % 7], scale[(d + 4) % 7]], s = 0;
						if(((tri[2] - tri[0]) % 12) != 6) {
							here.do { |n|
								var pc = n[\pitch] % 12;
								if(pc == (tri[0] % 12)) { s = s + (2 * n[\len]) } {
									if((pc == (tri[1] % 12)) or: { pc == (tri[2] % 12) }) { s = s + n[\len] } };
							};
							if(s > top) { top = s; best = d };
						};
					};
				};
				was = best;
				best;
			};
		};
	};
	// The line a track draws and the root it is played on, as [line, root],
	// or nil for a track of the generator's own. From the track's seed, by
	// a generator of its own: one number says whether (one time in three),
	// the next which, with the same weight on every line the track's tempo
	// and the sub allow, less the one the day's last catalog track played
	// where there is another.
	catPick = { |c, seed, bpm, drawn, last|
		var h = rngMake.(ctx[\seedMix].(seed, 7117)), u0 = h.value, u1 = h.value, can = List.new;
		if((u0 * c[\odds][1]) >= c[\odds][0]) { nil } {
			c[\lines].do { |l, i|
				if((bpm >= l[\bpm][0]) and: { bpm <= l[\bpm][1] }) { var r = catRoot.(l, drawn); if(r.notNil) { can.add([i, r]) } };
			};
			if(can.size > 1) { can = can.reject { |x| x[0] == last } };
			if(can.isEmpty) { nil } { can[(u1 * can.size).floor.asInteger.min(can.size - 1)] };
		};
	};
	// A riddim as the generator wrote it, made the catalog track: the
	// line's key and mode, a chord for each bar of the phrase, and the
	// phrase in place of every phrase the bass had, the one it might have
	// come back from a drop with among them. The tempo, the drums, the
	// chords' rhythms, the plan's layers and levels and the track's length
	// are the generator's. The last number of `feel` is the line's and one
	// more, so that a track that gains or loses its line is known for
	// another.
	catApply = { |c, r, i, root|
		var line = c[\lines][i], scale = catScale.(line[\mode]), plan = catChords.(line), degs = [0], pat = catPattern.(line), bars;
		plan.do { |d| if(degs.includes(d).not) { degs = degs.add(d) } };
		r[\chords] = degs.collect { |d| 4.collect { |k| var idx = d + (k * 2); scale[idx % 7] + (12 * (idx div: 7)) } };
		bars = plan.collect { |d| degs.indexOf(d) };
		if(bars.size == 1) { bars = bars ++ bars };
		r[\chordBars] = bars;
		r[\root] = root;
		r[\mode] = line[\mode];
		r[\patterns] = r[\patterns].copy;
		r[\patterns][\bass] = pat;
		r[\bassPhrases] = r[\bassPhrases].collect { pat };
		r[\midPhrases] = r[\midPhrases].collect { nil };
		r[\switches] = [];
		r[\plan] = r[\plan].collect { |b| b = b.copy; b[\mid] = 0; b[\label] = "the riddim's own bass line"; b };
		r.removeAt(\bassDrawn);
		r[\name] = line[\title] ++ ": " ++ "% in % %".format(
			(onedrop: "one-drop", rockers: "rockers", steppers: "steppers")[r[\skeleton]],
			names[root % 12], (dorian: "minor (dorian)", phrygian: "phrygian", ionian: "major", mixolydian: "major (mixolydian)")[line[\mode]] ? "minor")
			++ if(r[\scriptSeed].notNil) { ", recut" } { "" };
		r[\catalog] = i;
		r[\feel] = r[\feel] ++ [i + 1];
		r;
	};
	catShipped = catRead.(ctx[\root] +/+ "config/riddims.tsv");
	// The catalog in use: the file's. (The dev engine may be given none,
	// or the tests' own: `/sd/dev/catalog` in seq.scd.)
	ctx[\catalog] = { switch(catUse, 0, { nil }, 2, { catOther }, { catShipped }) };
	ctx[\catalogSet] = { |v|
		catUse = v;
		if((v == 2) and: { catOther.isNil }) { catOther = catRead.(ctx[\root] +/+ "web/crates/spacedub-core/tests/fixtures/riddims.tsv") };
	};

	(
		make: { |self, seed, tint, feel| generate.(seed, tint, feel) },
		catPick: { |self, c, seed, bpm, drawn, last| catPick.(c, seed, bpm, drawn, last) },
		catApply: { |self, c, r, i, root| catApply.(c, r, i, root) },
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
