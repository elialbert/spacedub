// One note at a time from SuperCollider's voices, to files, with no audio
// device and no engine running: for comparing a voice with the browser
// engine's (scripts/dev-voices.py runs this and `spacedub-cli voices` on
// the same list and compares them).
//
//   QT_QPA_PLATFORM=offscreen sclang scripts/dev-voices.scd CASES OUTDIR [RATE]
//
// A line of CASES is
//   name | voice | seconds | dial=value ... | argument=value ...
// (seconds as 3x8 is eight of the note, three seconds apart: for a voice
// that is another every time), where the dials are warm, lead, synth, mellow and trim (the
// band's trim in dB), and an argument with several values is a/b/c.
// OUTDIR gets name_sc.wav. It plays nothing.
(
var root = thisProcess.nowExecutingPath.dirname.dirname;
var argv = thisProcess.argv, cases = File.readAllString(argv[0]).split($\n).select { |l| l.contains("|") and: { l.beginsWith("#").not } };
var outDir = argv[1], rate = (argv[2] ? "48000").asInteger;
var dials = (), ctx = (server: Server.default, lowestHz: 36.7, inBus: (), deskGet: { |k| if(k == \band_trim) { dials[\trim] ? -8 } { nil } });
var band = (root +/+ "engine/band.scd").load.value(ctx);
var sent = IdentitySet.new, pairs = { |str| str.split($ ).select { |x| x.contains("=") }.collect { |x| x.split($=) } };
var next = { |i|
	if(i >= cases.size) { "VOICES done".postln; 0.exit } {
		var f = cases[i].split($|).collect { |x| x.stripWhiteSpace }, name = f[0], voice = f[1].asSymbol, secs = f[2].split($x)[0].asFloat, times = (f[2].split($x)[1] ? "1").asInteger;
		var args = pairs.(f[4] ? "").collect { |kv| [kv[0].asSymbol, if(kv[1].contains("/")) { kv[1].split($/).collect(_.asFloat) } { kv[1].asFloat }] }.flatten(1);
		var list = List.new, id = 1000;
		dials.clear;
		pairs.(f[3] ? "").do { |kv| dials[kv[0].asSymbol] = kv[1].asFloat };
		// (A dial this file does not know was dropped without a word, and
		// the two engines then played two different notes.)
		dials.keys.do { |k| if([\warm, \lead, \synth, \rough, \weird, \mellow, \trim].includes(k).not) { ("ERROR: dev-voices.scd does not know the dial " ++ k ++ " (" ++ name ++ ")").postln } };
		ctx[\ngWarm] = dials[\warm] ? 0; ctx[\ngLead] = dials[\lead] ? 0; ctx[\ngLeadSynth] = dials[\synth] ? 0; ctx[\ngLeadRough] = dials[\rough] ? 0; ctx[\ngLeadWeird] = dials[\weird] ? 0;
		ctx[\melodicaMellow] = dials[\mellow] ? 0;
		// ("3x8": eight of the note, three seconds apart.)
		times.do { |t|
			band.plan(voice, args).do { |pl|
				if(sent.includes(pl[0]).not) { sent.add(pl[0]); list.add([0.0, ['/d_recv', SynthDescLib.global[pl[0]].def.asBytes]]) };
				list.add([0.01 + (t * secs), (['/s_new', pl[0], id, 0, 0, \out, 0] ++ pl[1]).asOSCArgArray]);
				id = id + 1;
			};
		};
		sent.clear;
		list.add([0.01 + (secs * times), [\c_set, 0, 0]]);
		Score(list.asArray).recordNRT(outDir +/+ name ++ ".osc", outDir +/+ name ++ "_sc.wav", sampleRate: rate, headerFormat: "WAV",
			sampleFormat: "int24", options: ServerOptions.new.numOutputBusChannels_(2).memSize_(65536),
			action: { File.delete(outDir +/+ name ++ ".osc"); next.(i + 1) });
	};
};
next.(0);
)
