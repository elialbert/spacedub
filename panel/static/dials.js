// The dials of the Dials tab and of "From outside": each one's place on
// the page, its name, what it does and how its number is written. One
// file for both pages, as board.js is: panel/static/index.html loads it
// from the panel, and web/build-web.sh copies it beside
// web/app/index.html. The board draws its knobs from what this builds.
//
// A dial's range, resting value and kind are in config/dials.tsv, and the
// page has them from the engine (`st.spec`): a dial the running engine
// does not have is left out. `ctl(place, name, 'Label: what it does',
// unit, log)` is a slider and `sw(place, name, label)` a switch; both are
// the page's own (index.html), as is everything else this calls.
// `scripts/test.sh dials` says which dials of the table are not here.
function buildDials() {
  // Every dial that shapes the music, by what it is about (the Dials
  // tab). A dial the running engine does not have is left out.
  const has = k => !!(st.spec || {})[k];
  const sw = (parent, key, label) => { if (has(key)) toggle(parent, key, label, 'on', 'off', true); };
  // Tone
  ctl('dTone', 'feel_crunch', 'Crunchier: every voice clipped and played back at a low sample rate', 'pct');
  ctl('dTone', 'x_warm_crunch', 'Warm grit: what Crunchier does to the notes that are held (the melodica and the lead, the horn, the chords, the organ, the piano, the vocal chop). At 0 it is the old sampler: a low sample rate and few bits. Turned up it is tape and valves instead: the note driven into a soft clip, its top rolled off, no steps. The drums and the bass keep the sampler. Nothing with Crunchier at 0', 'pct');
  ctl('dTone', 'feel_deep', 'Deeper: drums tuned down, every filter lower, a rounder bass', 'pct');
  ctl('dTone', 'feel_synth', 'Synth: from struck tines and plucked strings to saws and pulses', 'pct');
  ctl('dTone', 'x_drift', 'Drift: the stab\'s filter, the hat\'s length and the snare\'s tone wander', 'pct');
  ctl('dTone', 'x_chord_fm', 'Metal chords: the stab struck like glass, with a puff of noise', 'pct');
  ctl('dTone', 'x_squelch', 'Squelch: FM chirps, vowel sweeps and acid snarl', 'pct');
  ctl('dTone', 'x_console', 'Console: the whole mix into a preamp pushed hard', 'pct');
  // Tempo and form
  ctl('dForm', 'feel_slow', 'Slower: tempo, down to 55% of the first range', 'pct');
  ctl('dForm', 'x_fast', 'Faster: tempo up by as much as a quarter (145 to 180 BPM at Slower 0)', 'pct');
  ctl('dForm', 'x_tempo_pin', 'Tempo pin: every riddim within 3% of this tempo, with Slower, Faster and House tempo left out. Under 60 is off. Under a double-time break it is the half-time tempo: 86 is 172', 'pin');
  ['x_tempo_pin', 'x_break', 'x_break_double'].forEach(k => reg(k, renderBpm));
  ctl('dForm', 'feel_short', 'Shorter songs: 3 to 6 minutes at 100%, 10 to 20 at 0', 'pct');
  ctl('dForm', 'feel_gap', 'Gap between tracks: how long the echo is left alone between two. 100% is 5 to 9 seconds and the two bars before it; it rests at 40%, about half the time', 'pct');
  ctl('dForm', 'x_rit', 'Slowing into the wash: the last two bars before the band is out slow down, to 70% of the tempo at 100%. The time comes out of the gap between tracks, so the next track starts when it would have', 'pct');
  ctl('dForm', 'x_mix', 'Mix between tracks: the band does not stop between two tracks. The day is in sets of tracks; inside a set each track is mixed into the next (this is the share of them that are), and the last of a set washes out as before. At 0 every track washes out.', 'pct');
  UNIT.mixn = v => '' + Math.round(v);
  UNIT.mixk = v => ['the planner\'s choice', 'drum bridge', 'build and drop', 'echo over the beat', 'stop and jump'][Math.max(0, Math.min(4, Math.round(v)))];
  ctl('dForm', 'x_mix_kind', 'Mix, which kind: 0 is the planner\'s choice (mostly drum bridges and the echo over the beat, now and then a build and drop, and a stop and a jump where the tempo changes a lot). 1 to 4 is that one every time: drum bridge, build and drop, echo over the beat, stop and jump', 'mixk');
  ctl('dForm', 'x_mix_bars', 'Mix, how long: the bars of each track a mix takes (4, 8, 12 or 16). They are added to the track', 'mixn');
  ctl('dForm', 'x_mix_glide', 'Mix, glide up to: a change of tempo of this many percent or less glides over the last bars of the track that is leaving. A bigger one jumps', 'mixn');
  ctl('dForm', 'x_mix_set', 'Mix, tracks in a set: a set ends in the wash. 0 draws 4 to 7 for each set', 'mixn');
  ctl('dForm', 'x_mix_echo', 'Mix, more echo: over every mix the echo is turned up to cover the join. It climbs as the track leaves, the last beat\'s snare and hat are thrown into it (from half way up, the last beat of every fourth bar too), and it is let down under the next track. At 0 each kind has only its own echo', 'pct');
  ctl('dForm', 'x_mix_tease', 'Mix, tease: in the last bars of a drum bridge the next track\'s first hook is heard, in its own key, over this track\'s drums. This is how loud. At 0 nothing of the next track is heard before the line', 'pct');
  ctl('dForm', 'x_lift', 'Tempo lift: the track is a little slower before the main drop and a little faster after it, up to 3% at 100%, and ends when it would have. Needs the conductor on. Moving a dial that changes the drops can make the music jump a beat or two', 'pct');
  ctl('dForm', 'feel_sparse', 'Sparser: fewer notes, and more of the band kept out', 'pct');
  ctl('dForm', 'feel_restless', 'Restless: how often something changes', 'pct');
  ctl('dForm', 'x_versions', 'Versions: how different the riddim\'s three thirds are (tight, dubby, deep)', 'pct');
  ctl('dForm', 'x_triplets', 'Triplets: four-bar triplet sections inside 4/4', 'pct');
  ctl('dForm', 'x_steppers', 'Steppers: how many riddims have four kicks to the bar, with the snare, the swing and the lag left as they are (Four on the floor moves all three)', 'pct');
  sw('dFormSw', 'x_four_floor', 'Four on the floor: ');
  sw('dFormSw', 'x_house_bpm', 'House tempo, 120 to 128: ');
  sw('dFormSw', 'x_dancehall', 'Dancehall dembow: ');
  // Bass
  const BASS = [['Changing', 'A new style every few minutes; in between, the phrase changes a note at a time. Now playing says where it is.'],
    ['Drone', 'One long root a bar.'], ['Answer', 'A long root, then a short figure back in the next bar.'],
    ['Pulse', 'Short hits on the root: a rhythm more than a line.'], ['Slide', 'Long notes that glide into each other.'],
    ['Walk', 'Four or five notes a bar, as in roots reggae.'],
    ['On the beat', 'Every beat of the bar: straight four-on-the-floor driving techno bass.'],
    ['Rolling 16ths', 'Psytrance K-B-B-B rolling sixteenth-note bass between the four-on-the-floor kicks.'],
    ['Offbeat pump', 'Driving K-B-K-B offbeat techno bass locking in the pocket between kicks.'],
    ['Dark gallop', 'Forest psy / industrial K-.-B-B syncopated double-16th gallop.'],
    ['Dancehall', 'Dembow 3-3-2 syncopated sub-bass bounce locked to the dancehall snare.'],
    ['House roll', 'Tech house: short notes between the kicks, one of them an octave up.'],
    ['Organ house', 'A tune of five or six notes round the kick, with the octave, the fifth and the seventh.'],
    ['Deep sub', 'Deep house: three or four long round notes a bar.'],
    ['Sub roller', 'Drum and bass: two or three long notes a bar, sliding into the next bar.'],
    ['Reese steps', 'Techstep: one note of a bar and a half, then two or three short ones a third or a fifth away.'],
    ['Wobble', 'Dubstep: one held note a bar for the reese to wobble on, sometimes two.'],
    ['Grime', 'Two or three short stabs of one note, then a bar of rest or one held note. A new figure every eight bars.'],
    ['Log drum', 'Amapiano: short notes off the beat that answer each other across two bars, with the octave and the fifth.'],
    ['Slides', 'Footwork and trap: one or two long notes a bar, each sliding into the next, up or down a fourth, a fifth or an octave.'],
    ['Deep space', 'Deep dubstep: one held anchor, an answer after the snare or on a pickup, and the end of the second bar left empty. The answers have more of their harmonics.']];
  window.BASS_STYLES = BASS;   // the board's Bass style module reads them (board.js)
  if (has('feel_bass')) BASS.forEach(([name], i) => {
    const b = document.createElement('button'); b.textContent = name;
    b.onclick = () => { P('feel_bass', i); draw('feel_bass'); };
    reg('feel_bass', () => {
      const on = Math.round(dk.feel_bass || 0) === i;
      b.classList.toggle('on', on);
      if (on) $('cBassTxt').textContent = BASS[i][1] + ' Melodic, under Chords & melody, sets how far it strays from the root.';
    });
    $('cBass').appendChild(b);
  });
  // BASSLINE_VARIETY.md: more variety in the bass's notes. Each at 0 is the bass as it was.
  UNIT.bassn = v => Math.round(v) < 1 ? 'not in the draw' : BASS[Math.min(20, Math.round(v))][0];
  ctl('dBass', 'feel_bass_b', 'A second bass style: some tracks take this style in place of the one chosen above. A track draws among the one above, which counts twice, and the second and third, so with both up it has half the tracks and these a quarter each. Now playing names the style a track has', 'bassn');
  ctl('dBass', 'feel_bass_c', 'A third bass style: as the second', 'bassn');
  ctl('dBass', 'feel_bass_d', 'A fourth bass style: as the second', 'bassn');
  ctl('dBass', 'x_bass_within', 'Styles inside a track (with a second, third or fourth bass style up): the share of tracks on which the bass style changes as the track goes. Every chapter after the first draws another of the preset\'s styles than the one before, and chapters are 32 to 48 bars. At 0 a track keeps the one style it drew', 'pct');
  ctl('dBass', 'x_bass_join', 'Joined across the bar line: where the bass plays the same note at the end of one bar and the start of the next, the share of such places that get a short note leading into the new bar', 'pct');
  ctl('dBass', 'x_bass_free', 'Free bass, from track to track: each track takes a place between this preset\'s bass and a free one (Restless and Melodic full, the subject off), as far along as this dial times the track\'s own number. At 100% some tracks are the preset\'s bass and some are wholly free; at 0 every track is the preset\'s. (With Wander on, Unlock and More notes are ceilings: a track has anything from none to what the dial says.) "This track:" says what it drew', 'pct');
  ctl('dBass', 'x_bass_unlock', 'Unlock: for the styles that never leave their rhythm (On the beat and every style after it but Grime). The end of the second bar goes to another note of the chord (the fifth, the seventh or the octave, by Melodic) for eight or sixteen bars and comes back, once in thirty-two bars at a touch and every eight with this and Restless full; over 50% sometimes the first half of that bar instead. The rhythm is not touched', 'pct');
  ctl('dBass', 'x_bass_notes', 'More notes: notes that are not the chord\'s. A short quiet note a semitone under or over the next one, on the sixteenth before it (into a bar line the dub and dubstep styles may take the flat seventh); a note of the scale between two notes a third or more apart; a note of the second half of a bar up an octave. How often: at 100% about one added note a bar and an octave in four bars', 'pct');
  ctl('dBass', 'x_bass_notes_kind', 'More notes, which kinds: under 25% all three; to 50% the approach notes only; to 75% the passing notes only; above that the octaves only', 'pct');
  ctl('dBass', 'x_bass_turn', 'Turnaround bar: the bass\'s phrase is two bars, over and over. With this up the last bar of eight (under 50%) or of four (from 50%) is another bar: its second half a fifth up, or its last beat empty but for a pickup, or its last beat a fill of three sixteenths. One kind for some minutes. (A phrase in threes has its own last bar turned; four-bar phrases and five-beat figures are left.) The dial is the share of eight-bar blocks that have it (twice the dial under 50%)', 'pct');
  ctl('dBass', 'bass_presence', 'Bass presence: from a bare sub tone to a bass you can hear', 'pct');
  ctl('dBass', 'feel_wander', 'Wander: how far the bass roams between its characters', 'pct');
  ctl('dBass', 'x_persona', 'Personalities: from a blend of all five to one at a time', 'pct');
  ctl('dBass', 'x_fold', 'Fold: the bass\'s character bent back on itself', 'pct');
  ctl('dBass', 'x_offbeat', 'Off the one: how many phrases start late, on the "and" or on beat two', 'pct');
  ctl('dBass', 'x_phrase4', 'Four-bar phrases: how many leave their fourth bar empty', 'pct');
  ctl('dBass', 'x_poly', 'Odd cycles: how many phrases go round in three bars or five beats', 'pct');
  ctl('dBass', 'x_subject', 'Subject: a phrase keeps its first, last and longest notes while the rest changes one note at a time', 'pct');
  ctl('dBass', 'x_octave', 'Octave drops: how many phrases take their downbeat an octave down', 'pct');
  ctl('dBass', 'x_tail', 'Tails: long notes sink at the end, up to a semitone', 'pct');
  ctl('dBass', 'x_line_slide', 'Line slides: how far a classic bass line slides into the notes written with a slide (0: every note struck)', 'pct');
  ctl('dBass', 'x_b2_bass', 'Flat second: the last note before a new phrase, on Phrygian riddims', 'pct');
  ctl('dBass', 'x_bass_layer', 'Bass layer: a keyboard over the bass, with no sub of its own', 'pct');
  ctl('dBass', 'x_bass_kind', 'Bass layer is: organ, pluck (from 25%), reese (from 75%)', 'pct');
  ctl('dBass', 'x_bass_alt', 'Bass layer, the second kind: off at 0, where the dial above decides. Up to 50% a square wave, hollow and hard-edged; above, a log drum, a struck tone that falls a fourth to its note with a knock on its front', 'pct');
  ctl('dBass', 'x_808', '808: a share of the bass\'s notes are a kick whose tail is the note, in place of the bass\'s body: as many of them as the dial says, the downbeats first. The kick stands down where one plays. At 100% the bass and the kick are one instrument', 'pct');
  ctl('dBass', 'x_square_art', 'Square articulation (with the square layer): in this share of the two-bar phrases the square is a hard stab, cut short with a gap after it and less crunch, a long note is held and cut hard, and the stabs off the downbeat have no bass body under them', 'pct');
  ctl('dBass', 'x_reese_move', 'Reese movement: the reese layer\'s filter rides over each note: opening, closing, a swell, or a wobble in time', 'pct');
  ctl('dBass', 'x_bass_dirt', 'Dirt (with the reese layer): the reese gives its place to a driven voice that speaks: bent sines through two moving vowel filters, driven before and after, its top rolled off so that it is grit and not hiss. Every note has a gesture of six (out and back, a wobble in time, a growl, opening, closing, a stutter) and the four bars of them come round as a riff. The dial is how hard it is driven', 'pct');
  ctl('dBass', 'x_wobble', 'Wobble phrasing (with a moving reese layer): in this share of the two-bar phrases the reese\'s filter plays a written rhythm, the same figure all riddim: long openings, short answers, quiet around the snare, and a triplet turnaround every eight bars', 'pct');
  ctl('dBass', 'x_wobble_fm', 'Wobble answer: in this share of the eight-bar blocks the figure\'s answers are spoken by a second, brighter FM voice in place of the reese', 'pct');
  sw('dBassSw', 'x_mono_bass', 'One note at a time: ');
  sw('dBassSw', 'x_grime_ab', 'Grime in A and B (with the Grime bass): ');
  sw('dBassSw', 'x_tight_drops', 'Crisp returns: ');
  // Chords and melody
  ctl('dChords', 'feel_melodic', 'Melodic: from one chord and a bass on its root to more chords and a bass that roams', 'pct');
  ctl('dChords', 'x_phrygian', 'Phrygian: how many minor riddims take the flat second', 'pct');
  ctl('dChords', 'x_major', 'Major keys: how many riddims are in a major key (two in three of those with the flat seventh, reggae\'s and disco\'s major)', 'pct');
  ctl('dChords', 'x_voicing', 'Voicings: how many four-bar stretches spread the chord another way', 'pct');
  ctl('dChords', 'x_ext9', 'Ninths and elevenths: how many four-bar stretches suspend the chord', 'pct');
  ctl('dChords', 'x_house_chords', 'House chords: the stab plays a two-bar riff, some chords moved whole', 'pct');
  ctl('dChords', 'x_riff_busy', 'Which riff: from a single stab to a busy piano riff', 'pct');
  ctl('dChords', 'x_piano', 'Piano: how much of the riff the house piano plays', 'pct');
  ctl('dChords', 'x_pad', 'Pad: the chord held on the organ with a slow front, from one chord to the next', 'pct');
  sw('dChordsSw', 'x_rave', 'Rave stabs (with House chords up): ');
  ctl('dChords', 'x_pump', 'Pump: the kick ducks the chords', 'db');
  ctl('dChords', 'x_chorus', 'Chorus: delayed, wavering copies of the stab, the skank, the organ and the melodica beside the dry ones', 'pct');
  ctl('dChords', 'x_spread', 'Spread: each instrument to a place of its own between the speakers (hats and skank to the right, stab and hand drums to the left, and so on). The bass, the kick and the snare stay in the middle. At 0 everything is where it was', 'pct');
  ctl('dChords', 'x_chorus_kind', 'Chorus is: chorus, ensemble (from 33%, a string machine), flanger (from 67%, a slow sweep over eight bars)', 'pct');
  ctl('dChords', 'x_seq', 'Hypnotic sequence: a dark acid line of 7, 9, 11 or 13 steps against the bar', 'pct');
  ctl('dChords', 'x_super', 'Supersaw: how much of the stab, the pad and the arpeggio a stack of detuned saws plays (seven a note)', 'pct');
  ctl('dChords', 'x_arp', 'Arpeggio: the chord one note at a time. How loud, and how much of the track has it: at 20%, one block of eight bars in five', 'pct');
  ctl('dChords', 'x_arp_rate', 'Arpeggio is in: eighths, sixteenths (from 33%), sixteenths in threes against the beat (from 67%)', 'pct');
  ctl('dChords', 'x_arp_shape', 'Arpeggio goes: up, down (from 25%), up and down (from 50%), in an order of the track\'s own (from 75%)', 'pct');
  ctl('dChords', 'x_arp_span', 'Arpeggio covers: one octave, two (from 33%), three (from 67%)', 'pct');
  // Drums and groove
  ctl('dDrums', 'x_ghosts', 'The drummer\'s hands: ghost notes on the rim, uneven hits, a late kick', 'pct');
  ctl('dDrums', 'x_pocket', 'Shared pocket: hat, rim, skank and organ lean the same way in every bar, and turn together', 'pct');
  ctl('dDrums', 'x_shuffle', 'Shuffle: every second sixteenth late, by up to a fifth of a step', 'pct');
  ctl('dDrums', 'x_kick_punch', 'Kick punch: shorter and harder, with a knock on the front', 'pct');
  ctl('dDrums', 'x_kick_ver', 'Kick by thirds: it changes in the riddim\'s second and last thirds', 'pct');
  ctl('dDrums', 'x_rumble', 'Kick rumble: a cavernous low tail under the kick', 'pct');
  ctl('dDrums', 'x_clap', 'Clap: in place of the snare on two and four', 'pct');
  ctl('dDrums', 'x_clap_machine', 'Machine clap: by so much every clap is a drum machine\'s (three bursts of noise and a short tail) and not four pairs of hands', 'pct');
  ctl('dDrums', 'x_clap_quiet', 'Quieter clap: every clap down by up to 12 dB (6 dB at 50%). The drum under it is not changed', 'pct');
  ctl('dDrums', 'x_clap_wander', 'Clap from track to track: the share of tracks whose clap is not the preset\'s. Of a hundred of those, 45 have half hands and half machine, 45 have the snare and no clap, 10 have the hands; and a clap written into a break is played by the snare', 'pct');
  ctl('dDrums', 'x_clap_ease', 'Lighter clap: quieter (6 dB at 100%, the one on two softer still), a shorter tail, and its tone moving up and down over eight bars', 'pct');
  ctl('dDrums', 'x_drive_hat', 'Driving hats: an open hat on the offbeats and rolling sixteenths', 'pct');
  ctl('dDrums', 'x_shaker', 'Shaker: every sixteenth, on the hat\'s strip', 'pct');
  ctl('dDrums', 'x_congas', 'Congas: a two-bar loop of congas and toms', 'pct');
  ctl('dDrums', 'x_kit', 'Machine drums: the snare and the hats toward a drum machine\'s. The snare two short tones and a burst of bright noise with a hard front, the hats shorter and all metal. Each as loud as it was', 'pct');
  ctl('dDrums', 'x_machine_perc', 'Machine percussion: a cowbell, a clave and three toms in a two-bar figure that changes every sixteen bars. Under 50% only its main hits', 'pct');
  ctl('dDrums', 'x_some_clap', 'Clap now and then: the share of tracks that have a clap, where Clap is at 0', 'pct');
  ctl('dDrums', 'x_some_shaker', 'Shaker now and then: the share of tracks that have a shaker, where Shaker is at 0', 'pct');
  ctl('dDrums', 'x_some_clave', 'Clave now and then: the share of tracks that have a clave (the main hits only, and no cowbell or toms), where Machine percussion is at 0', 'pct');
  ctl('dDrums', 'x_gate', 'Gated room: a short dense room on the snare and the clap that opens on the backbeat and is shut after about 150 ms. 10 dB under the snare at 100%, 14 under at 40%, 17 under at 20%, 30 under at 1% (the whole dial is what its first tenth was until 2026-12-30)', 'pct');
  ctl('dDrums', 'x_drum_squash', 'Drum squash: the kick, the snare, the hats and the hand drums through one compressor together, as on a hip hop record. The hits stay where they were and what is between them (tails, ghost notes, hats) comes up, by as much as 14 dB at 100%', 'pct');
  ctl('dDrums', 'x_drum_drive', 'Drum drive: the drums pushed into a clipper ahead of the compressor, as into a sampler turned up too far. The loudest hits are flattened and come down, the quiet comes up', 'pct');
  ctl('dDrums', 'x_drum_snap', 'Drum snap: how much of the front of each hit gets through before the squash closes, from 2 ms (flattened with the rest) to 30 ms (the whole crack). Does nothing with Drum squash at 0', 'pct');
  ctl('dDrums', 'x_beatless', 'Beatless: this share of the lines of sixteen bars have no drums (kick, snare, hats, the break, hand drums). The bass, the chords and the effects go on. No drums at all at 100%', 'pct');
  ctl('dDrums', 'x_stutter', 'Rolls: a quick run of hits into every fourth bar\'s turn', 'pct');
  ctl('dDrums', 'x_snare_build', 'Snare build: a roll that doubles and climbs through the build into a drop', 'pct');
  ctl('dDrums', 'x_drop_impact', 'Drop impact: a crash and a heavier kick on the drop, the congas and top hats held back until it', 'pct');
  ctl('dDrums', 'x_crash_bell', 'Crash bell: the share of drops whose crash has a cymbal\'s ringing tones under its noise (it sounds like a bell). Every drop at 100%, none at 0; the crash\'s noise and the heavier kick stay', 'pct');
  ctl('dDrums', 'x_micro', 'Clicks and taps: a figure in five or seven against the bar', 'pct');
  // The break
  ctl('dBreak', 'x_break', 'Break: a break in place of the written drums, and how much of it', 'pct');
  ctl('dBreak', 'x_break_kind', 'Which break: halftime, two-step, roller, shuffle, funk break, tearout', 'pct');
  ctl('dBreak', 'x_break_chop', 'Chop: how often a bar of the break is re-cut, and how hard', 'pct');
  ctl('dBreak', 'x_break_pitch', 'Break pitch: the three drums tuned together, and longer or shorter with it', 'semi');
  ctl('dBreak', 'x_break_swing', 'Break swing: its off slots later, by up to a third of a slot', 'pct');
  ctl('dBreak', 'x_break_grit', 'Break grit: crunch up and decays down, toward an old sampler', 'pct');
  ctl('dBreak', 'x_break_squash', 'Break squash: the ghost notes and the hats lifted toward the kick and the backbeat, as a break through a compressor', 'pct');
  sw('dBreakSw', 'x_break_double', 'Double time (jungle, drum and bass): ');
  sw('dBreakSw', 'x_break_set', 'Second set of breaks (Which break then picks from boom bap, electro, dembow, grime, footwork, footwork in threes): ');
  ctl('dBreak', 'x_break_clap', 'Break clap: how loud the clap written into the second set of breaks is (grime has two at the end of every phrase, footwork one on two and four). At 0 it is not played; at 100% as written', 'pct');
  ctl('dBreak', 'x_break_clap_snare', 'Break clap as a snare: over half, the snare plays where the break has a clap (the machine\'s snare by as much as the drums are a machine)', 'pct');
  // Visitors
  [['melodica', 'Melodica', 'x_melodica'], ['horn', 'Hook and answer', 'x_horn'], ['perc', 'Hand drums', 'x_perc'], ['sigh', 'Sigh', 'x_sigh'],
    ['siren', 'Siren', 'x_siren'], ['drone', 'Drone', 'x_drone']].forEach(([v, name, need]) => {
    if (!has(need)) return;
    const b = document.createElement('button'); b.textContent = name + ' now';
    b.onclick = () => send({ cmd: 'p', k: 'visit_' + v, v: 1 });
    $('dVisitNow').appendChild(b);
  });
  ctl('dVisit', 'x_melodica', 'Melodica: a reed hook of three to five notes, for four or eight bars', 'pct');
  ctl('dVisit', 'x_melodica_mellow', 'Mellow melodica: less of a synthesizer. No scoop up into the note, a third of the vibrato, a hollower and darker reed, a slower front, and up to 4 dB quieter', 'pct');
  ctl('dVisit', 'x_lead_voice', 'Lead instrument: what plays the melodica\'s hooks. At 0 the melodica. To 25% a reed (one free reed in a box); to 50% a bamboo flute; to 75% a mallet (a struck bar: a kalimba with Mellow melodica down, a wooden bar with it up); above that a kora (two plucked strings and a gourd)', 'pct');
  ctl('dVisit', 'x_lead_synth', 'Synth lead: a synthesizer plays the hooks, in place of the Lead instrument. At 0 off. By sixths: a saw lead (two saws and a filter that opens with the note); a hollow square; an FM brass of the 80s kind; and three rough ones: a hard-synced saw that screams and growls, a folded sine, and a ring-modulated square through a low sample rate', 'pct');
  ctl('dVisit', 'x_lead_rough', 'Rough lead: a synth lead driven up to twenty times harder into a soft clip, bent to one side, part of it held at a low sample rate (9 kHz down to 3), and made wider. At 0 the lead is as it was', 'pct');
  ctl('dVisit', 'x_lead_feel', 'Lead phrasing: the hook and the horn\'s answer played as a phrase. It swells and falls away, near notes are joined with a glide, notes sit a little behind the beat, and now and then one has a grace note. At 0 every note is struck alone, as it was', 'pct');
  ctl('dVisit', 'x_horn', 'Horn: how many of the melodica\'s hooks it answers', 'pct');
  ctl('dVisit', 'x_horn_alone', 'Horn alone: where the Melodica is at 0, how often the horn has the hooks to itself', 'pct');
  ctl('dVisit', 'x_perc', 'Hand drums: a heartbeat and a talking drum', 'pct');
  ctl('dVisit', 'x_sigh', 'Sigh: a voice without words, "ah" to "oo", on the chord', 'pct');
  ctl('dVisit', 'x_siren', 'Siren: through the last bar before the band comes back', 'pct');
  ctl('dVisit', 'x_drone', 'Drone: how often bowed glass swells in a drop or the last third', 'pct');
  ctl('dVisit', 'x_vox', 'Vocal chops: a two-bar figure of short syllables', 'pct');
  ctl('dVisit', 'x_riser', 'Riser: noise that climbs into the band\'s returns, and a crash (with Breakdowns up, only into the drops that have a build)', 'pct');
  ctl('dVisit', 'x_pitch_riser', 'Pitched riser: a tone in key that climbs an octave or two into the drop', 'pct');
  if (has('x_melodica')) {
    ctl('dVisitLv', 'melodica.fader', 'Melodica, and the vocal chops', 'db');
    ctl('dVisitLv', 'horn.fader', 'Horn', 'db');
    ctl('dVisitLv', 'perc.fader', 'Hand drums, and the congas', 'db');
    ctl('dVisitLv', 'sigh.fader', 'Sigh, and the riser', 'db');
    ctl('dVisitLv', 'siren.fader', 'Siren', 'db');
    ctl('dVisitLv', 'drone.fader', 'Drone', 'db');
  }
  // Echo and space
  if (has('x_melodica')) {
    ctl('dSpace', 'echo.head2', 'Second echo head: how loud', 'pct');
    ctl('dSpace', 'echo.head2_ratio', 'Second head\'s time: a multiple of the first (1.33 is a quarter note)', 'x');
  }
  ctl('dSpace', 'echo.shift_hz', 'Echo shifter: each repeat comes back this much higher or lower', 'shift');
  ctl('dSpace', 'x_space_duck', 'The kick ducks the space: echo, spring, chamber and room', 'db');
  ctl('dSpace', 'x_tunnel', 'Tunnel: a ringing pipe on the echo and the chamber', 'pct');
  ctl('dSpace', 'x_tunnel_tune', 'Tunnel size: large to small, then (from 50%) tuned to the key', 'pct');
  ctl('dSpace', 'x_ring', 'Ring modulator: the echo\'s repeats multiplied by a sine, so that they turn to metal. The dry band is as it was. All of the repeats at 100%', 'pct');
  ctl('dSpace', 'x_ring_tune', 'Ring modulator is: a fixed pitch, 180 to 900 Hz, along the lower half; from 50% tuned to the key', 'pct');
  ctl('dSpace', 'x_cloud', 'Cloud: grains of what the chamber is sent', 'pct');
  ctl('dSpace', 'x_cloud_pitch', 'Cloud pitch: an octave down, as it was, an octave up', 'pct');
  ctl('dSpace', 'x_freeze', 'Freeze: how many long drops the conductor freezes the cloud over', 'pct');
  if (has('x_cloud')) toggle('dSpaceSw', 'cloud_freeze_now', 'Freeze the cloud: ', 'frozen', 'off', true);
  ctl('dPhase', 'x_phase_hat', 'Phaser on the hat: a slow sweep on the whole strip', 'pct');
  ctl('dPhase', 'x_phaser', 'Phaser on the hat\'s notes: the notches move from note to note', 'pct');
  ctl('dPhase', 'x_phase_chords', 'Phaser on the chords: the stab, the skank and the organ', 'pct');
  ctl('dPhase', 'x_phase_echo', 'Phaser on the echo\'s return', 'pct');
  ctl('dPhase', 'x_phase_rate', 'Phaser speed', 'rate', true);
  ctl('dPhase', 'x_phase_fb', 'Phaser feedback: the peaks ring as they sweep', 'pct');
  // The conductor
  ctl('cBias', 'cond_density', 'Density: less of the band, or more', 'bias');
  ctl('cBias', 'cond_wetness', 'Wetness: drier, or more into the effects', 'bias');
  ctl('cBias', 'cond_tension', 'Tension: calmer, or more big gestures', 'bias');
  // Builds and drops
  if (has('build_now')) {
    const b = document.createElement('button'); b.textContent = 'Build & drop now';
    b.onclick = () => send({ cmd: 'p', k: 'build_now', v: 1 });
    $('dBuildNow').appendChild(b);
  }
  ctl('dBuild', 'x_breakdown', 'Breakdowns: the kick and the bass leave for 4 to 16 bars, and the band drops back in on a sixteen-bar line', 'pct');
  ctl('dBuild', 'x_build_filter', 'Filter build: through a breakdown the chords open from dark to bright, and the room swells into the drop', 'pct');
  ctl('dBuild', 'x_drop_gap', 'Pre-drop breath: silence for half a beat to two beats before the drop, sometimes with one sound alone in it', 'pct');
  ctl('dBuild', 'x_dub_build', 'Dub hand on the builds: the breath keeps its echo and the last beat is thrown into it, the crash goes and the spring is struck, the roll stays on its pitch, and from half way the sub\'s own returns get a build too', 'pct');
  ctl('dBuild', 'x_rewind', 'Rewind: on a share of the builds the tape brakes over the last bar and through the breath, and catches up on the drop', 'pct');
  ctl('dCond', 'x_between', 'Between tracks: each track leans a few of the preset\'s dials one way or the other when it starts (two at a touch, four at half, six at full), and the next track leans a different few. "Now playing" says which. A dial that is off stays off, and the tempo, the scale and the levels are never touched', 'pct');
  ctl('dCond', 'x_wander', 'Wander: dials of tone take a new place each track, each of them every track, and wide: Machine drums, Squelch, Reese movement, Crunchier, Warm grit, Break grit, Metal chords, Gated room, Bass presence and Supersaw. Four more keep to a range of their own: Echo ping-pong 50 to 80%, Chopped space 25 to 50%, and on one track in two Effects that listen 25 to 40% and Singing drums 25 to 60% (on the other tracks those two are off). As far as 45% of the dial under where you left it and 25% over, and never a whole track at the very top. A dial at 0 stays at 0: turn one up a touch to let it wander. "Now playing" says which way each went', 'pct');
  ctl('dCond', 'x_wander_move', 'Wander inside the track: the same seven leave their place and come back while the track plays, there and back in sixteen bars (Squelch, Reese movement, Break grit, Metal chords) or thirty-two (Machine drums, Crunchier, Warm grit), by up to 45% of the dial. Not all track long: a dial moves on six tracks in ten, and on those in one stretch out of two', 'pct');
  ctl('dCond', 'x_fx_colour', 'Effects change colour: darker at night, brighter with tension', 'pct');
  ctl('dCond', 'x_strip_sweep', 'Strip sweeps: one voice\'s high-pass sweeps up by itself', 'pct');
  ctl('dCond', 'x_recede', 'Voices recede: the dry sound drops and the echoes stay', 'pct');
  ctl('dCond', 'x_sit_out', 'Sitting out: a layer (the hats, the chords, the snare, or two of them) fades right out for four, eight or sixteen bars and comes back, leaving its echo. How often', 'pct');
  ctl('dCond', 'x_bass_throw', 'Bass throws: the bass\'s character into the echo', 'pct');
  ctl('dCond', 'x_kick_throw', 'Kick throws: a thinned kick, and the second bass', 'pct');
  ctl('dCond', 'x_brake', 'Tape brake: the echo sinks in pitch into the band\'s return', 'pct');
  ctl('dCond', 'x_aux_catch', 'Catch and hold: echo and spring fed into each other before a return', 'pct');
  sw('dCondSw', 'x_causal', 'Gestures cause each other: ');
  sw('dCondSw', 'x_news_drops', 'Headlines wait for a drop: ');
  // Balance
  ctl('dStory', 'x_once', 'Once a track: the pitched riser and the rewind play into the main drop only, and the other builds are small ones (half the filter build, a breath of half a beat, a plain roll, the crash down)', 'pct');
  ctl('dStory', 'x_switch', 'Switch-up: the bass comes back from a drop with another phrase and keeps it until the plan next changes the bass; under a break the break changes too. The main drop first: up to 50% it is the odds for the main drop alone', 'pct');
  ctl('dStory', 'x_drop_trip', 'Triplet drop: the bars after a drop are in triplets, four after the main drop and two after another. The main drop first, as above', 'pct');
  ctl('dStory', 'x_intro', 'Intro: the band comes in a voice at a time over 4, 8 or 16 bars, and the bass comes in on the first drop', 'pct');
  ctl('dStory', 'x_arc', 'Arc: the main drop is put three fifths of the way through, the longest, with no other drop in the sixteen bars before it, and the tension climbs to it', 'pct');
  ctl('dStory', 'x_saved', 'Saved for the drop: on this share of the tracks one voice the preset has (congas, shaker, piano, chops, pad, bass layer, acid, driving hats) waits for the main drop', 'pct');
  ctl('dStory', 'x_outro', 'Outro: over the last 8 or 16 bars before the wash the band leaves a voice at a time', 'pct');
  ctl('dStory', 'x_motif', 'Signature move: one throw belongs to the track and comes back in the same bar of every sixteen', 'pct');
  ctl('dStory', 'x_key', 'Key change: the band comes back from a drop in another key, and stays there until a later drop takes it home or on. The main drop first: up to 50% it is the odds for the main drop alone', 'pct');
  ctl('dStory', 'x_key_move', 'Key change is: up a tone, up a minor third (at 50%), up a fourth (at 100%); between two, each drop picks', 'pct');
  ctl('dStory', 'x_brake_key', 'The brake decides the key: on this share of the tape brakes the band comes back in the key the brake sank to: down a tone, a minor third or a fourth by how far that brake bends. From a key that is up, the brake takes it home. Needs Tape brake up', 'pct');
  ctl('dStory', 'x_hold_key', 'Held chord leads the key: on this share of the key changes at a dub drop the cloud holds the chord for the bar before, slides it to the new key, and the band comes back under it. Needs Key change and the Cloud up', 'pct');
  ctl('dStory', 'x_echo_bass', 'Bass on the echo\'s rhythm: on this share of the dub drops the bass comes back with the notes of its phrase\'s first bar every three sixteenths, the echo\'s time, for eight bars. Only where something was thrown into the echo in the two bars before', 'pct');
  ctl('dStory', 'x_half_drop', 'Half-time drops: after a drop the drums play at half their pace for the peak (a break that is not at double time plays at double). The main drop first: up to 50% it is the odds for the main drop alone', 'pct');
  // MORE_CREATIVE_SOUNDS.md: each at 0 is as before.
  ctl('dVisit', 'x_lead_weird', 'Weird lead: over the Synth lead when up. By sixths: a chaos horn (two sines that bend themselves, tearing open through the note); bowed metal (noise into four resonances that are not harmonics); a throat (a folded saw through two bands that move as a mouth does); a subharmonium (the note and two pure intervals that step nine times a second); an eski zap (a cold pluck, over in a tenth of a second); a swarm (five voices that start on one note and fan out). None has vibrato', 'pct');
  ctl('dVisit', 'x_lead_weird_b', 'A second weird lead: some tracks take this one in place of Weird lead (the same scale). A track draws among Weird lead and the second and third; Weird lead counts twice, so with both up it has half the tracks and these a quarter each. At 0 it is not in the draw. "This track" names the one drawn', 'pct');
  ctl('dVisit', 'x_lead_weird_c', 'A third weird lead: as the second', 'pct');
  ctl('dVisit', 'x_lead_style', 'Lead style: how the lead plays where the story lets it in. Under an eighth the two-bar hook; then an ostinato (one note, sometimes a second, on a cell of 5, 7 or 16 sixteenths, each hit as hard as its place: 0.35 to 1.25); from 40% fog calls (one or two long notes in four bars, the second gliding from the first over a quarter to six tenths of a second); from 70% sparks (two to four quick notes at the end of six bars in ten)', 'pct');
  ctl('dVisit', 'x_lead_style_b', 'A second lead style: one track in three takes this way of playing in place of Lead style (the same scale). At 0 none does', 'pct');
  ctl('oMicCtl', 'x_mic_collage', 'Voice collage: on top of the voice as an instrument. Some hits become a short untuned syllable (30% of the dial, 4 dB under), an answer from another recording a fifth up (35%, in the third and fourth bars), a slice backwards into beat two or four (60%, once in two bars), a ratchet of three or four at the end of four bars (15%), a held note that droops 3 to 7 semitones (20%)', 'pct');
  ctl('oMicCtl', 'x_mic_choir', 'Voice choir: a held note late in the second bar of two gets two quiet shadows, a fifth over it on the left (7 dB under) and an octave under or a minor third over on the right (9 dB under), dark, with a slow start. How often', 'pct');
  ctl('oMicCtl', 'x_mic_synth', 'Voice as a synth: the lead\'s notes are played by a short loop of your voice, in tune, its vowel moving through the note. The dial is how much of the time: the share of 32-bar stretches your voice has the lead, and the preset\'s own lead has the rest (100%: always the voice). Over 50% the held chords get a quiet three-note layer of it too. Needs a recording with a clear pitch', 'pct');
  ctl('oMicCtl', 'x_vocode_inst', 'Vocoder as an instrument: a rough chord of the riddim (synced saws and a folded sine, nothing under 180 Hz) heard through eighteen bands that something else opens and closes. How loud. On the vocoder\'s strip', 'pct');
  ctl('oMicCtl', 'x_vocode_src', 'Vocoder is opened by: to a third, your voice as an instrument (needs it up); to two thirds, the snare, hats and hand drums (the chord speaks with the drums); above that, two vowels that step on the voice\'s rhythm', 'pct');
  ctl('oMicCtl', 'x_vocode_mute', 'Vocoder, the voice unheard: where your voice opens the vocoder (the first third of the dial above), the voice\'s own notes are not heard, only the chord they open. At 0 both are heard, the voice over the vocoder, as it was at first', 'pct');
  ctl('dSpace', 'echo.pingpong', 'Echo ping-pong: the repeats cross from left to right and back, the right one 12% duller. At 0 the echo is one head in the middle as it was', 'pct');
  ctl('dSpace', 'echo.pingpong_cross', 'Ping-pong, first repeat on the other side: with the ping-pong over 30% (all of it from 60%), what is sent to the echo from the left is answered from the right first, then left. What is in the middle or on the right is answered from the left as before. Needs Spread or movement to have anything on the left. At 0 every first repeat is on the left', 'pct');
  ctl('dSpace', 'x_stereo_move', 'Stereo movement: hats, hand drums, sigh, drone and stab drift slowly round their place (each on its own period, 13 to 37 seconds, 0.3 to 0.7 of the way to a side), and the lead\'s and the voice\'s notes hop between five places hit by hit. The bass, kick and snare stay put', 'pct');
  ctl('dSpace', 'x_move_side', 'Movement, the pad\'s sides: with Stereo movement up, what differs between left and right on the organ\'s strip (the pad plays there) swells to 1.4 times and shrinks to 0.6, once round in 19 seconds. At 0 the strip\'s width stays put', 'pct');
  ctl('dStory', 'x_stereo_story', 'Stereo story: over the last four bars of a build everything above 220 Hz narrows towards mono (to 18% of its width at full), and at the drop it opens to 135% and settles back over eight bars. Nothing under 220 Hz is touched. With Spotlights up: half as wide in the skeleton, a quarter wider where only the echoes are heard', 'pct');
  ctl('dStory', 'x_stereo_blooms', 'Stereo story, on blooms and the wash: with Stereo story up, everything above 220 Hz is also a quarter wider while a choir\'s shadows sound and through the wash that ends a track. At 0 neither, as it was', 'pct');
  ctl('dSpace', 'x_spectral_pan', 'Spectral pan: the chamber\'s and the echo\'s returns above 200 Hz are split in three bands (at 650 Hz and 2.2 kHz) and each drifts across the speakers on its own, over 17, 11 and 7 seconds', 'pct');
  ctl('dSpace', 'x_space_chop', 'Space chopper: the chamber, the cloud and the echo are opened and closed in time on a syncopated figure, new every sixteen bars (or the groove palette\'s), down by up to 24 dB between hits. The dry band is not gated', 'pct');
  ctl('dSpace', 'x_resonator', 'Singing drums: the hats, snare and hand drums ring four narrow resonances tuned to the riddim\'s chord from middle C up, a quarter of a second long, spread between the speakers, quiet under the drums. A drum that is cut or faded out does not ring them, and the kick dips them with the returns (Space duck)', 'pct');
  ctl('dStory', 'x_glitch_catch', 'Glitch catch: in the last bar of an eight-bar phrase, at half this dial\'s odds and never two phrases running, the last beat or two of everything above 180 Hz is caught and repeated (a sixteenth, an eighth, a thirty-second or a triplet; rising in pitch, side to side and closing, every other one backwards, or halving), and let go on the one', 'pct');
  ctl('dStory', 'x_glitch_spare', 'Glitch catch spares the kick and the bass: what the kick and the three bass strips put on the desk plays on through a catch, and only the rest is caught and repeated. Their echoes are still caught. At 0 the kick\'s click and the bass\'s harmonics above 180 Hz are caught with everything else, as it was', 'pct');
  ctl('dSpace', 'x_fx_listen', 'Effects that listen: a loud snare opens a ring modulator (420 Hz) on the echo for a third of a second; the bass lifts the chamber above 3.5 kHz by up to 4 dB; the kick and snare go to the spring 22 dB down. A drum whose strip is cut or faded out is not listened to', 'pct');
  ctl('dSpace', 'x_listen_throws', 'Listening, on throws only: the ring modulator opens when the conductor throws something into the echo, for the echo\'s time and a third of a second, so the first repeat of what was thrown turns to metal. Only with the conductor on. At 0 every loud snare opens it for a third of a second, as it was', 'pct');
  ctl('dSpace', 'x_listen_ripple', 'Listening, the bass ripples the tunnel and the phaser: with Effects that listen up, the bass\'s level also brightens the tunnel\'s ringing (as 15% more of its tuning dial would, without moving its pitch) and moves the chords\' phaser notches up by as much as a third. Heard only where the tunnel or the chords\' phaser is up. At 0 the bass lifts the chamber\'s top only, as it was', 'pct');
  ctl('dSpace', 'x_tape_age', 'Tape age: in one bar of eighteen at full the echo\'s tape snags (its pitch dips 1.5 to 4 semitones for 140 ms), and the right side of the echo is duller than the left by up to a fifth', 'pct');
  ctl('dSpace', 'x_tape_ghost', 'Tape age, the backwards ghost: half a bar before a throw into the echo, the last half bar the echo played is read backwards into the chamber, 12 dB down at full Tape age. On that share of the throws. Only with the conductor on. At 0 none', 'pct');
  ctl('dCond', 'x_spotlight', 'Spotlights: once or twice a track, for four or eight bars, most of the band steps 30 dB back and leaves two things alone: the bass and your voice; the drums and the lead; kick, hats and clicks; or only the echoes and the chamber. How often', 'pct');
  ctl('dCond', 'x_relay', 'Relays: once or twice a track, your voice (or the lead, with no recordings) plays eight bars, the lead (or the horn) answers for eight, they trade two bars each for eight, and both play the last four. How often', 'pct');
  ctl('dCond', 'x_relay_sides', 'Relays, a side each: while two voices trade, the first is to the left (0.35 of the way at full) and the second as far to the right, every note of theirs. At 0 each is where it would be anyway', 'pct');
  ctl('dCond', 'x_relay_wide', 'Relays with the acid line or the vocoder: where no recording has the first voice, a relay\'s first voice is the acid sequence if that is up, or else the vocoder as an instrument, and the lead answers it: it plays eight bars, waits eight while the lead answers, they trade two bars each for eight, and both play the last four. At 0 the lead and the horn trade, as it was', 'pct');
  ctl('dCond', 'x_volume_story', 'Volume story: one layer creeps in from 18 dB down over twelve to sixteen bars and is cut; two groups trade 7 dB over thirty-two bars; the chamber and echo are pulled down 6 dB before a drop and let go on it. How often', 'pct');
  ctl('dCond', 'x_plot_twist', 'Plot twist: the share of tracks that get one, named in Now playing: a fakeout (the main drop lands a bar late, with one sound hanging), a flip (eight bars at half or double pace after a later drop), three acts (clean, then the effects wake, then rough), or a false ending (eight bars of bass and voice, then eight of everything)', 'pct');
  ctl('dDrums', 'x_world_rhythm', 'Groove palette: the figures the voice, the lead\'s ostinato and the space chopper play. Also the hand drums\' talking drum. By fifths: as they were; Brazil; West African bells; a Gnawa lope; broken beat; Euclid\'s (5, 7 and 9 hits in 16, starting a step later every eight bars)', 'pct');
  ctl('dDrums', 'x_world_rhythm_b', 'A second groove palette: some tracks take this one in place of Groove palette (the same scale), drawn as the weird leads are. At 0 it is not in the draw', 'pct');
  ctl('dDrums', 'x_world_rhythm_c', 'A third groove palette: as the second', 'pct');
  ctl('dDrums', 'x_mutate', 'Evolving cell: every four bars a hit of the voice\'s and the ostinato\'s figure may be dropped (12%), added softly (6%), moved to another note (15%) or doubled (10%); 1.8 times as likely in the last four bars of sixteen; the first four are always the figure as written. On the voice, the lead\'s ostinato and (by the switch below) the acid sequence and the clicks', 'pct');
  ctl('dDrums', 'x_mutate_wide', 'Evolving cell, on the sequence and the clicks too: with Evolving cell up, the acid sequence and the clicks and taps change in the same way (a note left out, a soft one added, doubled, and the sequence\'s pitch moved). At 0 only the voice and the lead\'s ostinato change, as at first', 'pct');
  ctl('dChords', 'x_chords_more', 'More chords: the share of tracks with three or four chords over four bars (the minors to the sixth and seventh, or the fourth and fifth; the dorian to its major fourth; the phrygian to its flat second) where they would have had one or two. The bass follows the chords, so its root moves. With Melodic low nearly every track is one chord', 'pct');
  ctl('dChords', 'x_exotic_scale', 'Scale of the leads and the voice: by thirds, the riddim\'s own; Hijaz (flat second, major third); double harmonic (raised fourth); the riddim\'s own with whole tones in the four bars before a drop. The bass and chords do not change', 'pct');
  ctl('dChords', 'x_scale_wide', 'Scale, on the arpeggio and the singing drums too: with Hijaz or the double harmonic chosen above, a note of the arpeggio, and of the chord the singing drums and the vocoder are tuned to, that is not in the scale moves a semitone to one that is. At 0 only the leads and the voice are in the scale, as at first', 'pct');
  ctl('dChords', 'x_exotic_scale_b', 'A second scale: one track in three takes this one in place of Scale (the same scale of values). At 0 none does', 'pct');
  ctl('dChords', 'x_just', 'Just intonation: the sigh\'s notes and the swarm lead\'s are moved off the piano\'s tuning toward the pure intervals over the riddim\'s root (the major third 14 cents down, the minor third 16 up, the minor seventh 18 up), all the way at full. The drone\'s notes are pure already. At 0 they are in the piano\'s tuning, as they were', 'pct');
  ctl('dStory', 'x_wildcard', 'Wildcard: the share of tracks that get one surprise of their own, named in Now playing: singing drums, ping-pong echo, glitch catches, chopped space, a relay, the drum vocoder, spectral pan, a fakeout drop, the voice as a synth, effects that listen, or an evolving cell', 'pct');
  ctl('dMix', 'duck_db', 'The kick ducks the bass', 'db');
  ctl('dMix', 'bass_shelf_db', 'Low shelf on the bass: 80 Hz and under (more into the sub)', 'db');
  ctl('dMix', 'bus_makeup', 'Makeup after the bus drive: the whole mix louder', 'db');
  sw('dMixSw', 'glue_sc_hpf', 'The glue compressor ignores the bass: ');
  reg('cond_auto', renderTape);
  // From outside
  toggle('oMicSw', 'mic_on', 'The conductor plays them: ', 'yes', 'no', true);
  ctl('oMicCtl', 'x_mic_more', 'More of your voice: weave slices in often, with dub throws', 'pct');
  ctl('oMicCtl', 'x_mic_vary', 'Voice variety: wide pitches, chops, rhythmic stutters, radio/dark tone and pan', 'pct');
  ctl('oMicCtl', 'x_mic_stretch', 'Stretched: how many slices go by at half speed and their own pitch, in grains that repeat', 'pct');
  ctl('oMicCtl', 'x_mic_inst', 'Your voice as an instrument: one short slice of one recording played as a tune, every note the same slice at another pitch on the riddim\'s scale, two bars long, through a phaser that moves. Phrases of four bars come and go. The dial is how many phrases play and how many notes a tune has', 'pct');
  ctl('oMicCtl', 'x_mic_brazil', 'Voice rhythm: under half, the four syncopated figures; over half, four from Brazil (a bossa clave, a tamborim figure, partido alto, an agogo)', 'pct');
  ctl('oMicCtl', 'x_varispeed', 'At tape speed: how many slices play slow', 'pct');
  ctl('oMicCtl', 'x_reverse', 'Backwards: how many slices', 'pct');
  toggle('oNewsSw', 'news_on', 'The conductor says them: ', 'yes', 'no', true);
  ctl('oNewsCtl', 'x_mc', 'MC mode: ride the riddim with vocoded headlines, doubles and echo throws', 'pct');
  ctl('oNewsCtl', 'x_mc_fast', 'Fast chat: how many lines are toasted at a ragga pace; from half way they also come closer together', 'pct');
  ctl('oNewsCtl', 'x_news_vary', 'Vocoder variety: chops, cadence/reverse, carrier octave & breath, pulse and pan', 'pct');
  ctl('oNewsCtl', 'x_news_pulse', 'Pulse: headlines open and close in time with the riddim', 'pct');
  ctl('oNewsCtl', 'x_news_formant', 'Mouth size: how many lines are said by a giant or a child', 'pct');
  ctl('oNewsCtl', 'x_news_smear', 'Smear or clip: how many lines blur into a choir or snap like a robot', 'pct');
  ctl('oNewsCtl', 'x_news_carrier', 'Monotone or whisper: how many lines are one note, or breath with no note', 'pct');
  ctl('oNewsCtl', 'x_news_freeze', 'Held vowels: how many lines stutter in held vowels, or end on a sung chord', 'pct');
  ctl('oNewsCtl', 'x_news_ensemble', 'Ensemble: a string-machine chorus on every line', 'pct');
  ctl('oNewsCtl', 'x_news_voices', 'Other speakers: how many lines are said by a second voice', 'pct');
  toggle('oLeanSw', 'lean_on', 'Lean on the day: ', 'on', 'off', true);
  reg('room_on', renderOutside);
}
