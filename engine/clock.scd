// spacedub clock: which riddim is playing at any moment.
//
// The answer is a function of the time and nothing else. Each local day,
// counted from 4:00 in the morning, has a seed that comes from its date.
// The seed gives the day's list of riddims, one after another from 4:00.
// The last one is cut to end at the next 4:00. So starting the engine joins
// a broadcast that has, in effect, always been playing.
//
// Some riddims are recuts: the notes of a riddim from an earlier day, with
// a new script from the conductor.
//
// Two local overrides, neither of which changes the broadcast: Hold stays
// on a riddim, and the hand-written riddim of milestone 2 can be played in
// place of the broadcast.
//
// The time zone is read once, when the engine starts. Across a clock change
// the day's boundary is an hour out until the engine restarts.
{ |ctx|
	var riddims = ctx[\riddims], mix = ctx[\seedMix];
	var tz, dayOf, layout, cache = IdentityDictionary.new, held = nil, epochHand = 1767225600;
	var daySeed, riddimFor, find, tintNow, feelNow, cacheKey = nil, pendKey = nil, pendAt = 0;
	// A day being dealt behind the band: its key, and a count that says
	// which deal is the one wanted (see `find`).
	var dealKey = nil, dealGen = 0;

	// The lean on the day's keys, or nil. See riddim.scd.
	tintNow = {
		var get = ctx[\deskGet], warm = get.(\lean_warm) ? -1;
		if(((get.(\lean_on) ? 0) > 0.5) and: { warm >= 0 }) {
			[warm.round(0.05), (get.(\lean_light) ? 0.5).round(0.05)]
		} { nil };
	};

	// The character dials that shape the notes (see riddim.scd), in steps
	// of a twentieth so that dragging one does not re-deal the day at
	// every twitch.
	feelNow = {
		var get = ctx[\deskGet], def = ctx[\feelDefault];
		// Where the hand left it: with Between tracks up (desk.scd) the
		// dial itself shows this riddim's lean. For the seven that lean.
		var cen = ctx[\deskCentre] ? get;
		(slow: (get.(\feel_slow) ? def[\slow]).round(0.05),
			sparse: (cen.(\feel_sparse) ? def[\sparse]).round(0.05),
			// (The dial is Melodic: the generator's `static` is its other end.)
			static: ctx[\feelFlip].(cen.(\feel_melodic) ? (1 - def[\static])).round(0.05),
			bass: (get.(\feel_bass) ? 0).round,
			restless: (cen.(\feel_restless) ? def[\restless]).round(0.05),
			phrygian: (get.(\x_phrygian) ? def[\phrygian]).round(0.05),
			offbeat: (cen.(\x_offbeat) ? 0).round(0.05),
			phrase4: (cen.(\x_phrase4) ? 0).round(0.05),
			poly: (cen.(\x_poly) ? 0).round(0.05),
			fourFloor: if((get.(\x_four_floor) ? 0) > 0.5) { 1 } { 0 },
			fast: (get.(\x_fast) ? 0).round(0.05),
			dancehall: if((get.(\x_dancehall) ? 0) > 0.5) { 1 } { 0 },
			short: (get.(\feel_short) ? 0).round(0.05),
			gap: (get.(\feel_gap) ? 1).round(0.05),
			subject: (cen.(\x_subject) ? 0).round(0.05),
			major: (get.(\x_major) ? 0).round(0.05),
			steppers: (get.(\x_steppers) ? 0).round(0.05),
			ab: if((get.(\x_grime_ab) ? 0) > 0.5) { 1 } { 0 },
			// (BASSLINE_VARIETY.md.)
			unlock: (get.(\x_bass_unlock) ? 0).round(0.05), notes: (get.(\x_bass_notes) ? 0).round(0.05),
			notesKind: (get.(\x_bass_notes_kind) ? 0).round(0.05), turn: (get.(\x_bass_turn) ? 0).round(0.05),
			chords: (get.(\x_chords_more) ? 0).round(0.05),
			bassB: (get.(\feel_bass_b) ? 0).round, bassC: (get.(\feel_bass_c) ? 0).round, bassD: (get.(\feel_bass_d) ? 0).round,
			within: (get.(\x_bass_within) ? 0).round(0.05), join: (get.(\x_bass_join) ? 0).round(0.05),
			// (The bass from track to track: desk.scd, `bassWander`.)
			free: (get.(\x_bass_free) ? 0).round(0.05), wander: (get.(\x_wander) ? 0).round(0.05),
			// (A tempo pin of 60 BPM or more rides in House tempo's slot.)
			houseBpm: if((get.(\x_tempo_pin) ? 0) >= 60) { get.(\x_tempo_pin).round } { if((get.(\x_house_bpm) ? 0) > 0.5) { 1 } { 0 } });
	};

	ctx[\feelNow] = feelNow;

	tz = {
		var d = Date.getDate;
		var off = (((d.hour * 3600) + (d.minute * 60) + d.second) - (d.rawSeconds % 86400)).round(900);
		if(off > 43200) { off = off - 86400 };
		if(off < -43200) { off = off + 86400 };
		off;
	}.value;
	ctx[\tzOffset] = tz;

	// Days are numbered from the Unix epoch, in local time, turning over
	// at 4:00.
	dayOf = { |t| ((t + tz - 14400) / 86400).floor.asInteger };
	daySeed = { |day| mix.(day, 4242) };

	// The k-th riddim of a day. About one in seven is a recut of a riddim
	// from one of the fortnight before.
	riddimFor = { |day, k, tint, feel|
		var seed = mix.(daySeed.(day), k + 1), f = ctx[\rngMake].(seed + 99), r;
		if(f.value < 0.14) {
			var back = 1 + (f.value * 14).floor.asInteger, kk = (f.value * 40).floor.asInteger;
			r = riddims[\make].(nil, mix.(daySeed.(day - back), kk + 1), tint, feel);
			r[\scriptSeed] = seed;
			r[\name] = r[\name] ++ ", recut";
		} {
			r = riddims[\make].(nil, seed, tint, feel);
		};
		r;
	};

	// The day's riddims with their start times.
	// (`pause` is called after each riddim: a deal behind the band waits a
	// moment there, so that the notes go out between two riddims.)
	// (`ls`: Between tracks as the desk has it, for each riddim's lean.)
	layout = { |day, tint, feel, pause, ls|
		var start = (day * 86400) + 14400 - tz, end = start + 86400, t = start, k = 0, out = List.new;
		while { t < end } {
			// With the station on (desk.scd), each riddim is written with
			// the dials as the two presets mix at the moment it starts, so
			// the timetable is still a function of the time alone.
			var f0 = (ctx[\stationFeel] !? { |fn| fn.(t) }) ? feel;
			var r = riddimFor.(day, k, tint, if(ls.notNil and: { ctx[\leanFeel].notNil }) { ctx[\leanFeel].(day, k, f0, ls) } { f0 });
			var barDur = 240 / r[\bpm], len = r[\bars] * barDur;
			// Less than five minutes would be left: this one runs to the end.
			if((end - (t + len)) < 300) {
				r[\bars] = ((end - t) / barDur).floor.asInteger.max(r[\airlock] + 16);
				len = end - t;
			};
			out.add((riddim: r, start: t, end: t + len, dk: [day, k]));
			t = t + len;
			k = k + 1;
			pause.value;
		};
		out.asArray;
	};

	// `force` (the dev engine's dump and passage): the day is dealt for the
	// dials as they stand, now, however lately they moved.
	find = { |now, force = false|
		var day = dayOf.(now), list = cache[day], tint = tintNow.(), feel = feelNow.();
		var stKey = ctx[\stationKey] !? { |fn| fn.value };
		// Between tracks: each riddim's feel has its lean in, less what a
		// hand has taken on one of them.
		var ls = ctx[\leanState] !? { |fn| fn.value };
		// (The station moves the dials at every riddim. The day it deals
		// does not depend on where they stand, and is not dealt again.)
		var key = (if(stKey.notNil) { [tint, stKey] } { [tint, feel[\slow], feel[\sparse], feel[\static], feel[\bass], feel[\restless],
			feel[\phrygian], feel[\offbeat], feel[\phrase4], feel[\poly], feel[\fourFloor], feel[\fast], feel[\dancehall], feel[\short], feel[\subject], feel[\houseBpm], feel[\gap], feel[\major], feel[\steppers], feel[\ab],
			feel[\unlock], feel[\notes], feel[\notesKind], feel[\turn], feel[\chords], feel[\bassB], feel[\bassC], feel[\free], feel[\wander], feel[\bassD], feel[\within], feel[\join]] }) ++ [ls];
		// A dial being dragged crosses many steps, and dealing a day is
		// some sixty riddims of work on the thread that plays the notes.
		// So the old day plays on until the dial has rested a moment.
		//
		// And while the band plays the new day is dealt behind it, a riddim
		// at a time with the notes going out between, and the old day plays
		// until it is whole. Dealt in one go it held this thread for 1.3 to
		// 2.2 seconds, every step due in that time was left out, and the
		// band stopped for as long. (Eli, 2026-12-29, on `ukg bounce`:
		// "marked pauses in the music when i adjust off the one, odd
		// cycles". The dev engine's capture had 1.0 to 2.2 s of nothing
		// after each move.) With the band stopped it is dealt at once, as
		// it was, so that a dump asked for after a dial is the new day's.
		if(list.notNil and: { key == cacheKey } and: { dealKey.notNil }) { dealKey = nil; dealGen = dealGen + 1 };
		if(list.notNil and: { key != cacheKey } and: { force.not }) {
			if(key != pendKey) { pendKey = key; pendAt = Main.elapsedTime };
			if((Main.elapsedTime - pendAt) < 0.25) { key = cacheKey } {
				if((ctx[\seqRunning] !? { |f| f.value }) == true) {
					if(key != dealKey) {
						var gen = dealGen + 1, wanted = key;
						dealKey = key;
						dealGen = gen;
						Routine {
							// (Each wait is to a few milliseconds past the real
							// clock. A riddim takes longer to write than any
							// short wait, and a routine that waits less than it
							// worked is always the one most overdue: it ran
							// before every tick of the band's, which fell 0.85 s
							// behind in a deal of a second and a half.)
							var made = layout.(day, tint, feel, {
								((Main.elapsedTime - thisThread.seconds).max(0) + 0.004).wait;
								if(gen != dealGen) { nil.alwaysYield };
							}, ls);
							if(gen == dealGen) {
								cache = IdentityDictionary.new;
								cacheKey = wanted;
								cache[day] = made;
								dealKey = nil;
							};
						}.play(SystemClock);
					};
					key = cacheKey;
				};
			};
		};
		if(list.isNil or: { key != cacheKey }) {
			// Keep today and drop the rest. A new lean on the keys moves
			// no riddim's start, so the one playing plays on as it was
			// and the lean is heard from the next. A character dial is
			// different: the tempo sets how long a riddim lasts, so the
			// day is dealt again and the music jumps to wherever the new
			// timetable has got to.
			cache = IdentityDictionary.new;
			cacheKey = key;
			list = layout.(day, tint, feel, nil, ls);
			cache[day] = list;
		};
		list.detect { |e| (now >= e[\start]) and: { now < e[\end] } } ? list.last;
	};

	ctx[\schedule] = { |now, force = false|
		case
		{ ctx[\deskGet].(\band_hand) > 0.5 } {
			var hand = riddims.hand, life = hand[\bars] * 240 / hand[\bpm];
			(riddim: hand, start: epochHand + (((now - epochHand) / life).floor * life));
		}
		{ held.notNil } {
			var life = held[\end] - held[\start];
			(riddim: held[\riddim], start: held[\start] + (((now - held[\start]) / life).floor * life), dk: held[\dk]);
		}
		{ find.(now, force) };
	};

	(
		begin: {
			// The broadcast plays unless the hand-written riddim is asked for.
			ctx[\deskAdd].(\band_hand, 0, 1, 0, { });
			// The character dials. Three shape the notes (riddim.scd), three
			// the sound of every voice (band.scd, by way of seq.scd).
			ctx[\deskAdd].(\feel_slow, 0, 1, ctx[\feelDefault][\slow], { });
			ctx[\deskAdd].(\feel_sparse, 0, 1, ctx[\feelDefault][\sparse], { });
			ctx[\deskAdd].(\feel_melodic, 0, 1, 1 - ctx[\feelDefault][\static], { });
			ctx[\deskAdd].(\feel_bass, 0, 20, 0, { });
			ctx[\deskAdd].(\feel_restless, 0, 1, ctx[\feelDefault][\restless], { });
			ctx[\deskAdd].(\feel_wander, 0, 1, 0.7, { });
			// How much of each bass note is harmonics the ear can find.
			ctx[\deskAdd].(\bass_presence, 0, 1, 0.7, { });
			ctx[\deskAdd].(\feel_deep, 0, 1, 0.65, { });
			ctx[\deskAdd].(\feel_crunch, 0, 1, 0.5, { });
			// Synth: at 0 the chord voices are struck and plucked (the voices'
			// `organic` is 1 less this dial).
			ctx[\deskAdd].(\feel_synth, 0, 1, 1 - 0.7, { });
			// The experiments (see "Experiments" in spec.md). Four are the
			// generator's (riddim.scd), the rest the sequencer's (seq.scd).
			// Every one at its default is the music as it was before.
			ctx[\deskAdd].(\x_phrygian, 0, 1, ctx[\feelDefault][\phrygian], { });
			ctx[\deskAdd].(\x_offbeat, 0, 1, 0, { });
			ctx[\deskAdd].(\x_phrase4, 0, 1, 0, { });
			ctx[\deskAdd].(\x_poly, 0, 1, 0, { });
			ctx[\deskAdd].(\x_persona, 0, 1, 2 / 3, { });
			ctx[\deskAdd].(\x_drift, 0, 1, 0.7, { });
			ctx[\deskAdd].(\x_phaser, 0, 1, 0, { });
			ctx[\deskAdd].(\x_mono_bass, 0, 1, 0, { });
			ctx[\deskAdd].(\x_four_floor, 0, 1, 0, { });
			ctx[\deskAdd].(\x_fast, 0, 1, 0, { });
			ctx[\deskAdd].(\x_dancehall, 0, 1, 0, { });
			// Shorter songs: a riddim's life is 10 to 20 minutes at 0 and 3
			// to 6 at 1, where it rests (Eli's asking, 2026-12-27).
			ctx[\deskAdd].(\feel_short, 0, 1, 1, { });
			// Gap between tracks: the share that is kept of the time with
			// the echo alone between two riddims (the airlock's 5 to 9
			// seconds, and the wash's last quarter with every voice out).
			// At 1 it is what it was; it rests at 0.4, which is about half
			// the time once the airlock is rounded up to whole bars (Eli's
			// asking, 2026-12-28: "about half as long").
			ctx[\deskAdd].(\feel_gap, 0, 1, 0.4, { });
			// Mix between tracks (`x_mix` and its four; spec.md, "Mix
			// between tracks"): NOT BUILT IN THIS ENGINE YET. The browser
			// engine has them, for the A/B page's clips; here they are
			// dials that do nothing, and every track washes out.
			[[\x_mix, 0, 1, 0], [\x_mix_kind, 0, 4, 0], [\x_mix_bars, 4, 16, 8], [\x_mix_glide, 0, 30, 6], [\x_mix_set, 0, 12, 0]].do { |d|
				ctx[\deskAdd].(d[0], d[1], d[2], d[3], { });
			};
			// The bass's subject (riddim.scd): off at 0.
			ctx[\deskAdd].(\x_subject, 0, 1, 0, { });
			// Grime in eight-bar A and B (riddim.scd): off at 0.
			ctx[\deskAdd].(\x_grime_ab, 0, 1, 0, { });
			// More variety in the bass's notes (riddim.scd;
			// BASSLINE_VARIETY.md): each off at 0.
			[\x_bass_unlock, \x_bass_notes, \x_bass_notes_kind, \x_bass_turn, \x_chords_more, \x_bass_free, \x_bass_within, \x_bass_join].do { |k| ctx[\deskAdd].(k, 0, 1, 0, { }) };
			[\feel_bass_b, \feel_bass_c, \feel_bass_d].do { |k| ctx[\deskAdd].(k, 0, 20, 0, { }) };
			// House tempo (riddim.scd): off at 0.
			ctx[\deskAdd].(\x_house_bpm, 0, 1, 0, { });
			// The frame's tempo, pinned (riddim.scd): off under 60.
			ctx[\deskAdd].(\x_tempo_pin, 0, 180, 0, { });
			// Major keys (riddim.scd): the odds a riddim is major. Off at 0.
			ctx[\deskAdd].(\x_major, 0, 1, 0, { });
			// Steppers (riddim.scd): the odds a riddim has four kicks to the
			// bar. Off at 0.
			ctx[\deskAdd].(\x_steppers, 0, 1, 0, { });
			// Outside inputs: the switch, and the lean on the keys (-1 is none).
			ctx[\deskAdd].(\lean_on, 0, 1, 1, { });
			ctx[\deskAdd].(\lean_warm, -1, 1, -1, { }, false);
			ctx[\deskAdd].(\lean_light, -1, 1, -1, { }, false);
		},
		// Stay on the riddim playing at `now`, or let go.
		hold: { |self, now, on| held = if(on) { find.(now) } { nil } },
		held: { held.notNil },
		// When the riddim playing at `now` ends.
		endOf: { |self, now| find.(now)[\end] },
		// For tests: the day's list.
		dayList: { |self, now| layout.(dayOf.(now), tintNow.(), feelNow.(), nil, ctx[\leanState] !? { |fn| fn.value }) }
	);
}
