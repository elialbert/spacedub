// The Optical Desk: a dub mixing desk for light.
// VISUALIZER_OPTICAL_DESK_SPEC.md is the brief, VISUALIZER_OPTICAL_DESK_V2_SPEC.md
// what his first sight of it asked for, and VISUALIZER_OPTICAL_DESK_V3_SPEC.md
// what his sight of the third pass did: "the white filter that sort of
// blooms over everything ... too white, too diffuse"; "the hats are still
// not obvious enough. do something wild and obvious with them"; "the best
// look was motion and detail all the way up, fully clear/soft all the way
// down, no overlays"; and "there have got to be ways to carefully,
// intelligently bring more motion/color/change in with the changing sound
// elements".
//
//   THE TRACK PLATE (the dry tape). When a riddim begins, two small draws
//   paint a picture of that track and nothing else: its colour (tPlate,
//   OKLab) and its lie of the land (tField: which way its currents run,
//   how near each place is, where two washes meet). Both come from the
//   score: the seed, the root and mode, the chord's intervals, the bass
//   line's own contour, the skeleton, the tempo and how busy it is. A main
//   return, a new chapter of the plan and the Lab's Re-Bake paint the same
//   track over again (other phases, sometimes another school) and fade to it.
//
//   THE LIQUID. The plate is never seen still. Three slow swells cross it;
//   six bodies of heat drift in it as a lamp's wax does, each a lens that
//   carries the paint under it along; and the CURRENTS of the topology
//   carry paint, wet and bodies alike (FLOW, below): rivers and counter
//   rivers, two eddies, a spring and a drain, diagonal tides, or a fold.
//   Each section of the track has one of the five, and a change of one is
//   a glide of the same few numbers. Finer filaments are folded into the
//   currents in the tune's own time.
//
//   THE WET RETURN (canvas.js, at its own sixty steps a second). Only
//   what has time in it is laid there: the snare's bloom, an echo's
//   repeats, a visitor's ink. It is PIGMENT, not light: it hardly spreads
//   (so a trail is folded by the currents as ink on water is, and turns
//   to mist only when the chamber, the cloud, a breakdown or the wash
//   opens), and the view lays it on as a DYE: the liquid is stained toward
//   the ink's hue at the liquid's own lightness. (It was added as light,
//   and that was a third of the white veil.)
//
//   NO WHITE. The veil was three things on top of each other: a glow
//   taken from everything brighter than a fifth of white (now the
//   world's own to ask for, `optics()`: a high knee and little of it);
//   chords and crests mixed toward the plate's heart, which is nearly
//   white (now a chord TURNS the colours toward its own and makes them
//   richer, `toward`; and what is lit is lit by a jewel's colour); and the
//   wet, above. Colours too rich for the screen are drawn in toward their
//   own grey (`rgbG`), not cut off.
//
//   The desk, a channel at a time:
//     bass     the two heavy bodies swell and ride its pitch; the currents run faster; the plate bends
//     growl    (and acid, reese) the bodies' edges wobble, and an oil-slick lies along the folds
//     kick     every body heaves at once, and a refracting ring leaves the heaviest (wherever it has drifted)
//     snare    a curved shear on its side, and a dyed bloom into the wet (one side the jewel, the other the wash)
//     hat      WILD, and never a light: a PRISM CUT (a slab of glass across the frame: the painting jumps
//              sideways inside it, its edges are a spectrum, a shadow follows it; an open hat's is a curtain
//              that crosses the frame), a MERCURY RIPPLE (a crown whose crest turns the colour right round
//              the wheel; an open one folds the painting inside it), STEPPED GLASS (fluted ribs that go on a
//              notch a hat), SHARDS (jewels thrown over the picture, each with a dark halo), or COMBO: closed
//              hats cut, open and accented ones ripple. They fall along a figure the section chooses.
//     stab     a raking light from the chord's side: the slopes that face it turn to molten gold, the others deepen
//     skank    the rims and seams flare, one side in one colour and the other in its opposite
//     organ    a jewel's glow inside the bodies, which rise with it
//     lead     a stylus drawn through the water at the tune's height: it twists the painting round itself and
//              leaves a ribbon of ink that the currents fold
//     horn     a warm swell coming in from its flank, warming and swelling the bodies it crosses
//     siren    a vortex going round, twisting what it passes
//     voice    (a recording: the `mic` strip, the score's `mic` and `micinst`) an iris in one place: a
//              round lens that opens as wide as the voice is loud, turned another colour, with a soft
//              dark rim; and a ring leaves it on each syllable
//     vocoder  (the `news` strip: the vocoded headlines and the vocoder as an instrument) a row of eight
//              upright bars of glass across the frame, each as tall and as thick as its band speaks
//              (low to high across the frame, by the analyser where the page has one; in turn, in
//              time, where it has not)
//     riser    (a build: the score's, `x_riser`, `x_pitch_riser`) a tide's front that climbs the frame
//              from under it over the build, narrower as the drop nears, what it has covered another
//              colour; on the drop it breaks over the top and is gone
//     echo     the wet itself: repeats stepping inward, and how long it stays
//     spring   a fine ripple, like a struck tray of water
//     chamber  the wet spreads to mist; a freeze holds it, frosted
//   A channel that is out does nothing: the desk's own fader and cut say
//   so at once (fs.live.gate), and a hit is never waited on a meter for.
//
//   PITCH is a place and a colour. Across the frame by the circle of
//   fifths from the track's root, up the frame by how high. The bass's
//   heavy body goes to each note's place as it sounds; the two chord
//   bodies go to the chord's; the lead's go up and down with the tune as
//   it is heard (fs.audio: the browser version only). Each body's colour
//   is turned by its note.
//
//   COLOUR MOVES WITH THE HARMONY AND THE PLAN. Each chord turns the two
//   washes apart, the primary one way round the wheel and the counter
//   wash the other, further for a chord further from home. And a track
//   has three moods, one for each act (the plan's chapters, or its
//   thirds): the plate's own colours are carried to the act's by a turn,
//   a stretch and a shift of the colour plane (`fitMood`), in the view,
//   with nothing painted again.
//
//   THE TRACK'S SECTIONS move it. Each block of the plan looks at another
//   part of the plate, a little nearer or further; its bodies have other
//   homes; its liquid runs another way (the topology); and its hats fall
//   along another figure. And every hit shoves the bodies.
//
//   THE LAB (viz/lab.js, viz/labui.js; knobs.lab). Forty dials, read here
//   every frame: the optics, the hats, the liquid, and a fader with solo
//   and mute for each sound. `telemetry()` is what its readout shows.
//
//   SINCE 2027-01-02 (VISUALIZER_NEXT_STEPS.md; VISUALIZER_OPTICAL_DESK_V3_SPEC.md, section 8, has the
//   whole of it). Eight schools of plate, four of them another medium each (oil on glass, agate, cymatic
//   pools, combed ebru); a new plate comes in as a liquid and never as a fade; seven topologies (thermal
//   columns, spiral shear) and a fold that may be a rosette of three or six; the preset's FAMILY leans
//   the Lab's dials under the hand (presets.js); the track's material has three acts; the Station's hour
//   reaches the colours; caustics, a second light, strokes for dots, a piece of glass now and then, two
//   more surfaces; and the arrangement's own moments each have an answer (`re`, the Lab's New
//   reactions): the mix between tracks and its tease, a breakdown's three flavours, half-time, a
//   fakeout, the ghost throw, the recede, the brake, the intro, a hand on the sweep, the pump, a break's
//   slits, the hand drums' dimples, swing, the skeleton, and the tune drawing the stylus. Each is a dial
//   in the Lab's first group, and at nothing is as it was.
//
// The frame rate is the first rule. The view is a handful of texture
// reads (two more inside a prism cut and nowhere else), loops of six and
// eight with no texture in them; the plate is painted once a track (and
// at a return); nothing is stepped, nothing is allocated in update().
import * as THREE from '../three.js';
import { KICK, SNARE, HAT, CHORD, ECHO, BASS, tail } from '../director.js';
import { MOODS, LEAN } from '../moods.js';
import { labDefaults, LAB_CHANNELS, FLOW_TOPOS } from '../lab.js';

const ASP = 16 / 9, TAU = Math.PI * 2;
const c01 = x => x < 0 ? 0 : x > 1 ? 1 : x;
const smooth = x => { x = c01(x); return x * x * (3 - 2 * x); };

const VERT = 'varying vec2 vUv; void main(){ vUv = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }';
const LAB = `
#define TAU 6.2831853
#define PI 3.14159265
#define ASP 1.7777778
float sq(float x){ return x * x; }
vec3 rgb(vec3 c){
  vec3 lms = vec3(c.x + 0.3963377774 * c.y + 0.2158037573 * c.z, c.x - 0.1055613458 * c.y - 0.0638541728 * c.z, c.x - 0.0894841775 * c.y - 1.2914855480 * c.z);
  lms = lms * lms * lms;
  return max(vec3(4.0767416621 * lms.x - 3.3077115913 * lms.y + 0.2309699292 * lms.z, -1.2684380046 * lms.x + 2.6097574011 * lms.y - 0.3413193965 * lms.z, -0.0041960863 * lms.x - 0.7034186147 * lms.y + 1.7076147010 * lms.z), vec3(0.0));
}
// A phone held upright sees the plate turned a quarter, so that it has as
// much of the painting as a wide screen has (it had a sliver, magnified).
// toP: the frame's directions into the plate's; fromP: the plate's into the frame's.
uniform float uTurn;
vec2 toP(vec2 s){ return uTurn > 0.5 ? vec2(s.y, -s.x) : s; }
vec2 fromP(vec2 v){ return uTurn > 0.5 ? vec2(-v.y, v.x) : v; }
// Two colours mixed. Halfway between two from the same side of the wheel is a colour as rich as they are
// (so the chroma the mixing lost is given back). Halfway between two from OPPOSITE sides is neither: a teal
// and an orange met in olive and khaki over a wide band, and that was the mud. Those (the Lab's Clean
// seams) meet in a narrower place, keep no borrowed chroma, and pool a little darker there: a seam of
// pigment between two washes, and still a gradient.
uniform float uClean;
vec3 lmix(vec3 a, vec3 b, float t){
  float la = length(a.yz), lb = length(b.yz);
  float k = uClean * smoothstep(0.3, 0.85, 0.5 - 0.5 * dot(a.yz, b.yz) / max(la * lb, 1e-4)) * smoothstep(0.02, 0.06, min(la, lb));
  float e = 0.3 * k; t = mix(t, smoothstep(e, 1.0 - e, t), step(0.001, k));
  vec3 c = mix(a, b, t);
  float want = mix(la, lb, t), got = length(c.yz);
  c.yz *= mix(1.0, want / max(got, 0.03), 0.65 * (1.0 - k) * step(0.0, want - got));
  c.x -= 0.26 * k * t * (1.0 - t);
  return c;
}
`;

// ---- the plate: painted once a track ----
// Every archetype is a chart (T along the currents, S across the strata)
// that closes on itself over the plate, so the plate has no edge: the desk
// may look at any part of it. uPass 0 writes the colour (OKLab, the heart's
// share in alpha); 1 writes the field (the current, the nearness, the seam).
const BAKE = `precision highp float; varying vec2 vUv;
uniform sampler2D tPhrase;
uniform vec3 uTone[5];
uniform vec4 uHarm, uN, uPh, uBassK, uDna;
uniform vec2 uFocal, uDirI, uPx, uCell;
uniform float uArch, uAsym, uPass, uBal;
${LAB}
vec2 hash2(vec2 p){ p = vec2(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3))); return fract(sin(p) * 43758.5453); }
// How far a place is from a centre, round the plate (which has no edge): smooth everywhere, and the same
// on the far side of the plate as on the near.
float tor(vec2 uv, vec2 c){ vec2 d = uv - c; return length(vec2(sin(PI * d.x) * ASP, sin(PI * d.y))) / PI; }
// The bass line, read smoothly and round its loop.
float contour(float x){ return texture2D(tPhrase, vec2(x, 0.5)).r; }
void plate(vec2 uv, out vec3 c, out float depth, out float seam, out float heart){
  float S, T, fPool = 0.0, fGlow = 0.0, fTrough = 0.0, fNear = 0.0, fVeil = 0.0, cross = 0.0;
  float sinu = uBassK.z, amp = 0.12 + 0.12 * uBassK.w, calm = 1.0;
  // (The four schools of 2027-01-02 are each another medium: what they are made of, in place of most of the waves below.)
  float own = 0.0, a1 = 0.0, a2 = 0.0, a3 = 0.0, a4 = 0.0;
  if (uArch < 0.5) {
    // The stratified horizon: wide washes, a deep lower basin, a veiled light above.
    float x = uv.x + 0.05 * sin(TAU * uv.y + uPh.z);
    S = uv.y + amp * (contour(x + uAsym) - 0.5) + (0.02 + 0.05 * sinu) * sin(TAU * (2.0 * uv.x + uv.y) + uPh.y);
    T = uv.x + (0.04 + 0.08 * sinu) * sin(TAU * uv.y * 2.0 + uPh.w);
    float hz = exp(-sq(sin(PI * (S - uFocal.y - 0.16)) / 0.2));
    float bs = exp(-sq(sin(PI * (S - uFocal.y + 0.22)) / 0.34));
    fGlow = 0.75 * hz; fPool = 0.55 * bs; fNear = 0.22 * hz - 0.28 * bs;
  } else if (uArch < 1.5) {
    // The tidal eddy: currents winding in toward an eye off centre, one arm
    // of it lit and one in shade. (It was a basin with a dark pool at its
    // middle: "the bass being a hole in the center" was partly this.)
    // (Round as far as the eye goes, and still closing on itself at the plate's edge.)
    vec2 d = fract(uv - uFocal + 0.5) - 0.5, ad = abs(d);
    vec2 over = max(ad - 0.3, vec2(0.0));
    vec2 g = sign(d) * (ad - over * over / 0.4);
    vec2 e1 = vec2(g.x * ASP, g.y), e2 = vec2(sin(TAU * d.x) * ASP, sin(TAU * d.y)) / TAU;
    vec2 e = mix(e1, e2, smoothstep(0.28, 0.47, max(ad.x, ad.y)));
    float R = length(e1);
    float ang = atan(e.y, e.x) / TAU;
    float sw = (0.6 + 1.2 * sinu) * (uAsym > 0.5 ? 1.0 : -1.0);
    T = ang + sw * R;
    S = 1.25 * R + ang + amp * (contour(ang + 0.5 * sw * R) - 0.5) + 0.04 * sin(TAU * 2.0 * ang + uPh.y + 5.0 * R);
    float arm = sin(TAU * (ang - 0.9 * R) + uPh.z);
    fGlow = 0.5 * smoothstep(0.1, 0.9, arm) * exp(-sq((R - 0.22) / 0.16));
    fPool = 0.5 * smoothstep(0.2, 0.95, -arm) * exp(-sq((R - 0.3) / 0.14));
    fTrough = 0.45 * smoothstep(0.3, 1.0, -arm) * exp(-sq((R - 0.42) / 0.1));
    fNear = 0.16 * arm * exp(-sq((R - 0.25) / 0.2));
    // (Its eye is one calm lit wash: every colour met there at a point.
    // The waves die away into it, so the currents do not spin there either.)
    float eye = exp(-sq(R / 0.13));
    calm = 1.0 - eye; cross = 1.6 * eye; fGlow += 0.12 * eye; fNear += 0.28 * eye;
    // (And so are the places far from the eye where the chart meets at a point: the plate's corners and
    // the middles of its edges. Every band ran into them and crinkled there, and a section could not look
    // that way. Each is one calm deep wash now, as the eye is a lit one, and the view may cross the plate.)
    float pinch = smoothstep(0.28, 0.47, max(ad.x, ad.y)) * exp(-sq(length(e2) / 0.075));
    calm *= 1.0 - pinch; cross -= 1.5 * pinch; fPool += 0.35 * pinch; fNear -= 0.2 * pinch;
  } else if (uArch < 2.5) {
    // The braided currents: two families of bands folding across each other.
    float a = dot(uv, uDirI), b = dot(uv, vec2(-uDirI.y, uDirI.x));
    S = a + (0.09 + 0.1 * sinu) * sin(TAU * b + uPh.y + 1.2 * sin(TAU * a + uPh.z)) + amp * (contour(b + uAsym) - 0.5);
    T = b + 0.12 * sin(TAU * a + uPh.w);
    float w2 = sin(TAU * T + 1.4 * sin(TAU * S + uPh.x));
    cross = 0.55 * w2; fGlow = 0.4 * smoothstep(0.3, 1.0, w2) * smoothstep(0.0, 1.0, sin(TAU * S + uPh.y));
    fNear = 0.12 * w2;
  } else if (uArch < 3.5) {
    // The layered veils: arcs of thin colour over one another, and curtains on the slant.
    S = uv.y + 0.2 * sin(TAU * (uv.x + 0.12 * sin(TAU * uv.y + uPh.z)) + uPh.y) + amp * (contour(uv.x + uAsym) - 0.5);
    T = uv.x + uv.y + 0.16 * sin(TAU * (uv.y + 0.1 * sin(TAU * uv.x)) + uPh.w);
    for (int i = 0; i < 3; i++) {
      float fi = float(i);
      fVeil += (0.5 - 0.1 * fi) * exp(-sq(sin(PI * (S - 0.31 * fi - uAsym + 0.13 * sin(TAU * T + 2.1 * fi + uPh.x))) / (0.16 + 0.05 * fi)));
    }
    fNear = 0.16 * (fVeil - 0.4); fGlow = 0.25 * smoothstep(0.5, 1.1, fVeil);
  } else if (uArch < 4.5) {
    // OIL ON GLASS: pools of oil that will not mix, of many sizes, each its own colour, with the pigment
    // gathered dark in the membranes between them (a liquid light show's dish). The pools are a soft
    // partition of the plate (each place belongs to the nearest drop, more or less), so a border is a
    // curve and a meeting of three is round.
    vec2 w = uv + 0.03 * vec2(sin(TAU * (2.0 * uv.y + uv.x) + uPh.y), sin(TAU * (2.0 * uv.x - uv.y) + uPh.z));
    w.y += 0.25 * amp * (contour(uv.x + uAsym) - 0.5);
    vec2 g = w * uCell, ci = floor(g), cf = g - ci;
    float sw = 0.0, sw2 = 0.0, v1 = 0.0, v2 = 0.0, dn = 9.0;
    for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++) {
      vec2 o = vec2(float(i), float(j)), h = hash2(mod(ci + o, uCell) + floor(uPh.xy * 9.0)), h2 = hash2(h * 91.7 + 3.1);
      vec2 dv = (o + 0.18 + 0.64 * h - cf) / uCell * vec2(ASP, 1.0) * uCell.y;
      float d = length(dv) / (0.72 + 0.6 * h2.x), k = exp(-13.0 * d);
      sw += k; sw2 += k * k; v1 += k * h2.y; v2 += k * h.x; dn = min(dn, d);
    }
    v1 /= sw; v2 /= sw;
    float memb = smoothstep(0.86, 0.5, sw2 / (sw * sw)), dome = exp(-sq(dn / 0.42));
    own = 0.88;
    a1 = 2.6 * (v1 - 0.5); a2 = 2.4 * (v2 - 0.55); a3 = sin(TAU * (w.x + w.y) + 5.0 * v1 + uPh.x);
    // (Inside a pool: the faint rings of an oil film, dying away toward its edge.)
    a4 = cos(dn * 21.0 + uPh.w + 4.0 * v2) * (1.0 - memb) * dome;
    fPool = 0.78 * memb; fGlow = 0.5 * dome * smoothstep(0.45, 0.8, v1) * (1.0 - memb); fNear = 0.26 * dome - 0.3 * memb;
    S = 1.3 * dn + v1; T = w.x + w.y + v2;
  } else if (uArch < 5.5) {
    // MINERAL AGATE: a cut stone. A slow land of hills and hollows, and bands that follow its contours
    // round each hill (uneven, as a stone's are), folded pockets in the hollows, a crystal heart on the
    // heights, and fine seams between the bands.
    vec2 w = uv + 0.055 * vec2(sin(TAU * (uv.y + 0.3 * sin(TAU * uv.x + uPh.z)) + uPh.y), sin(TAU * (uv.x + 0.3 * sin(TAU * uv.y + uPh.w)) + uPh.x));
    float h = 0.5 + 0.25 * (1.3 * sin(TAU * w.x + uPh.x) * sin(TAU * w.y + uPh.y) + 0.55 * sin(TAU * (w.x + w.y) + uPh.z) + 0.35 * sin(TAU * (2.0 * w.x - w.y) + uPh.w)
      + 2.0 * amp * (contour(w.x + uAsym) - 0.5) * sin(TAU * w.y + uPh.z));
    float ph = (1.6 + 0.7 * uN.z) * h + 0.32 * sin(TAU * 2.0 * h + uPh.y) + 0.1 * sin(TAU * (3.0 * w.x + 2.0 * w.y) + uPh.x);
    own = 0.9;
    a1 = sin(TAU * ph); a2 = sin(TAU * 0.5 * ph + 1.3 + uPh.z); a3 = sin(TAU * 2.0 * h + uPh.x);
    a4 = sin(TAU * 2.0 * ph + 1.2 * a3) * (0.5 + 0.5 * sin(TAU * 0.5 * ph + uPh.w));
    fGlow = 0.7 * smoothstep(0.7, 0.93, h); fPool = 0.6 * smoothstep(0.32, 0.1, h); fNear = 0.34 * (h - 0.5);
    S = ph; T = w.x - w.y + 0.5 * h;
  } else if (uArch < 6.5) {
    // CYMATIC POOLS: a basin of water sung to. Rings from three places, their wavelengths in the ratios
    // of the track's own chord, crossing: bright where two crests meet, still along the lines where
    // they cancel.
    vec2 w = uv + 0.02 * vec2(sin(TAU * uv.y + uPh.z), sin(TAU * uv.x + uPh.y));
    float kf = 3.4 + 1.1 * uN.x;
    float r1 = tor(w, uFocal), r2 = tor(w, uFocal + vec2(0.31 + 0.2 * uAsym, 0.23)), r3 = tor(w, uFocal + vec2(-0.27, 0.41 - 0.2 * uAsym));
    float w1 = cos(TAU * kf * uHarm.x * r1 + uPh.x) * (0.5 + 0.5 * exp(-2.2 * r1));
    float w2 = cos(TAU * kf * uHarm.y * r2 + uPh.y) * (0.5 + 0.5 * exp(-2.2 * r2));
    float w3 = cos(TAU * kf * uHarm.z * r3 + uPh.z) * (0.5 + 0.5 * exp(-2.2 * r3));
    own = 0.88;
    a1 = 1.15 * w1 + 0.65 * w2 + 0.45 * w3 + 0.5 * amp * (contour(r1 * 2.0 + uAsym) - 0.5); a2 = 0.75 * (w2 + w3) - 0.25 + 0.35 * w1 * w2; a3 = w2 - w3; a4 = w1 * w3 + 0.4 * cos(TAU * 2.0 * kf * uHarm.w * r2 + uPh.w);
    float crest = smoothstep(0.9, 2.1, w1 + w2 + w3);
    fGlow = 0.6 * crest; fTrough = 0.4 * smoothstep(0.9, 2.1, -(w1 + w2 + w3)); fNear = 0.14 * (w1 + w2 + w3);
    S = kf * r1; T = kf * r2;
  } else {
    // COMBED EBRU: stripes of colour laid on the size, then drawn through with a comb one way and the
    // other (each tine up, the next down), then with a finer comb across, and a pin turned in it here
    // and there. (What is painted at a place is what the strokes carried there: each is undone in turn,
    // the last first.)
    vec2 w = uv;
    for (int i = 0; i < 3; i++) {
      vec2 c = fract(uFocal + vec2(0.37 * float(i) + 0.21 * uAsym, 0.29 * float(i) + 0.13)), d = fract(w - c + 0.5) - 0.5;
      float th = (i == 1 ? -1.9 : 1.9) * exp(-(sq(d.x * ASP) + sq(d.y)) / 0.02), cs = cos(th), sn = sin(th);
      d.x *= ASP; d = vec2(d.x * cs - d.y * sn, d.x * sn + d.y * cs); d.x /= ASP;
      w = c + d;
    }
    float n1 = 1.0 + uN.y, n2 = 2.0 + uN.z;
    float q2 = 0.5 + 0.5 * sin(TAU * n2 * w.y + uPh.y);
    w.x -= (0.014 + 0.012 * sinu) * q2 * q2 * uDirI.y;
    float q1 = sin(TAU * n1 * w.x + uPh.x);
    w.y -= (0.07 + 0.05 * uBassK.w) * q1 * (0.5 + 0.5 * q1 * q1);
    float ns = 1.0 + uN.x, st = ns * w.y + 0.5 * amp * (contour(w.x + uAsym) - 0.5);
    own = 0.9;
    // (Every count is a whole number of turns round the plate, so the stripes meet themselves at its edge.)
    float hs = max(1.0, floor(0.5 * ns)) * w.y;
    a1 = sin(TAU * st + 0.9 * sin(TAU * hs + uPh.z)); a2 = sin(TAU * hs + uPh.w + 0.7 * sin(TAU * w.x + uPh.x));
    a3 = sin(TAU * (2.0 * st + w.x) + uPh.y); a4 = sin(TAU * 4.0 * st + 1.5 * a1) * (0.6 + 0.4 * q2);
    fGlow = 0.35 * smoothstep(0.4, 1.0, a1 * a2); fNear = 0.16 * a1 + 0.08 * q1;
    S = st; T = w.x;
  }
  // The chord's intervals set how far one wave bends another.
  float h1 = 0.5 + 0.7 * (uHarm.y - 1.0), h2 = 0.7 + 0.9 * (uHarm.z - 1.0), busy = 1.0 - uDna.w;
  float s1 = sin(TAU * uN.x * S + uPh.x + h1 * sin(TAU * uN.y * T + uPh.y));
  float s2 = sin(TAU * uN.y * T + uPh.z + h2 * sin(TAU * uN.x * S + uPh.w) + 0.6 * sin(TAU * (T + S) + uPh.x));
  float s3 = sin(TAU * (uN.z * T - uN.x * S) + 1.2 * s1 + 1.7 * uPh.y);
  float s4 = sin(TAU * uN.w * T + 2.0 * s2 + 2.3 * uPh.z) * sin(TAU * (uN.w + 1.0) * S + 2.0 * s1 + 1.3 * uPh.w);
  s1 = mix(s1, a1, own); s2 = mix(s2, a2, own); s3 = mix(s3, a3, 0.8 * own); s4 = mix(s4, a4, 0.8 * own);
  s1 *= calm; s2 *= calm; s3 *= calm; s4 *= calm;
  float wd = 0.3;
  float wash = smoothstep(-wd, wd, s1 + (0.2 + 0.25 * busy) * s3 + 0.12 * busy * s4 + cross + uBal);
  float pool = smoothstep(0.1, 0.1 + 2.0 * wd, s2 * 0.75 + 0.3 * s1 * s3 - 0.12 * s4 + uDna.x);
  pool = 1.0 - (1.0 - 0.8 * pool) * (1.0 - fPool);
  float trough = smoothstep(0.25, 0.25 + 1.6 * wd, -s2 * 0.8 + 0.3 * s3);
  trough = 1.0 - (1.0 - 0.8 * trough) * (1.0 - fTrough);
  float glow = smoothstep(0.55, 1.0, 0.5 + 0.5 * s1 * s2 + 0.2 * s4);
  glow = 1.0 - (1.0 - glow) * (1.0 - fGlow);
  float sm = 1.0 - abs(2.0 * wash - 1.0);
  c = lmix(uTone[2], uTone[1], wash);
  c = lmix(c, uTone[0], pool * 0.82);
  c = lmix(c, uTone[4], trough * 0.55);
  c = lmix(c, mix(uTone[1], uTone[3], 0.5), 0.4 * min(1.0, fVeil));
  c = lmix(c, uTone[3], glow * 0.32);
  // Where two washes meet the pigment pools, and the hue splits a little.
  float edge = smoothstep(0.35, 1.0, sm) * smoothstep(0.5, 0.0, wash);
  c.x *= 1.0 - 0.16 * edge + 0.05 * s4;
  c.yz *= 1.0 + 0.3 * edge + 0.12 * s3;
  float ir = uDna.z * sm * sm * (wash - 0.5) * 2.2, ci = cos(ir), si = sin(ir);
  c.yz = vec2(c.y * ci - c.z * si, c.y * si + c.z * ci);
  // Marbled sediment.
  float sed = sin(TAU * 3.0 * uN.w * T + 3.0 * s3 + 2.0 * s2) * sin(TAU * (2.0 * uN.w + 1.0) * S + 3.0 * s1);
  c.x *= 1.0 + 0.07 * uDna.y * sed * (0.4 + sm) * calm;
  float dz = 0.26 * s1 + 0.1 * s3 - 0.3 * pool + 0.18 * glow + 0.1 * wash - 0.12 * trough + fNear + 0.1;
  depth = 0.5 + 0.5 * dz / (0.55 + abs(dz));
  seam = max(smoothstep(0.25, 0.95, sm), 0.6 * (1.0 - abs(2.0 * pool - 1.0)));
  heart = glow;
}
void main(){
  vec3 c, c2; float dp, sm, ht, dx, dy, t1, t2;
  plate(vUv, c, dp, sm, ht);
  if (uPass < 0.5) { gl_FragColor = vec4(c.x, c.yz + 0.5, ht); return; }
  plate(vUv + vec2(uPx.x, 0.0), c2, dx, t1, t2);
  plate(vUv + vec2(0.0, uPx.y), c2, dy, t1, t2);
  // The current runs along the contours of nearness.
  vec2 g = vec2((dx - dp) / (uPx.x * ASP), (dy - dp) / uPx.y);
  vec2 v = vec2(g.y, -g.x) * 0.3;
  v /= max(1.0, length(v));
  gl_FragColor = vec4(0.5 + 0.5 * v, dp, sm);
}`;

// A picture from outside (setPlateTexture): its colour into OKLab, then
// its field found from that: the blurred lightness is the nearness, the
// current runs along it, and the seams are where the lightness turns.
const DERIVE = `precision highp float; varying vec2 vUv;
uniform sampler2D tSrc; uniform vec2 uPx; uniform float uPass;
vec3 lab(vec3 c){
  vec3 lms = vec3(0.4122214708 * c.r + 0.5363325363 * c.g + 0.0514459929 * c.b, 0.2119034982 * c.r + 0.6806995451 * c.g + 0.1073969566 * c.b, 0.0883024619 * c.r + 0.2817188376 * c.g + 0.6299787005 * c.b);
  lms = pow(max(lms, vec3(0.0)), vec3(1.0 / 3.0));
  return vec3(0.2104542553 * lms.x + 0.7936177850 * lms.y - 0.0040720468 * lms.z, 1.9779984951 * lms.x - 2.4285922050 * lms.y + 0.4505937099 * lms.z, 0.0259040371 * lms.x + 0.7827717662 * lms.y - 0.8086757660 * lms.z);
}
float L(vec2 uv){ return texture2D(tSrc, uv).r; }
float wide(vec2 uv, float r){ vec2 o = uPx * r; return 0.2 * (L(uv) + L(uv + vec2(o.x, 0.0)) + L(uv - vec2(o.x, 0.0)) + L(uv + vec2(0.0, o.y)) + L(uv - vec2(0.0, o.y))); }
void main(){
  if (uPass < 0.5) {
    vec3 c = lab(pow(texture2D(tSrc, vUv).rgb, vec3(2.2)));
    gl_FragColor = vec4(c.x, c.yz + 0.5, smoothstep(0.62, 0.9, c.x)); return;
  }
  float r = 5.0, e = wide(vUv, r);
  vec2 g = vec2(wide(vUv + vec2(uPx.x * r, 0.0), r) - wide(vUv - vec2(uPx.x * r, 0.0), r), wide(vUv + vec2(0.0, uPx.y * r), r) - wide(vUv - vec2(0.0, uPx.y * r), r));
  vec2 v = vec2(g.y, -g.x) * 6.0; v /= max(1.0, length(v));
  vec2 f = vec2(L(vUv + vec2(uPx.x * 1.5, 0.0)) - L(vUv - vec2(uPx.x * 1.5, 0.0)), L(vUv + vec2(0.0, uPx.y * 1.5)) - L(vUv - vec2(0.0, uPx.y * 1.5)));
  gl_FragColor = vec4(0.5 + 0.5 * v, smoothstep(0.15, 0.85, e), smoothstep(0.02, 0.16, length(f)));
}`;

// ---- the currents: one field for the plate, the wet and the bodies ----
// Three waves (each a river and its counter river: the curl of a sine) and
// two eddies (each a turn, a spring or a drain). What a topology is, is
// only what these numbers are (the desk sets them and glides between
// them), so the five are one shader and a change of one is never a cut.
// And the filaments: a finer curl, in the tune's time.
const FLOW = `
uniform vec4 uWave[3], uVort[2], uFil;
uniform vec2 uVortK[2];
vec2 flowV(vec2 q){
  vec2 v = vec2(0.0);
  for (int i = 0; i < 3; i++) { vec4 w = uWave[i]; v += vec2(-w.y, w.x) * (w.z * cos(dot(w.xy, q) + w.w)); }
  for (int i = 0; i < 2; i++) { vec2 a = q - uVort[i].xy; v += (vec2(-a.y, a.x) * uVort[i].w + a * uVortK[i].x) * exp(-dot(a, a) * uVort[i].z); }
  return v;
}
// How far in from the frame's edge a place is (the frame with its corners rounded; h: half the frame),
// and the way inward from there. (The way is only asked for near the edge, where it has no seam.)
float edgeD(vec2 s, vec2 h, out vec2 n){
  vec2 q = abs(s) - (h - 0.34), m = max(q, 0.0);
  float l = length(m);
  n = -sign(s) * (l > 1e-4 ? m / l : (q.x > q.y ? vec2(1.0, 0.0) : vec2(0.0, 1.0)));
  return 0.34 - l - min(max(q.x, q.y), 0.0);
}
vec2 filV(vec2 q){
  float a = dot(q, vec2(6.1, 3.7)) + uFil.y, b = dot(q, vec2(-4.3, 7.9)) - uFil.z, c = dot(q, vec2(9.7, -5.2)) + 0.7 * uFil.y;
  a += 1.3 * sin(0.5 * b + uFil.z);
  return vec2(-0.52, 0.85) * cos(a) + vec2(-0.87, -0.48) * (0.8 * cos(b + 0.9 * sin(0.5 * c))) + vec2(0.47, 0.88) * (0.45 * cos(c + a * 0.3));
}
`;

// ---- the wet return: one step of it ----
const ADVECT = `precision highp float; varying vec2 vUv;
uniform sampler2D tPrev, tFieldA, tFieldB;
uniform vec2 uTexel, uCentre, uOrigin;
uniform float uDt, uFloor, uAsp, uMix, uZoom, uVel, uCurl, uKeep, uDiff, uCoolK, uClear, uT, uPercSeed, uCarry, uTunnel, uFlowK;
uniform vec2 uPanV;
uniform vec4 uCrop, uDep[8], uDepD[8], uRing[3], uBlob[6], uBlobV[6], uVisP[6], uTwist[2], uKRw;
uniform vec3 uCool, uDepC[8], uVisC[6], uJewelC;
uniform float uVis[6];
${LAB}
${FLOW}
float hash(vec2 p){ return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
void main(){
  vec2 ext = vec2(uAsp, 1.0) / min(uAsp, 1.0);
  vec2 sp = (vUv - 0.5) * ext, p = sp - uCentre;
  float rp = max(length(p), 1e-4), rk = length(sp - uOrigin);
  vec2 puv = uCrop.xy + toP(uCentre + p / uZoom) * uCrop.zw;
  vec4 f = texture2D(tFieldA, puv);
  if (uMix > 0.001) f = mix(f, texture2D(tFieldB, puv), uMix);
  // Carried along the plate's own current, by the bodies of heat as they
  // drift, and along the currents of the topology; a runaway adds a slow turn.
  vec2 carry = vec2(0.0);
  for (int i = 0; i < 6; i++) { vec2 q = sp - uBlob[i].xy; carry += uBlobV[i].xy * exp(-dot(q, q) * uBlob[i].z); }
  // (And with the plate as the view crosses it; the tunnel draws it all slowly inward.)
  vec2 vel = fromP(f.rg * 2.0 - 1.0) * uVel + carry * uCarry + uCurl * vec2(-p.y, p.x) * exp(-rp * 1.2) + uPanV - uTunnel * p;
  vel += uFlowK * flowV(sp) + uFil.w * filV(sp);
  // The stylus (the lead) and the siren stir it: a turn round where each is.
  for (int i = 0; i < 2; i++) { vec2 a = sp - uTwist[i].xy; vel += vec2(-a.y, a.x) * (uTwist[i].z * 2.5 * exp(-dot(a, a) * uTwist[i].w)); }
  // The kick's ring (the Lab's): the wet is pushed in from the frame's edge on the hit, and the ring leaves a faint trace.
  float kdep = 0.0;
  if (uKRw.x + uKRw.y > 0.0) {
    vec2 kn; float ke = edgeD(sp, 0.5 * ext, kn);
    vel -= sp / (length(sp) + 0.3) * (uKRw.x * exp(-max(ke - uKRw.z, 0.0) / 0.35) * smoothstep(0.0, uKRw.z, ke));
    kdep = uKRw.y * exp(-sq((ke - uKRw.z) / uKRw.w));
  }
  vec2 src = vUv - vel * uDt / ext;
  vec4 c = texture2D(tPrev, src);
  if (uDiff > 0.001) {
    vec2 o = uTexel * 1.5;
    c = mix(c, 0.25 * (texture2D(tPrev, src + vec2(o.x, 0.0)) + texture2D(tPrev, src - vec2(o.x, 0.0)) + texture2D(tPrev, src + vec2(0.0, o.y)) + texture2D(tPrev, src - vec2(0.0, o.y))), uDiff);
  }
  // (Nothing is carried in from beyond the frame.)
  c *= smoothstep(-0.01, 0.05, src.x) * smoothstep(1.01, 0.95, src.x) * smoothstep(-0.01, 0.05, src.y) * smoothstep(1.01, 0.95, src.y) * 0.02 + 0.98;
  c.rgb *= uKeep;
  // Old pigment cools toward the counter wash, and what is too bright
  // deepens and does not burn out: the wet is pigment, and is never white.
  float m = max(c.r, max(c.g, c.b));
  c.rgb = mix(c.rgb, m * uCool, uCoolK);
  c.rgb /= 1.0 + 0.16 * max(m - 0.75, 0.0);
  vec3 add = uJewelC * kdep;
  for (int i = 0; i < 8; i++) {
    vec4 d = uDep[i];
    if (d.w <= 0.0) continue;
    // (A brush and not a dot: drawn out along its own way, bent, and a quill's stroke thinner toward its
    // end. uDepD: the way, how far it is drawn out (negative: and tapered), how bent. 1 and 0: a dot, as it was.)
    vec4 e = uDepD[i];
    vec2 a = sp - d.xy;
    float st = abs(e.z), al = dot(a, e.xy) / st, ac = dot(a, vec2(-e.y, e.x)) - e.w * al * al * st / d.z;
    add += uDepC[i] * (d.w * exp(-(al * al + ac * ac) / (d.z * d.z)) * (e.z < 0.0 ? clamp(1.0 + 0.8 * al / d.z, 0.0, 1.8) : 1.0));
  }
  // The faint trace of the brightest crests: the kick's ring, the return's wave.
  for (int i = 0; i < 3; i++) {
    vec4 k = uRing[i];
    if (k.y <= 0.0) continue;
    add += uJewelC * (k.y * exp(-sq((rk - 0.03 - k.z * k.x) / (0.1 + 1.3 * k.w * k.x))));
  }
  // The visitors, each its own ink, each where the desk has put it (uVisP).
  // The lead: a stylus drawn through the water at the tune's height, which leaves a ribbon as it goes
  // (and a fainter band across the frame at that height, so a held note is seen).
  if (uVis[0] > 0.0) { vec2 a = sp - uVisP[0].xy; float y0 = uVisP[0].y + 0.05 * sin(sp.x * 2.1 + uT * 0.5);
    add += uVisC[0] * (uVis[0] * (2.6 * exp(-dot(a, a) / sq(uVisP[0].z)) + 0.22 * exp(-sq((sp.y - y0) / (1.4 * uVisP[0].z))) * (0.6 + 0.4 * sin(sp.x * 3.0 - uT * 1.15)))); }
  // The horn: a broad warm swell, coming in from its side.
  if (uVis[1] > 0.0) { vec2 a = (sp - uVisP[1].xy) * vec2(0.7, 1.15); add += uVisC[1] * (uVis[1] * exp(-dot(a, a) / 0.11)); }
  // The siren: a soft light going round, and its wake.
  if (uVis[2] > 0.0) { vec2 a = sp - uVisP[2].xy; add += uVisC[2] * (uVis[2] * exp(-dot(a, a) / 0.014)); }
  // The hand drums: where their dimples are (uVisP[3]: the place, and how far each has opened), a little ink in each;
  // or, as they were, a scatter of dots along the seams (uVisP[3].w 0).
  if (uVis[3] > 0.0) {
    if (uVisP[3].w > 0.5) { float cs = cos(uVisP[3].z * 40.0), sn = sin(uVisP[3].z * 40.0);
      for (int i = 0; i < 3; i++) { vec2 o = i == 0 ? vec2(0.0) : i == 1 ? vec2(0.13, 0.05) : vec2(-0.07, 0.12); vec2 a = sp - uVisP[3].xy - vec2(o.x * cs - o.y * sn, o.x * sn + o.y * cs); add += uVisC[3] * (uVis[3] * 0.5 * exp(-dot(a, a) / 0.0016)); } }
    else { vec2 g = sp * 11.0, cell = floor(g); float h = hash(cell + uPercSeed); vec2 a = g - cell - 0.25 - 0.5 * vec2(hash(cell + 3.1 + uPercSeed), hash(cell + 7.7 + uPercSeed)); add += uVisC[3] * (uVis[3] * step(0.8, h) * f.a * exp(-dot(a, a) / 0.03)); }
  }
  // The sigh and the drone: a veil across the middle of the frame, rising.
  if (uVis[4] > 0.0) add += uVisC[4] * (uVis[4] * exp(-sq((sp.y - uVisP[4].y) / 0.3)) * (0.6 + 0.4 * sin(sp.x * 1.7 + uT * 0.2)));
  // The voice: rings leaving one place.
  if (uVis[5] > 0.0) { float r = length(sp - uVisP[5].xy), r1 = fract(uT * 0.3) * 0.7, r2 = fract(uT * 0.3 + 0.5) * 0.7; add += uVisC[5] * (uVis[5] * ((1.0 - r1 / 0.7) * exp(-sq((r - r1) / 0.04)) + (1.0 - r2 / 0.7) * exp(-sq((r - r2) / 0.04)))); }
  c.rgb = max(c.rgb + add - uFloor, vec3(0.0)) * (1.0 - uClear);
  gl_FragColor = vec4(c.rgb, 1.0);
}`;

// ---- the desk ----
const VIEW = `precision highp float; varying vec2 vUv;
uniform sampler2D tCanvas, tPlateA, tPlateB, tFieldA, tFieldB, tGrain;
uniform float uAspect, uMix, uZoom, uLod, uGain, uDry, uWet, uSat, uRelief, uSweep, uBreath, uFake, uFrost, uHeart, uResid, uVel, uCurl, uStab, uGran, uDeepen, uOuter, uMove, uReese;
uniform float uHeave, uLurch, uPhase, uSpan, uBody, uBlobH[6], uWetMode, uCon, uSplit, uHueA, uFlowA, uKickK;
uniform vec4 uCrop, uBass, uKick[3], uSnare[3], uWave2, uBlob[6], uBlobV[6], uWarp[3], uDrop[8], uDropB[8], uTwist[2];
uniform vec4 uHat, uGlass, uGlassN, uKal, uSplitA, uMoodM, uKR, uTide, uIris;
uniform float uVoc[8], uVocR; uniform vec4 uVocP, uVocQ; uniform vec3 uVocK, uIrisR, uIrisA;
uniform vec2 uKR2; uniform float uKHue, uSnK, uWetHue;
uniform vec4 uMixD, uPerc, uKalP, uGP, uGQ, uSurf;
uniform vec3 uCaus, uWarpD;
uniform vec3 uFine; uniform vec2 uIrid, uRingK, uMoodL, uSol, uWob;
uniform vec3 uTone[5], uJewelC, uSkank, uOrgan, uSpring, uChop, uWarpP, uOrganC, uStabC, uSkankC;
uniform vec2 uCentre, uOrigin, uLight;
${LAB}
${FLOW}
const vec3 LUMA = vec3(0.2126, 0.7152, 0.0722);
// OKLab to light, for the picture itself: a colour richer than the screen can show is drawn in toward its
// own grey until it can be (as light as it was, and the hue it was), where cutting it off at nothing made a
// deep green a signal green.
vec3 rgbG(vec3 c){
  vec3 lms = vec3(c.x + 0.3963377774 * c.y + 0.2158037573 * c.z, c.x - 0.1055613458 * c.y - 0.0638541728 * c.z, c.x - 0.0894841775 * c.y - 1.2914855480 * c.z);
  lms = lms * lms * lms;
  vec3 r = vec3(4.0767416621 * lms.x - 3.3077115913 * lms.y + 0.2309699292 * lms.z, -1.2684380046 * lms.x + 2.6097574011 * lms.y - 0.3413193965 * lms.z, -0.0041960863 * lms.x - 0.7034186147 * lms.y + 1.7076147010 * lms.z);
  float l = max(dot(r, LUMA), 0.0), mn = min(r.r, min(r.g, r.b));
  if (mn < 0.0) r = l + (r - l) * (l / (l - mn));
  return max(r, vec3(0.0));
}
// How far round the wheel a place's colour is turned toward a colour t (the sine of the angle between them:
// nothing where it is that colour already, and the most a quarter of the wheel away). A chord turns the
// painting's colours toward its own and makes them richer; it never mixes them with it, since a blue mixed
// with a gold is a grey, and that was the veil.
float toward(vec2 c, vec2 t){ return (c.x * t.y - c.y * t.x) / (max(length(c), 0.02) * max(length(t), 1e-4)); }
void main(){
  vec2 ext = vec2(uAspect, 1.0) / min(uAspect, 1.0);
  vec2 sp = (vUv - 0.5) * ext;
  // (The kick's ring is the frame's, so it is measured before anything folds the place.)
  vec2 kn = vec2(0.0), ks = sp; float ke = 1.0;
  if (uKR.y > 0.0) ke = edgeD(sp, 0.5 * ext, kn);
  // ---- the kaleido fold: a soft mirror whose (bent) axis comes in from beyond the frame; nothing is
  // ever cut, since the fold is sqrt(x*x + e), which has no corner ----
  if (uKal.x < 2.5) {
    vec2 n = uKal.zw, t = vec2(-n.y, n.x);
    float u = dot(sp, n) + 0.1 * sin(dot(sp, t) * 2.3 + uKal.y * 6.0);
    sp += n * (sqrt(sq(u + uKal.x) + 0.0028) - uKal.x - u);
    // (And a second one across it, a little behind the first.)
    float u2 = dot(sp, t) + 0.08 * sin(dot(sp, n) * 2.9 - uKal.y * 6.0), a2 = uKal.x * 1.6 + 0.12;
    if (a2 < 2.0) sp += t * (sqrt(sq(u2 + a2) + 0.0028) - a2 - u2);
  }
  // ---- or a ROSETTE: the frame folded round its middle into three or six, each part the mirror of the
  // next. The angle is folded by a rounded triangle wave (so no part has an edge), and the middle is left
  // as it is and the fold comes in round it (so nothing is pinched to a point there) ----
  if (uKalP.y > 0.003) {
    vec2 q = sp - uCentre + 1e-5; float r = length(q);
    float a = asin(0.965 * sin(uKalP.x * (atan(q.y, q.x) + uKalP.z))) / uKalP.x + uKalP.w;
    sp = mix(sp, uCentre + sqrt(r * r + 0.03) * vec2(cos(a), sin(a)), uKalP.y * (1.0 - exp(-r * r / 0.06)));
  }
  vec2 p = sp - uCentre;
  float rp = max(length(p), 1e-4);
  vec2 uv0 = uCrop.xy + toP(uCentre + p / uZoom) * uCrop.zw;
  vec4 f0 = texture2D(tFieldA, uv0);
  if (uMix > 0.001) f0 = mix(f0, texture2D(tFieldB, uv0), uMix);
  vec2 fl = fromP(f0.rg * 2.0 - 1.0);
  float near = 0.45 + 0.9 * f0.b;

  // ---- the liquid: three slow swells crossing the plate ----
  vec2 sw = uWarp[0].zw * sin(dot(uWarp[0].xy, sp) + uWarpP.x) + uWarp[1].zw * sin(dot(uWarp[1].xy, sp) + uWarpP.y) + uWarp[2].zw * sin(dot(uWarp[2].xy, sp) + uWarpP.z);
  // ---- and six bodies of heat in it (seen through the same swell, so none is ever round) ----
  // Each is a soft lens on the plate, and carries what is under it along.
  vec2 sb = sp + 1.6 * sw, lens = vec2(0.0), carry = vec2(0.0), gM = vec2(0.0);
  float M = 0.0, heat = 0.0, note = 0.0;
  // (How far the liquid's surface gathers what is seen through it, or spreads it: the divergence of the
  // bend, which for the swells and the bodies' lenses is known exactly and costs no reading. Where it
  // gathers, light does: the caustics, below.)
  // (uWarpD: each swell's wave number along its own push, found once a frame.)
  float dv = dot(uWarpD, cos(vec3(dot(uWarp[0].xy, sp), dot(uWarp[1].xy, sp), dot(uWarp[2].xy, sp)) + uWarpP));
  for (int i = 0; i < 6; i++) {
    vec4 b = uBlob[i], bv = uBlobV[i];
    vec2 q = sb - b.xy; q.x *= bv.w;
    float ee = dot(q, q) * b.z, c = exp(-ee);
    M += c; heat += c * b.w; note += c * uBlobH[i];
    lens -= q * (c * bv.z); carry += bv.xy * c; gM -= q * (c * b.z);
    // (As for a round body: one drawn out tall is near enough.)
    dv -= c * bv.z * (2.0 - 2.0 * ee);
  }
  vec2 d = sw + lens * (1.0 + uHeave);
  float body = smoothstep(0.3, 0.95, M), rim = smoothstep(0.2, 0.55, M) * smoothstep(1.05, 0.55, M);
  vec2 gn2 = gM / max(length(gM), 1e-3);
  // ---- the currents of the topology (they carry the paint, below), and the filaments folded into
  // them: read where the currents have already bent the place, so a fold is folded again ----
  vec2 fv = flowV(sb);
  d += uFil.x * filV(sp + 2.2 * sw + 0.5 * fv);
  // ---- growl, acid, reese: the bodies' edges wobble ----
  // (Along the way out of the body, and nothing where that way is not known: no direction is ever snapped to.)
  d += gM * (rim * uWob.x / (0.6 + length(gM)) * sin(dot(sp, vec2(13.0, 9.0)) + uWob.y));
  // ---- the lead's stylus and the siren: the painting is twisted round where each is ----
  for (int i = 0; i < 2; i++) { vec2 a = sp - uTwist[i].xy; d += vec2(-a.y, a.x) * (uTwist[i].z * exp(-dot(a, a) * uTwist[i].w)); }
  // ---- a voice recording: an iris in one place. A round lens that opens with the voice's loudness (the
  // painting under it is seen nearer, and in another colour), a soft dark rim, and a ring sent out on
  // each syllable ----
  float iris = 0.0, irisE = 0.0;
  if (uIris.w > 0.003) {
    vec2 a = sp - uIris.xy; float ra = max(length(a), 1e-4), R = uIris.z;
    iris = uIris.w * exp(-sq(ra / R) * 1.4);
    // (Never so strong that the middle of it is one point of the painting, which was a flat disc.)
    d -= a * (0.6 * min(iris, 0.9));
    float u = (ra - R) / (0.3 * R + 0.02);
    irisE = uIris.w * exp(-u * u);
    d += a / ra * (uIris.w * 0.03 * u * exp(-u * u));
    for (int i = 0; i < 3; i++) { float v = (ra - uIrisR[i]) / 0.05, e = uIrisA[i] * exp(-v * v); d += a / ra * (0.06 * v * e); irisE += 0.7 * e; }
  }
  // ---- the vocoder: a row of upright bars of glass across the frame, each a rod that stands as tall
  // and as thick as its band speaks and is gone when it is quiet (a rod of glass, so rounded: nothing
  // in it has an edge) ----
  float voc = 0.0, vocE = 0.0;
  if (uVocK.x > 0.003) {
    // (The Lab's Vocoder bars. uVocP: how many across (each reads the band it stands over), how far they sway
    // and drift, how wide a bar is in its place, how tall. uVocQ: how far one bends what is behind it, how far
    // it turns the colour, how dark its rim, how soft its ends.)
    float fx = (sp.x / ext.x + 0.5) * uVocP.x + uVocP.y * sin(sp.y * 2.1 + uVocK.y), t = fract(fx + uVocR), lv = uVoc[int(clamp(floor((floor(fx + uVocR) + 0.5 - uVocR) / uVocP.x * 8.0), 0.0, 7.0))];
    float w = pow(sq(sin(3.14159265 * t)), uVocP.z), tall = (0.12 + 0.88 * lv) * 0.5 * ext.y * uVocP.w;
    float open = uVocK.x * smoothstep(0.02, 0.3, lv) * smoothstep(tall, tall - uVocQ.w, abs(sp.y - uVocK.z));
    voc = open * w;
    vocE = open * sq(sin(6.2831853 * t)) * uVocQ.z;
    d.x += uVocQ.x * open * sin(6.2831853 * t) / uVocP.x * ext.x;
  }
  // ---- the rising wash into a drop: a tide's front that climbs the frame from the bottom over the build,
  // tighter as the drop nears. The painting is gathered at the front, and what is under it is lifted and
  // is another colour ----
  float tideU = 0.0, tideE = 0.0;
  if (uTide.y > 0.003) {
    float yf = uTide.x + uTide.w * (0.05 * sin(sp.x * 4.3 + uPhase * 6.2831853) + 0.028 * sin(sp.x * 9.1 - 2.0 * uPhase * 6.2831853));
    float u = (sp.y - yf) / uTide.z;
    tideU = uTide.y * smoothstep(0.6, -0.6, u);
    tideE = uTide.y * exp(-u * u);
    d.y += uTide.y * (0.2 * uTide.z + 0.02) * 2.0 * u * exp(-u * u) - 0.035 * tideU * (1.0 + 0.6 * sin(sp.y * 9.0 + sp.x * 3.0 + uPhase * 12.566));
  }

  // ---- one piece of glass, now and then, drifting over the plate: a wide band that draws out what is
  // behind it (an anamorphic lens), or a round magnifier. Soft at its edge, a shade at its rim, what is
  // seen through it turned a little round the wheel; no light of its own ----
  float gp = 0.0, gpE = 0.0;
  if (uGQ.z > 0.003) {
    vec2 a = sp - uGP.xy, n = uGP.zw, t = vec2(-n.y, n.x);
    float an = dot(a, n), at = dot(a, t), g = exp(-sq(sq(an * uGQ.x)) - sq(sq(at * uGQ.y)));
    gp = uGQ.z * g; gpE = uGQ.z * 4.0 * g * (1.0 - g);
    d -= (n * an + t * (at * uGQ.w)) * (0.42 * gp);
  }
  // ---- kick: the whole relief heaves at once (above), and a refracting ring leaves the heaviest body ----
  vec2 po = sp - uOrigin; float ro = max(length(po), 1e-4);
  float push = 0.0, crest = 0.0;
  for (int i = 0; i < 3; i++) {
    vec4 k = uKick[i];
    if (k.y <= 0.0) continue;
    float g = exp(-sq((ro - 0.03 - k.z * k.x) / (0.09 + 0.14 * k.x))), a = k.y * exp(-k.x / 0.45);
    push += g * a;
    crest += g * a * (0.35 + 0.65 * exp(-k.x / 0.24));
  }
  if (uWave2.y > 0.0) {
    float g = exp(-sq((ro - 0.05 - 1.1 * uWave2.x) / (0.1 + 0.16 * uWave2.x))), a = uWave2.y * exp(-uWave2.x / 1.3);
    push += 1.7 * g * a; crest += 0.8 * g * a;
  }
  d -= po / ro * (push * uKickK * near * smoothstep(0.0, 0.12, ro));
  // ---- the kick as a RING just inside the frame (the Lab's choice): a ridge of glass that follows the
  // frame round, standing faintly and swelling inward on each kick, and the whole liquid pushed in from
  // it on the hit and let back. It bends the painting and turns its colour; it is never a line and it
  // lays no light of its own. The middle is left to the bass, the chords and the tune. ----
  float kc = 0.0, kt = 0.0;
  if (uKR.y > 0.0) {
    float e0 = uKR.z + 0.05 * uKR.x, w = uKR.w * (1.0 + 0.45 * uKR.x), kx = (ke - e0) / w, kg = exp(-kx * kx), A = uKR.y * (uKR2.y + uKR.x);
    d -= kn * (1.7 * A * w * kx * kg);
    d += ks / (length(ks) + 0.3) * (uKR2.x * uKR.x * exp(-max(ke - e0, 0.0) / 0.42) * smoothstep(0.0, e0, ke));
    kc = min(1.3, kg * A); kt = min(1.0, exp(-sq(kx + 1.7)) * A);
    crest += 0.5 * kg * uKR.x * uKR.y;
  }
  // (Across the strata: what is near comes nearer.)
  d += vec2(-fl.y, fl.x) * (uLurch * (f0.b - 0.45));
  // ---- bass: the plate bends along its own currents ----
  d += fl * ((uBass.x + uBass.w * sin(TAU * (uv0.x + uv0.y) + uReese)) * near) + vec2(uBass.z * f0.b, uBass.y * (0.4 + 0.6 * f0.b));
  // ---- snare: a curved shear along the current, on its side ----
  float sheen = 0.0;
  for (int i = 0; i < 3; i++) {
    vec4 s = uSnare[i];
    if (s.w == 0.0) continue;
    vec2 a = sp - s.xy;
    float g = exp(-dot(a, a) / 0.32), en = (1.0 - exp(-s.z / 0.02)) * exp(-s.z / 0.28) * g;
    d += (fl + 0.7 * vec2(-a.y, a.x)) * (s.w * en * uSnK);
    sheen += abs(s.w) * g * (1.0 - exp(-s.z / 0.03)) * exp(-s.z / 0.28);
  }
  // ---- spring: a fine ripple across the tray ----
  float rip = 0.0;
  if (uSpring.x > 0.002) { rip = sin(rp * 46.0 - uSpring.y) * exp(-rp * 1.3); d += p / rp * (uSpring.x * 0.006 * rip); }

  // ---- the hand drums: a cluster of three small dimples in the surface, where the heavy body is (smaller
  // and warmer than a hat's ripple: a finger on water) ----
  float pcE = 0.0;
  if (uPerc.w > 0.003) {
    float cs = cos(uPerc.z * 40.0), sn = sin(uPerc.z * 40.0), gr = 1.0 - exp(-uPerc.z / 0.1);
    for (int i = 0; i < 3; i++) {
      vec2 o = i == 0 ? vec2(0.0) : i == 1 ? vec2(0.13, 0.05) : vec2(-0.07, 0.12);
      vec2 a = sp - uPerc.xy - vec2(o.x * cs - o.y * sn, o.x * sn + o.y * cs);
      float ra = max(length(a), 1e-4), R = (0.085 - 0.02 * float(i)) * gr, x = (ra - R) / 0.024, g = exp(-x * x);
      d += a / ra * (uPerc.w * 0.02 * (0.4 * g - 1.6 * x * g) * smoothstep(0.0, 0.02, ra));
      pcE += g * uPerc.w;
    }
  }
  // ---- the hats. Each of the eight newest is a PRISM CUT (a bent band across the frame: the painting
  // jumps sideways inside it and is spread into a spectrum, with a dark edge behind it; an open hat's is
  // a wide curtain that crosses the frame) or a MERCURY RIPPLE (a crown: a crest and the trough behind
  // it, the colour inside the crest turned right round the wheel, the trough dark; an open hat's folds
  // the painting inside its wake). Neither lays any light on the picture: they bend it and turn it. ----
  float pr = 0.0, prX = 0.0, prS = 0.0, prF = 0.0, mr = 0.0, mrT = 0.0;
  vec2 prN = vec2(0.0);
  for (int i = 0; i < 8; i++) {
    vec4 h = uDrop[i];
    if (h.w <= 0.0) continue;
    vec4 hb = uDropB[i];
    vec2 a = sp - h.xy; float op = hb.x, at = 1.0 - exp(-h.z / 0.012);
    if (hb.y < 0.5) {
      vec2 n = hb.zw, t = vec2(-n.y, n.x);
      // (hb.y above nothing and under a half: a break's SLIT, a narrower and more bent cut, its own size.)
      float al = dot(a, t), hs = uHat.y + (0.8 - uHat.y) * step(0.05, hb.y), w = hs * (0.075 + 0.1 * op) * (1.0 - 1.5 * hb.y);
      float s = dot(a, n) + (0.24 + 2.2 * hb.y) * al * al - op * 1.7 * uHat.y * h.z;
      float xi = s / w, x2 = xi * xi, ft = exp(-x2 * x2), len = exp(-sq(al / (hs * (1.05 + 1.4 * op) * (1.0 - 1.2 * hb.y))));
      float env = h.w * at * exp(-h.z / (0.22 + 0.42 * op)) * len, m = ft * env;
      // (A slab of glass laid across the painting: inside it everything has jumped sideways, and its two
      // edges are where the light is spread.)
      d += t * (m * uHat.x * (0.1 + 0.05 * op));
      pr += m; prX += m * xi; prN += n * m; prF += 4.0 * ft * (1.0 - ft) * env;
      prS += exp(-sq(xi + 1.5) * 5.0) * env;
    } else {
      float ra = max(length(a), 1e-4);
      float R = uHat.y * (0.24 + 0.32 * op) * (1.0 - exp(-h.z / (0.13 + 0.25 * op))), w = uHat.y * (0.034 + 0.03 * op) + 0.17 * R;
      float x = (ra - R) / w, g = exp(-x * x), env = h.w * at * exp(-h.z / (0.27 + 0.5 * op));
      // (A second crest inside the first, half as far out.)
      float g2 = exp(-sq((ra - 0.52 * R) / (0.8 * w)));
      d += a / ra * (env * uHat.x * (0.065 + 0.03 * op) * (0.5 * g - 1.65 * x * g + 0.45 * g2) * smoothstep(0.0, 0.03, ra));
      // (An open one: what is inside its ring is drawn to the middle of it, a lens that folds the painting.)
      d -= a * (op * env * uHat.x * 0.3 * smoothstep(R, 0.25 * R, ra));
      mr += (g + 0.5 * g2) * env; mrT += exp(-sq(x - 1.7)) * env;
    }
  }
  // STEPPED GLASS: fluted ribs across a band of the frame, which go on one notch with each hat and melt
  // flat when the hats stop. (Ribs of glass, so rounded: a sine leaned over, never a saw.)
  float gl = 0.0;
  if (uGlass.x > 0.003) {
    vec2 n = uGlassN.xy, t = vec2(-n.y, n.x);
    float gy = dot(sp, t), gx = dot(sp, n) + 0.09 * sin(gy * 2.3 + uGlass.w);
    float band = uGlass.x * exp(-sq((gy - uGlassN.z) / uGlassN.w));
    float ph = gx * uGlass.z + uGlass.y;
    d += n * (band * uHat.x * 0.045 * sin(ph + 0.7 * sin(ph)));
    gl = band * cos(ph);
  }
  // (And the whole surface shivers finely, a step on with each hat.)
  d += uFine.x * vec2(sin(dot(vec2(17.0, 9.0), sp) + uFine.y), sin(dot(vec2(-11.0, 15.0), sp) - 1.3 * uFine.y));
  d.y -= 0.03 * uSweep * (1.0 - f0.b);
  // (The Lab's Surface, a FLUTED LENS: upright ribs of glass over the whole frame, deeper with the passage's energy.)
  float flu = 0.0;
  if (uSurf.x > 1.5) { float ph = sp.x * 22.0 + 0.8 * sin(sp.y * 1.7 + uSurf.z); flu = cos(ph); d.x += uSurf.y * 0.045 * sin(ph + 0.7 * sin(ph)); }
  d *= uMove;

  vec2 uv1 = uv0 + toP(d) * uCrop.zw;
  // The paint moves with the liquid: two readings of the plate, each
  // carried a while and let go as the other takes over, so it flows on
  // and is never smeared. It is carried by the bodies and along the
  // currents of the topology (rivers, eddies, a spring).
  vec2 adv = toP((carry + uFlowA * fv) * (uSpan * uMove)) * uCrop.zw;
  float wA = 1.0 - abs(2.0 * uPhase - 1.0); wA = wA * wA * (3.0 - 2.0 * wA);
  vec2 uvA = uv1 - adv * (uPhase - 0.5), uvB = uv1 - adv * (fract(uPhase + 0.5) - 0.5);
  vec4 pc = mix(texture2DLodEXT(tPlateA, uvB, uLod), texture2DLodEXT(tPlateA, uvA, uLod), wA), f1 = texture2D(tFieldA, uv1);
  // A new plate comes in as a liquid does, and never as a fade (a fade is both pictures at half, and flat
  // for as long as it lasts). Painted over again (a return, a chapter), it wells up through the old one's
  // deep ground first and spreads over its crests; a new TRACK sweeps in along the current, as fresh oil
  // displaces what was in the dish (uMixD: the way it comes, and how much of each). Along the front the
  // pigment gathers: a band a shade deeper and richer.
  float mxE = 0.0;
  if (uMix > 0.001) {
    float thr = mix(f1.b, clamp(0.5 + dot(sb + 5.0 * fv, uMixD.xy) * uMixD.z + 0.22 * (f1.b - 0.5), 0.0, 1.0), uMixD.w);
    float m = smoothstep(thr - 0.13, thr + 0.13, uMix * 1.26 - 0.13);
    pc = mix(pc, mix(texture2DLodEXT(tPlateB, uvB, uLod), texture2DLodEXT(tPlateB, uvA, uLod), wA), m); f1 = mix(f1, texture2D(tFieldB, uv1), m);
    mxE = 4.0 * m * (1.0 - m);
  }
  // A prism's dispersion: the painting read a little to either side of the cut, and the red of one and the
  // blue of the other kept (only inside a cut: nothing is read anywhere else).
  vec3 split = vec3(0.0);
  float prm = min(pr, 1.4);
  if (prm > 0.03 && uHat.z > 0.01) {
    vec2 o = toP(prN / max(length(prN), 1e-3)) * uCrop.zw * (0.03 * uHat.z);
    vec2 um = mix(uvB, uvA, wA);
    vec4 a = texture2DLodEXT(tPlateA, um + o, uLod), b = texture2DLodEXT(tPlateA, um - o, uLod);
    vec3 r0 = rgb(vec3(pc.x, pc.yz - 0.5));
    split = prm * vec3(rgb(vec3(a.x, a.yz - 0.5)).r - r0.r, 0.0, rgb(vec3(b.x, b.yz - 0.5)).b - r0.b);
  }
  vec3 c = vec3(pc.x, pc.yz - 0.5);
  // The track's three moods: the plate's own colours carried toward the act's (a turn, a stretch and a
  // shift of the two colour axes, and of the lightness), with nothing painted again.
  c = vec3(c.x * uMoodL.x + uMoodL.y, c.y * uMoodM.x - c.z * uMoodM.y + uMoodM.z, c.y * uMoodM.y + c.z * uMoodM.x + uMoodM.w);
  c.x *= 1.0 - 0.1 * mxE; c.yz *= 1.0 + 0.4 * mxE;
  float B = f1.b, seam = f1.a;
  vec2 grd = fromP(vec2(0.5 - f1.g, f1.r - 0.5) * 2.0);
  // The pigment's grain rides the plate.
  vec4 gn = texture2D(tGrain, uv1 * vec2(ASP, 1.0) * 6.0);
  float gran = uGran * (gn.g - 0.5);
  c.x *= 1.0 + gran * (0.5 + 0.9 * seam);
  c.yz *= 1.0 + 0.6 * gran * seam;

  // ---- the chord turns the two washes apart: the primary one way round the wheel, the counter wash the other ----
  float wsp = clamp(dot(c.yz - uSplitA.xy, uSplitA.zw), 0.0, 1.0);
  // ---- the bodies, plainly: the warm toward the painting's heart, the cool toward its counter wash, the
  // pigment pooled dark and rich along their rims ----
  float ht = heat / max(M, 0.08);
  vec3 bc = mix(uTone[2], mix(uTone[1], uTone[3], 0.3), ht);
  bc.yz *= 1.3;
  c = lmix(c, bc, min(0.86, uBody * 0.5 * body));
  c.x += uBody * (0.05 * body * (ht - 0.5) - 0.055 * rim);
  c.yz *= 1.0 + 0.42 * uBody * rim;
  // (Each body's colour turned by the note it has: the bass's, the chord's, the tune's. And the chorus and
  // the phaser: the colour along the rims drifting round and back.)
  { float an = uSplit * (2.0 * wsp - 1.0) + min(uBody, 1.3) * body * note / max(M, 0.08) + uIrid.x * rim * sin(TAU * (uv1.x - uv1.y) * 2.0 + uIrid.y), ca = cos(an), sa = sin(an); c.yz = vec2(c.y * ca - c.z * sa, c.y * sa + c.z * ca); }

  // ---- stab: a raking light from the chord's side. The slopes that face it go to molten gold, and the
  // ones that face away go deeper: the contrast rises, and nothing is washed ----
  float shade = dot(grd, uLight), shade2 = dot(gn2, uLight) * rim, th = 0.0;
  c.x *= 1.0 + 0.1 * uRelief * shade + 0.07 * uBody * shade2;
  // ---- the caustics: where the surface gathers, the colour is richer and a shade lighter, a jewel's
  // light and never a white one (the colour rises faster than the lightness); where it spreads, deeper ----
  if (uCaus.x > 0.001) { float ca = -dv * (1.0 + uHeave) * uMove; ca = uCaus.x * ca / (1.0 + 0.8 * abs(ca)); ca = min(ca, 0.7); c.x *= 1.0 + 0.34 * ca * (ca > 0.0 ? smoothstep(0.86, 0.5, c.x) : 1.0); c.yz *= 1.0 + 0.9 * ca; }
  // ---- a second light, all the time: from behind the bodies, opposite the chord's. The rim that faces
  // away from the key is turned toward the counter wash and made richer (a cool edge of glass), the one
  // that faces it a shade warmer and lighter. The bodies are round for it, and the frame no brighter ----
  if (uCaus.y > 0.001) {
    float back = uCaus.y * (max(0.0, -shade2) + 0.3 * max(0.0, -shade) * uRelief), key = uCaus.y * max(0.0, shade2);
    th += 0.9 * back * toward(c.yz, uTone[2].yz);
    c.yz *= 1.0 + 0.55 * back + 0.25 * key;
    c.x *= 1.0 - 0.1 * back + 0.13 * key;
  }
  // (The field's slope is rough in places: the light is laid across it widely, so its edge is a gradient.)
  float lit = smoothstep(-0.3, 0.8, 1.1 * shade + 1.3 * shade2 + 0.5 * dot(sp, uLight) + 0.1), gz = uStab * lit * lit;
  float pale = smoothstep(0.09, 0.02, length(c.yz));
  th += 0.95 * gz * toward(c.yz, uStabC.yz);
  c.yz = c.yz * (1.0 + 0.5 * gz) + uStabC.yz * (0.45 * gz * pale);
  c.x *= 1.0 + 0.17 * gz - 0.14 * uStab * (1.0 - lit);
  // ---- skank: the rims and the seams flare, one side in one colour and the other in its opposite ----
  float sk = uSkank.x * max(seam, 0.9 * rim) * smoothstep(-0.3, 0.3, sp.x * uSkank.y + 0.08);
  th += 1.1 * sk * toward(c.yz, uSkankC.yz);
  c.yz = c.yz * (1.0 + 0.7 * sk) + uSkankC.yz * (0.45 * sk * pale);
  c.x += 0.035 * sk;
  // ---- organ: a jewel's glow deep inside the bodies (and faintly in the middle depths), a step round the wheel from the wash ----
  float ob = uOrgan.x * max(smoothstep(0.5, 1.25, M), 0.45 * smoothstep(0.2, 0.4, B) * smoothstep(0.8, 0.6, B) * (0.55 + 0.45 * sin(TAU * (2.0 * uv1.x + uv1.y) + uOrgan.y)));
  th += 1.1 * ob * toward(c.yz, uOrganC.yz);
  c.yz = c.yz * (1.0 + 0.5 * ob) + uOrganC.yz * (0.45 * ob * pale);
  c.x += (uOrganC.x - c.x) * 0.3 * ob;
  // ---- acid, growl: an oil-slick along the folds. The colour is folded through itself, as a soap film's is ----
  if (uSol.x > 0.003) { float e = uSol.x * min(1.0, 0.25 + seam + rim); c.yz += e * 0.055 * vec2(sin(c.z * 44.0 + uSol.y), sin(c.y * 44.0 - 1.3 * uSol.y)); }
  // A held bass note deepens the colour of the low ground (it used to darken it); the sweep lifts it to air.
  c.yz *= 1.0 + 0.3 * uDeepen * (1.0 - B);
  c.x *= 1.0 - 0.06 * uDeepen * (1.0 - B);
  c.x += 0.1 * uSweep * (1.0 - B);
  c.yz *= (1.0 - 0.25 * uSweep * (1.0 - B)) * uSat;
  // (What the tide has covered is another colour, richer and a shade deeper, and its front is a deeper
  // band; inside the iris and inside a bar of the vocoder the painting is turned round the wheel, and
  // their rims are a shade. None of them lays a light on it.)
  th += 1.0 * tideU + 0.5 * tideE - 1.7 * iris + 0.9 * irisE + uVocQ.y * voc + 0.55 * min(pcE, 1.2) + 0.55 * gp;
  c.yz *= 1.0 + 0.35 * tideU + 0.5 * iris + 0.5 * voc + 0.3 * irisE + 0.3 * min(pcE, 1.2) + 0.22 * gp;
  c.x *= (1.0 - 0.17 * gpE) * (1.0 + 0.05 * gp) * (1.0 + 0.11 * flu * uSurf.y);
  // (The Lab's Surface, a WET LITHOGRAPH: the paper's tooth, which stays where the frame is while the
  // liquid moves under it, and the pigment pooled darker and richer along every seam. Nothing is blurred.)
  if (uSurf.x > 0.5 && uSurf.x < 1.5) {
    float tooth = texture2D(tGrain, sp * 5.3 + 0.37).b + 0.5 * texture2D(tGrain, sp * 13.0).g - 0.75;
    c.x *= (1.0 + 0.11 * uSurf.y * tooth) * (1.0 - 0.13 * uSurf.y * seam);
    c.yz *= 1.0 + uSurf.y * (0.24 * seam - 0.12 * tooth);
  }
  c.x *= (1.0 - 0.08 * tideU - 0.26 * tideE) * (1.0 - 0.24 * irisE) * (1.0 - vocE) * (1.0 + 0.07 * voc + 0.06 * iris);
  // ---- the hats' colour: a spectrum across a cut, the wheel turned right round inside a ripple's crest,
  // the glass's ribs tinted one way and the other; and their shadows. No light is added ----
  float mrc = min(mr, 1.2), xs = clamp(prX / max(pr, 0.05), -1.6, 1.6), gla = abs(gl), prf = min(prF, 1.3);
  float ha = uHueA + th + uHat.z * (1.05 * prm + 2.1 * mrc + 1.3 * gl) + uKHue * kc;
  { float ca = cos(ha), sa = sin(ha); c.yz = vec2(c.y * ca - c.z * sa, c.y * sa + c.z * ca); }
  // (A cut's two edges are a spectrum whatever they cross: one edge warm and the other cool, as rich as a
  // jewel; between them the painting's own colour, a third of the wheel round. A ripple's crest the same, in one hue.)
  { float sa2 = uHat.w + 2.0 * xs + 2.4 * mrc, k = min(0.92, uHat.z * (0.8 * prf + 0.1 * prm + 0.5 * mrc));
    c.yz = mix(c.yz, 0.22 * vec2(cos(sa2), sin(sa2)), k);
    c.x += (0.68 - c.x) * 0.5 * k; }
  c.yz *= 1.0 + uHat.z * 0.3 * (gla + mrc + 0.6 * prm) + 0.45 * kc;
  c.x *= (1.0 - 0.4 * min(prS, 1.0)) * (1.0 - 0.36 * min(mrT, 1.0)) * (1.0 + 0.1 * gl + 0.05 * prm) * (1.0 - 0.3 * kt) * (1.0 + 0.06 * kc);
  // The contrast: round the middle of the painting's own lightness.
  c.x = max(0.02, 0.53 + (c.x - 0.49) * uCon);
  vec3 col = rgbG(c) * (uDry * (1.0 - uOuter * smoothstep(0.1, 0.75, rp)));
  col = max(col + split * uDry, vec3(0.0));

  // ---- light: a jewel's colour, never white, and less of it where the picture is already light ----
  float emit = 0.2 * crest * (0.4 + 0.6 * B) + 0.1 * sheen * (0.3 + seam)
    + uSpring.x * 0.16 * (0.5 + 0.5 * rip) * seam
    + uHeart * pc.a * 0.35
    + uBreath * (0.22 * seam + 0.5 * pc.a) * exp(-sq(rp / 0.4)) * 0.55
    + uFake * exp(-sq((sp.y - uCentre.y) / 0.1) - sq((sp.x - uCentre.x) / 0.4));
  float lc = dot(col, LUMA);
  col += uJewelC * (emit / (1.0 + 1.6 * lc));

  // ---- the wet return, carried the part of a step its canvas is behind ----
  vec2 wv = fl * uVel + uCurl * vec2(-p.y, p.x) * exp(-rp * 1.2);
  vec3 wet = texture2D(tCanvas, 0.5 + (sp + 0.6 * d - wv * uResid) / ext).rgb;
  float wl = max(wet.r, max(wet.g, wet.b));
  // (Ink craft, while the wet is crisp: what is faint and wide is let go of and what is dense is kept and
  // a little more, so a trail the currents have drawn out is a thread and not a smudge. Place by place:
  // nothing is read beside it and nothing is fed back. It is gone as the wet opens to mist.)
  if (uCaus.z > 0.001) { float k = mix(1.0, 1.3 * smoothstep(0.015, 0.34, wl), uCaus.z); wet *= k; wl *= k; }
  wet += uJewelC * (uFrost * min(1.0, wl) * (0.05 + 0.3 * gn.r));
  // The chopped space: soft bands breathing across the wet (the plate is left alone).
  float chop = uChop.x * smoothstep(-0.5, 0.5, sin(sp.y * 7.0 + 2.5 * fl.x + uChop.y));
  // (The ring and the resonator: the wet stands in soft rings round the centre.)
  float wk = uWet * (1.0 - 0.4 * chop) * (1.0 + uRingK.x * sin(rp * 34.0 - uRingK.y));
  if (uWetMode < 0.5) {
    // DYE: the wet stains the liquid toward its own pigment, as bright as the liquid was there (so the
    // painting's texture shows through it), and lifts it only a little, and less where it is light.
    lc = dot(col, LUMA);
    // (Two inks laid over each other are a grey in the canvas: the pigment is read richer than it is kept.)
    vec3 pig = wet / max(wl, 1e-4);
    pig = max(mix(vec3(dot(pig, LUMA)), pig, 1.55), vec3(0.0));
    // (The Lab's Wet in the plate's hue: an ink of one hue over a plate of another is a third that nobody
    // chose, an orange over a green an olive. As far as the dial says, the wet stains in the colour that is
    // already there, only richer, and the ink's own hue is kept for where it is thick.)
    if (uWetHue > 0.001) {
      vec3 own = col / max(max(col.r, max(col.g, col.b)), 1e-3);
      own = max(mix(vec3(dot(own, LUMA)), own, 1.4), vec3(0.0));
      float kh = uWetHue * (1.0 - 0.45 * smoothstep(0.5, 1.2, wl));
      pig = mix(pig, own, kh); wet = mix(wet, own * wl, kh);
    }
    float cov = (1.0 - exp(-2.2 * wl)) * min(1.0, wk);
    col = mix(col, pig * ((lc + 0.035) / max(dot(pig, LUMA), 0.22)), 0.8 * cov);
    col += wet * (0.3 * wk / (1.0 + 2.0 * lc));
  } else if (uWetMode < 1.5) {
    vec3 w = min(wet * wk, vec3(1.0));
    col = col + w - min(col, vec3(1.0)) * w;
  } else col += wet * wk;
  gl_FragColor = vec4(max(col * uGain, vec3(0.0)), 1.0);
}`;

// ---- the sparks and the shards: small things over the picture, all in one draw ----
// iPos: where (the frame's own units), how big, how turned. iCol: its
// colour. iShp: which kind, and how far a petal has turned its edge to
// the eye. Kinds 0 to 2 are the old soft lights (a mote, a disc out of
// focus, a petal), which only add light. Kinds 3 to 5 are the SHARDS the
// hats throw in that mode (a droplet, a crescent, a lozenge): a jewel's
// colour with a bright core and a dark halo round it, so that each is
// seen on a light ground as well as on a dark one, and none is white.
const SPARK_V = `attribute vec4 iPos, iCol; attribute vec2 iShp; uniform vec2 uExt; varying vec2 vQ; varying vec3 vCol; varying float vKind;
void main(){
  vec2 q = position.xy, o = q;
  if (iShp.x > 1.5) { o = iShp.x > 4.5 ? vec2(q.x * 1.8, q.y * 0.8) : iShp.x > 2.5 ? q : vec2(q.x * 1.7, q.y * iShp.y); float c = cos(iPos.w), s = sin(iPos.w); o = vec2(o.x * c - o.y * s, o.x * s + o.y * c); }
  vQ = q; vCol = iCol.rgb; vKind = iShp.x;
  gl_Position = vec4((iPos.xy + o * iPos.z) / (0.5 * uExt), 0.0, 1.0);
}`;
const SPARK_F = `precision highp float; varying vec2 vQ; varying vec3 vCol; varying float vKind;
void main(){
  float r2 = dot(vQ, vQ), r = sqrt(r2), a;
  if (vKind > 2.5) {
    // A shard: its shape (1 inside), a core, and a halo of shade a little wider than it.
    float s, h;
    if (vKind < 3.5) { s = smoothstep(0.6, 0.48, r); h = smoothstep(1.0, 0.5, r); }
    else if (vKind < 4.5) { float r1 = length(vQ - vec2(0.24, 0.0)); s = smoothstep(0.7, 0.6, r) * smoothstep(0.5, 0.62, r1); h = smoothstep(1.0, 0.6, r) * smoothstep(0.3, 0.6, r1); }
    else { float l = abs(vQ.x) * 0.9 + abs(vQ.y) + 0.45 * r; s = smoothstep(0.78, 0.62, l); h = smoothstep(1.25, 0.66, l); }
    float core = 0.62 + 0.5 * exp(-r2 * 3.0);
    float k = length(vCol);
    gl_FragColor = vec4(vCol * (s * core), min(1.0, k * 1.6) * (0.5 * h + 0.45 * s));
    return;
  }
  if (vKind < 0.5) a = (exp(-r2 * 4.5) + 0.7 * exp(-r2 * 38.0)) * smoothstep(1.0, 0.7, r);
  else if (vKind < 1.5) a = 0.5 * smoothstep(1.0, 0.78, r) * (0.5 + 0.5 * smoothstep(0.35, 0.92, r));
  else a = 0.8 * smoothstep(1.0, 0.3, r);
  gl_FragColor = vec4(vCol * a, 0.0);
}`;

// The grain: soft dots (r), a fine noise (g) and a broad one (b), tiling.
function grainTexture() {
  const N = 256, CELL = 16, G = N / CELL, data = new Uint8Array(N * N * 4);
  let s = 7;
  const rnd = () => { s |= 0; s = s + 0x6D2B79F5 | 0; let t = Math.imul(s ^ s >>> 15, 1 | s); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
  const dots = new Float32Array(G * G * 4);
  for (let i = 0; i < G * G; i++) { dots[i * 4] = rnd(); dots[i * 4 + 1] = rnd(); dots[i * 4 + 2] = rnd() < 0.45 ? 1.6 + 3.2 * rnd() * rnd() : 0; dots[i * 4 + 3] = 0.35 + 0.65 * rnd(); }
  const lat = (n) => { const a = new Float32Array(n * n); for (let i = 0; i < n * n; i++) a[i] = rnd(); return a; };
  const fine = lat(64), broad = lat(16);
  const noise = (a, n, x, y) => {
    const fx = x * n / N, fy = y * n / N, ix = Math.floor(fx), iy = Math.floor(fy);
    let tx = fx - ix, ty = fy - iy; tx = tx * tx * (3 - 2 * tx); ty = ty * ty * (3 - 2 * ty);
    const at = (i, j) => a[((j + n) % n) * n + (i + n) % n];
    return (at(ix, iy) * (1 - tx) + at(ix + 1, iy) * tx) * (1 - ty) + (at(ix, iy + 1) * (1 - tx) + at(ix + 1, iy + 1) * tx) * ty;
  };
  for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) {
    const cx = Math.floor(x / CELL), cy = Math.floor(y / CELL);
    let r = 0;
    for (let j = -1; j <= 1; j++) for (let i = -1; i <= 1; i++) {
      const gx = cx + i, gy = cy + j, k = (((gy + G) % G) * G + (gx + G) % G) * 4, rad = dots[k + 2];
      if (!rad) continue;
      const dx = x - (gx + dots[k]) * CELL, dy = y - (gy + dots[k + 1]) * CELL, d2 = (dx * dx + dy * dy) / (rad * rad);
      if (d2 < 1) r = Math.max(r, dots[k + 3] * (1 - d2) * (1 - d2));
    }
    const o = (y * N + x) * 4;
    data[o] = Math.round(255 * r); data[o + 1] = Math.round(255 * (0.65 * noise(fine, 64, x, y) + 0.35 * noise(broad, 16, x, y))); data[o + 2] = Math.round(255 * noise(broad, 16, x, y)); data[o + 3] = 255;
  }
  const tex = new THREE.DataTexture(data, N, N, THREE.RGBAFormat, THREE.UnsignedByteType);
  tex.wrapS = tex.wrapT = THREE.RepeatWrapping;
  tex.minFilter = THREE.LinearMipmapLinearFilter; tex.magFilter = THREE.LinearFilter; tex.generateMipmaps = true;
  tex.needsUpdate = true;
  return tex;
}

// OKLab to linear light, into out[o..o+2].
function labRgb(L, a, b, out, o) {
  let l = L + 0.3963377774 * a + 0.2158037573 * b, m = L - 0.1055613458 * a - 0.0638541728 * b, s = L - 0.0894841775 * a - 1.2914855480 * b;
  l = l * l * l; m = m * m * m; s = s * s * s;
  out[o] = Math.max(0, 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s);
  out[o + 1] = Math.max(0, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s);
  out[o + 2] = Math.max(0, -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s);
}

export const ARCHETYPES = ['Stratified horizon', 'Tidal eddy', 'Braided currents', 'Layered veils', 'Oil on glass', 'Mineral agate', 'Cymatic pools', 'Combed ebru'];
const ARCH_ID = ['horizon', 'eddy', 'braid', 'veils', 'cells', 'agate', 'cymatic', 'ebru'];
// A visitor's own ink (OKLCH): a pigment, never a pale light. The hue is
// turned with the painting's; nothing of the heart's near-white is in it.
const VIS_HUE = [[0.72, 0.2, 125], [0.68, 0.19, 52], [0.66, 0.21, 22], [0.74, 0.15, 95], [0.55, 0.13, 265], [0.7, 0.16, 70]];
const DEPS = 8, FADE = 1.8, FADE_TRACK = 3.2;
// The bodies of heat: two heavy ones that are the bass's, two the lead's
// (whichever visitor is playing), two that the chords warm. And how long
// the paint is carried before it is let go (seconds).
const NB = 6, SPAN = 4;
const BODY_R = [0.3, 0.26, 0.2, 0.18, 0.23, 0.21];
const SPARKS = 240, SPARKS_LOW = 144, DROPS = 8;
// The figures the hats fall along: how many times across and how many up and down in two bars.
const FIG = [[1, 2], [2, 1], [3, 2], [2, 3], [1, 3], [3, 1]];
// A pitch's place across the frame: by fifths from the track's root, -1 to 1 (the root 0, a fifth 1/6, a fourth -1/6).
const fifths = semi => { const f = ((((Math.round(semi) % 12) + 12) % 12) * 7) % 12; return ((f + 6) % 12 - 6) / 6; };
// The Lab's resting values (where the engine gives none), its channels by
// their place, and each one's solo and mute by name (made once: nothing
// is put together in a frame).
const LAB0 = labDefaults();
// The desk's wandering dials, and the Lab's dials that follow them (the Lab's Wander follow says how
// far): each of the Lab's is multiplied by 1 + the sum of (the desk's dial, less the place it is taken
// to be level at) times a weight. A dial of the desk that is off (at 0) moves nothing. The two that are
// never off (the last number: Crunchier, Bass presence) are level wherever they have lately been (their
// own mean over some minutes), since a preset that keeps its bass bare would else have faint bodies for
// good. So the picture changes when the sound's character does, from track to track and inside one, and
// never by itself. (A dial that is on but low takes away less than a high one adds: a preset is not to
// dull the hats.)
const WF = [
  ['grain', [['feel_crunch', 0.5, 1.4, 1], ['x_warm_crunch', 0.4, 1.0], ['x_break_grit', 0.4, 0.5]], 'grain'],
  ['solarize', [['x_squelch', 0.4, 1.2]], 'oil'],
  ['curlAmt', [['x_squelch', 0.4, 0.6]], 'curl'],
  ['bodyLens', [['x_reese_move', 0.4, 1.0]], 'lens'],
  ['bodyVis', [['bass_presence', 0.7, 1.0, 1]], 'bodies'],
  ['hatChroma', [['x_kit', 0.4, 1.0]], 'prism'],
  ['contrast', [['x_chord_fm', 0.4, 0.25]], 'contrast'],
  ['wetDecay', [['x_gate', 0.2, -1.2]], 'trails'],
  ['hatShiver', [['x_space_chop', 0.3, 1.5]], 'shiver'],
  ['chroma', [['x_super', 0.4, 0.35]], 'colour'],
  ['fftDrive', [['x_fx_listen', 0.3, 1.0]], 'analyser'],
  ['kickRing', [['x_resonator', 0.4, 0.8]], 'ring'],
];
const CH_S = LAB_CHANNELS.map(k => k + '_s'), CH_M = LAB_CHANNELS.map(k => k + '_m');
const HAT_I = { prism: 0, mercury: 1, glass: 2, shards: 3, combo: 4, off: 5 }, FOLD_I = { mirror: 0, three: 3, six: 6 }, WET_I = { dye: 0, screen: 1, add: 2 }, KICK_I = { bodies: 0, ring: 1, both: 2 };
// The topologies that are not the fold, in the order a return goes on through them.
const TOPO_BASE = [0, 1, 2, 3, 5, 6];
// The Lab's dials a family of music may lean (presets.js, FAMILIES), each glided to.
const PF_KEYS = ['kickRing', 'kickPush', 'wetDecay', 'grain', 'hatWarp', 'hatGain', 'hatOpen', 'hatChroma', 'hatShiver', 'snarePunch', 'shoveAmt', 'curlAmt', 'contrast', 'chordColor', 'solarize', 'bodyLens', 'bodyVis', 'idleFlow'];
const PF_POSE = PF_KEYS.map(k => 'pf_' + k);
const NOTE_NAMES = ['A', 'A#', 'B', 'C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#'];

function create() {
  const u = v => ({ value: v }), v4s = n => Array.from({ length: n }, () => new THREE.Vector4()), v3s = n => Array.from({ length: n }, () => new THREE.Vector3());
  const crop = new THREE.Vector4(0.5, 0.5, 0.4, 0.7), centre = new THREE.Vector2(), jewelC = new THREE.Vector3(1, 0.7, 0.4);
  const blobU = v4s(NB), blobV = v4s(NB), origin = new THREE.Vector2();
  const waveU = v4s(3), vortU = v4s(2), vortK = [new THREE.Vector2(), new THREE.Vector2()], filU = new THREE.Vector4(), twistU = v4s(2);
  const shared = { tFieldA: u(null), tFieldB: u(null), uMix: u(0), uZoom: u(1), uCrop: u(crop), uCentre: u(centre), uVel: u(0), uCurl: u(0), uJewelC: u(jewelC), uTurn: u(0), uBlob: u(blobU), uBlobV: u(blobV), uOrigin: u(origin),
    uWave: u(waveU), uVort: u(vortU), uVortK: u(vortK), uFil: u(filU), uTwist: u(twistU) };
  const V = Object.assign({
    tPlateA: u(null), tPlateB: u(null), tGrain: u(null), uLod: u(0), uGain: u(1), uDry: u(1), uWet: u(1), uSat: u(1), uRelief: u(1), uSweep: u(0),
    uBreath: u(0), uFake: u(0), uFrost: u(0), uHeart: u(0), uResid: u(0), uStab: u(0), uGran: u(0.1), uDeepen: u(0), uOuter: u(0), uMove: u(1), uReese: u(0),
    uHeave: u(0), uLurch: u(0), uPhase: u(0), uSpan: u(SPAN), uBody: u(1), uWetMode: u(0), uCon: u(1.15), uSplit: u(0), uHueA: u(0), uFlowA: u(1), uKickK: u(0.05), uKR: u(new THREE.Vector4()), uKR2: u(new THREE.Vector2()), uKHue: u(1.15), uSnK: u(0.07), uWetHue: u(0), uClean: u(0),
    uDrop: u(v4s(DROPS)), uDropB: u(v4s(DROPS)), uBlobH: u(new Array(NB).fill(0)), uFine: u(new THREE.Vector3()), uIrid: u(new THREE.Vector2()), uRingK: u(new THREE.Vector2()),
    uHat: u(new THREE.Vector4(1, 1, 1, 0)), uGlass: u(new THREE.Vector4(0, 0, 26, 0)), uGlassN: u(new THREE.Vector4(1, 0, 0, 0.3)), uKal: u(new THREE.Vector4(3, 0, 1, 0)), uSplitA: u(new THREE.Vector4(0, 0, 1, 0)), uPerc: u(new THREE.Vector4()), uGP: u(new THREE.Vector4(0, 0, 1, 0)), uGQ: u(new THREE.Vector4(3, 0, 0, 0)), uSurf: u(new THREE.Vector4()), uCaus: u(new THREE.Vector3()), uWarpD: u(new THREE.Vector3()), uKalP: u(new THREE.Vector4(3, 0, 0, 0)),
    uMixD: u(new THREE.Vector4(1, 0, 0.6, 0)), uMoodM: u(new THREE.Vector4(1, 0, 0, 0)), uMoodL: u(new THREE.Vector2(1, 0)), uTide: u(new THREE.Vector4(0, 0, 0.15, 1)), uIris: u(new THREE.Vector4(0, 0, 0.1, 0)), uIrisR: u(new THREE.Vector3()), uIrisA: u(new THREE.Vector3()), uVoc: u(new Array(8).fill(0)), uVocK: u(new THREE.Vector3()), uVocP: u(new THREE.Vector4(8, 0.1, 1, 1)), uVocQ: u(new THREE.Vector4(0.13, 1.5, 0.22, 0.2)), uVocR: u(0), uSol: u(new THREE.Vector2()), uWob: u(new THREE.Vector2()),
    uBass: u(new THREE.Vector4()), uKick: u(v4s(3)), uSnare: u(v4s(3)), uWave2: u(new THREE.Vector4()), uWarp: u(v4s(3)), uWarpP: u(new THREE.Vector3()),
    uTone: u(v3s(5)), uSkank: u(new THREE.Vector3()), uOrgan: u(new THREE.Vector3()), uSpring: u(new THREE.Vector3()), uChop: u(new THREE.Vector3()), uOrganC: u(new THREE.Vector3(0.62, 0, 0)),
    uStabC: u(new THREE.Vector3(0.72, 0.08, 0.17)), uSkankC: u(new THREE.Vector3(0.66, 0, 0.2)),
    uLight: u(new THREE.Vector2(1, 0)),
  }, shared);
  const A = Object.assign({
    uAsp: u(ASP), uKeep: u(0.98), uDiff: u(0), uCoolK: u(0), uClear: u(1), uT: u(0), uPercSeed: u(0), uCarry: u(0.8), uTunnel: u(0), uPanV: u(new THREE.Vector2()), uFlowK: u(1), uKRw: u(new THREE.Vector4()),
    uDep: u(v4s(DEPS)), uDepD: u(Array.from({ length: DEPS }, () => new THREE.Vector4(1, 0, 1, 0))), uRing: u(v4s(3)), uVisP: u(v4s(6)), uCool: u(new THREE.Vector3(1, 1, 1)), uDepC: u(v3s(DEPS)), uVisC: u(v3s(6)), uVis: u([0, 0, 0, 0, 0, 0]),
  }, shared);
  const paint = { size: [640, 360], rate: 60, advect: { fragment: ADVECT, uniforms: A }, view: { fragment: VIEW, uniforms: V } };

  // What the plate is painted from (one object, filled in place).
  const B = {
    tPhrase: u(null), uClean: u(0), uTone: u(v3s(5)), uHarm: u(new THREE.Vector4(1, 1.2, 1.5, 1.8)), uN: u(new THREE.Vector4(1, 1, 2, 5)), uPh: u(new THREE.Vector4()),
    uBassK: u(new THREE.Vector4()), uDna: u(new THREE.Vector4()), uFocal: u(new THREE.Vector2(0.5, 0.47)), uDirI: u(new THREE.Vector2(1, 1)), uPx: u(new THREE.Vector2()), uCell: u(new THREE.Vector2(5, 3)),
    uArch: u(0), uAsym: u(0), uPass: u(0), uBal: u(0),
  };
  const DV = { tSrc: u(null), uPx: u(new THREE.Vector2()), uPass: u(0) };

  let ctx = null, renderer = null, sig = null, aspect = 1.6, canvas = null, big = false, low = false, half = false, seed = 1, first = true, reseed = true;
  let grain = null, phrase = null, phraseData = null, mBake = null, mDerive = null, quad = null, qs = null, cam = null;
  const plates = [null, null];
  let fadeLen = FADE, sweepTo = 0;
  let cur = 0, mixT = 0, fading = false, baked = false, external = null, arch = 0, moodI = 0, lightSpread = 0, bakes = 0, granBase = 0.1;
  // The track whose plate is up; and how many times it has been painted over again (a return, a chapter, Re-Bake).
  const id = { seed: -1, root: -1, mode: '', skel: '', chords: -1, shift: -1, genre: '' };
  let irisGap = 0, irisStep = 0, irisN = 0, tideY = 0, tideA = 0, tideW = 0.15, tideAt = 9; const irisR = [9, 9, 9], irisA = [0, 0, 0];
  let evolve = 0, evolveAsk = false, chapWas = -1, lastScore = null, lastShift = 0;
  // The five tones: as the plate was painted (tonesB), as the act of the track has carried them (tonesT), and as they are followed (tones).
  const tones = new Float32Array(15), tonesT = new Float32Array(15), tonesB = new Float32Array(15), tmp = new Float32Array(3), tonesAct = new Float32Array(15);
  // The track's three moods, and for the second and the third what carries the first one's colours to theirs:
  // [lightness by, lightness and, the colour plane turned and stretched by (re, im), and shifted by (x, y)].
  const acts = [0, 0, 0], actT = [new Float32Array([1, 0, 1, 0, 0, 0]), new Float32Array(6), new Float32Array(6)], moodNow = new Float32Array([1, 0, 1, 0, 0, 0]);
  let actF = 0, actTo = 0;
  const pose = { khere: 0, kgap: 1.2, gain: 1, dry: 1, wet: 1, sat: 1, relief: 1, sweep: 0, frost: 0, heart: 0, outer: 0, chop: 0, hold: 0, grav: 0, lean: 0, reese: 0, zoomA: 1, zoom: 1, stab: 0, skank: 0, skSide: 1, organ: 0, spring: 0, crouch: 0, cx: 0, cy: 0, hue: 0, vis0: 0, vis1: 0, vis2: 0, vis3: 0, vis4: 0, vis5: 0, diff: 0,
    mel: 0, lift: 0, ox: 0, oy: 0, heave: 0, melY: 0.1, turn: 1, body: 1, smear: 0,
    panX: 0, panY: 0, secZoom: 1, strainA: 0, hat: 0, irid: 0, ring: 0, tunnel: 0, hollow: 0, lim: 0, busy: 0.5,
    split: 0, sol: 0, wob: 0, kal: 0, flipS: 1, glass: 0, glassOpen: 0, glassPos: 0, act: 0, v1x: 0, v1y: 0, twist0: 0, twist1: 0, voice: 0, flowA: 0.03, growl: 0, swing: 0, hornIn: 0,
    halfK: 0, fakeK: 0, bd0: 0, bd1: 0, bd2: 0, arr: 0, rec: 0, gho: 0, rev: 1, styX: 0, styV: 0, teaseK: 0, mixo: 0, brkK: 0 };
  for (const w of WF) pose["wf_" + w[0]] = 1;
  for (const k of PF_KEYS) pose['pf_' + k] = 1;
  Object.assign(pose, { px_lift: 0, px_stab: 1, px_mist: 0, px_rings: 0, px_tunnel: 0, px_fold: 0, a1: 1, a2: 0, a3: 0, dn: 0, gpA: 0, surfE: 0, crisp: 0, vx0: 0, vy0: 0, vx1: 0, vy1: 0 });
  pose.wf_kal = 0;
  // The aux strips only: a send is there all the time, so its meter can be
  // believed. (Every other channel goes by the desk's own fader and cut,
  // fs.live.gate: a stab every four seconds was choked waiting on a meter.)
  const pres = { echo: 0.6, spring: 0, chamber: 0.3 };
  const picks = { kick: [null, null, null], snare: [null, null, null], hat: new Array(DROPS).fill(null) };
  // The bodies: where, how fast (in the liquid's own time), how big now, how warm.
  // (And beside that slow drift, in the music's own time: gx, gy, gw, gt the place its note asks it to,
  // how far it goes there and how quickly; nx, ny how far it has gone; jx, jy what the hits have shoved
  // it, and sx, sy that shove as it is seen; hue, the turn of its colour.)
  const bodies = Array.from({ length: NB }, () => ({ x: 0, y: 0, vx: 0, vy: 0, r: 0.2, heat: 0.5, tx: 0, ty: 0, tk: 0, gx: 0, gy: 0, gw: 0, gt: 0.1, nx: 0, ny: 0, jx: 0, jy: 0, sx: 0, sy: 0, hue: 0, hueTo: 0 }));
  // The section of the track the picture is in: where on the plate it looks, how near, its strain, its
  // hats' figure, which way its liquid runs (topo), and its bodies' homes (-0.5..0.5 of the frame each way).
  const sec = { i: -9, panX: 0, panY: 0, zoom: 1, rot: 0, strain: 0.03, strainA: 0, la: 1, lb: 2, p1: 0, p2: 0, topo: 0, fold: 0, glass: 0, gPh: 0 }, homes = new Float32Array(NB * 2);
  // The currents as they are now: three waves (angle, how many across, how fast) and two eddies (how wide,
  // how fast round, how fast outward), each glided to what the topology asks.
  const flowP = new Float32Array(15), flowTo = new Float32Array(15), flowOut = new Float32Array(2);
  let fs_skel = -1, foldNow = 0, unplate = false, barsT = 0;
  let resec = false, topoNow = 0, topoBump = 0, topoWas = -1, kalAng = 0, filT = 0, hatIdx = 0, glassT = 0, glassTo = 0;
  // How busy the bass is in each of its phrases (notes a bar, 0..1), and two drops for hats nobody scored.
  const phraseBusy = new Float32Array(16), airDrops = [{ x: 0, y: 0, age: 9, amp: 0, step: 0 }, { x: 0, y: 0, age: 9, amp: 0, step: 0 }], noteC = new Float32Array(3), shardC = new Float32Array(3);
  let bassStepWas = -2, bassSemiWas = 0, curBX = 0, curBY = -0.3, prevBX = 0, prevBY = -0.3, panWasX = 0, panWasY = 0, noteN = 0, airN = 0;
  let warpT = 0, phase = 0, circ = 1, seeded = false, secSeed = 0, fineT = 0, fineTo = 0;
  // The sparks.
  let sparkMesh = null, sparkScene = null, sparkGeo = null, sparkMat = null, sparkN = SPARKS, sparkNext = 0, sparkLive = 0;
  const sp = { x: new Float32Array(SPARKS), y: new Float32Array(SPARKS), vx: new Float32Array(SPARKS), vy: new Float32Array(SPARKS), age: new Float32Array(SPARKS), life: new Float32Array(SPARKS),
    size: new Float32Array(SPARKS), kind: new Float32Array(SPARKS), spin: new Float32Array(SPARKS), w: new Float32Array(SPARKS), cr: new Float32Array(SPARKS), cg: new Float32Array(SPARKS), cb: new Float32Array(SPARKS), ph: new Float32Array(SPARKS) };
  const iPos = new Float32Array(SPARKS * 4), iCol = new Float32Array(SPARKS * 4), iShp = new Float32Array(SPARKS * 2), sparkC = new Float32Array(15);
  let sprWas = 0, dropWas = 1e9, airAt = 9, melAt = 9, percAt = 9, rnd = 1;
  const rand = () => { rnd = (Math.imul(rnd, 1664525) + 1013904223) | 0; return (rnd >>> 0) / 4294967296; };
  const slots = Array.from({ length: DEPS }, () => ({ id: -1, x: 0, y: 0, r: 0.1, amt: 0, cr: 0, cg: 0, cb: 0, dx: 1, dy: 0, st: 1, cv: 0 }));
  let inkK = 1;
  const vis = [0, 0, 0, 0, 0, 0], rings = [[0, 0], [0, 0], [0, 0]];
  let hx = 0.89, hy = 0.5;
  let flowT = 0, driftT = 0, lightAz = 0, snapNow = true, realNow = 0, focalX = 0.5, focalY = 0.47, driftA = 0;
  // What the optics are asked for, what each channel of the Lab comes to (its fader, its solo, its mute),
  // and what the Lab's readout is told: three objects, made once and filled in place.
  const optics = { bloomAmt: 0.22, bloomKnee: 0.85 }, chG = new Float32Array(LAB_CHANNELS.length);
  const tel = { family: '', has: 0, sub: 0, low: 0, mid: 0, pres: 0, air: 0, cent: 0, note: '', conf: 0, bass: 0, kick: 0, snare: 0, hat: 0, stab: 0, skank: 0, organ: 0, mel: 0, horn: 0, siren: 0, sigh: 0, growl: 0,
    school: '', mood: '', act: 0, section: 0, topo: 'drift', hatMode: 'combo', kaleido: 0, bakes: 0, cuts: 0, follow: '' };

  const hh = (n, k) => { const x = Math.sin((seed % 9973) * 0.731 + n * 127.1 + k * 311.7) * 43758.5453; return x - Math.floor(x); };
  // (2027-01-02: the stylus as the tune moves it, the hand drums' dimples, the tide through a fakeout, the tease's ink.)
  let styTo = 0, styWas = 0, percAge = 9, percX = 0, percY = 0, percWas = 0, percStep = -1, tideYb = 0, snapWas = 0; const teaseC = new Float32Array(3);
  let kickAll = 0, telN = 0, palPick = -1, palWidth = 1, palWas = '', palT = 0, schoolPick = -1;
  const labNow = labDefaults(), wfBase = {};
  // (What the plate's colours were last painted by: the Lab's palette, its counter colour, its seams.)
  const palKey = () => palPick + ' ' + palWidth.toFixed(2) + ' ' + B.uClean.value.toFixed(2) + ' ' + schoolPick;
  const fol = (k, to, tau) => { pose[k] = snapNow ? to : pose[k] + (to - pose[k]) * (1 - Math.exp(-realNow / tau)); return pose[k]; };

  function target(w, h, float) {
    const t = new THREE.WebGLRenderTarget(w, h, { type: float && half ? THREE.HalfFloatType : THREE.UnsignedByteType, format: THREE.RGBAFormat, depthBuffer: false, stencilBuffer: false, minFilter: float ? THREE.LinearMipmapLinearFilter : THREE.LinearFilter, magFilter: THREE.LinearFilter, generateMipmaps: !!float });
    t.texture.wrapS = t.texture.wrapT = THREE.RepeatWrapping;
    return t;
  }
  // (The plate is seen magnified: on the top tier it is painted half as large again each way, so that it is
  // crisp at a desktop's pixels. The field stays small: nothing in it is fine.)
  const plateSize = () => low ? [768, 432, 384, 216] : big ? [1536, 864, 512, 288] : [1024, 576, 512, 288];
  function makePlates() {
    const [w, h, fw, fh] = plateSize();
    for (let i = 0; i < 2; i++) {
      if (plates[i]) { plates[i].color.dispose(); plates[i].field.dispose(); }
      plates[i] = { color: target(w, h, true), field: target(fw, fh, false) };
    }
  }
  function bind() {
    const a = plates[cur], b = plates[1 - cur];
    V.tPlateA.value = a.color.texture; V.tPlateB.value = b.color.texture;
    shared.tFieldA.value = a.field.texture; shared.tFieldB.value = b.field.texture;
    shared.uMix.value = fading ? smooth(mixT) : 0;
  }
  function draw(mat, rt) { quad.material = mat; renderer.setRenderTarget(rt); renderer.render(qs, cam); }
  // Two small draws: the colour, and the field.
  function bakeInto(i) {
    const p = plates[i];
    if (external) {
      DV.tSrc.value = external; DV.uPass.value = 0; draw(mDerive, p.color);
      DV.tSrc.value = p.color.texture; DV.uPx.value.set(1 / p.field.width, 1 / p.field.height); DV.uPass.value = 1; draw(mDerive, p.field);
    } else {
      B.uPx.value.set(2 / p.field.width, 2 / p.field.height);
      B.uPass.value = 0; draw(mBake, p.color);
      B.uPass.value = 1; draw(mBake, p.field);
    }
    renderer.setRenderTarget(null);
    bakes++;
  }

  // A mood's five tones as this track has them (OKLab, into out): the
  // root turns the hue by the circle of fifths; the mode sets the contrast.
  function moodTones(mi, sc, out) {
    const m = MOODS[mi], turn = ((((sc.root || 0) * 7) % 12 + 12) % 12 / 11 - 0.5) * 36, mode = sc.mode || '', major = mode === 'ionian' || mode === 'mixolydian';
    for (let i = 0; i < 5; i++) {
      let [L2, C, H] = m[i + 1];
      // (The Lab's Counter colour: how rich the tones far round the wheel from the wash are. 1 is the mood as it
      // was mixed; at 0 the plate is one colour and its neutrals. Their hue is never moved: a complement
      // pulled halfway to the wash is a third hue that belongs to neither.)
      { const d = Math.abs(((H - m[2][2] + 540) % 360) - 180), far = c01((d - 40) / 70); C *= 1 + (palWidth - 1) * far * far * (3 - 2 * far); }
      H += turn; C *= i === 3 ? 1.15 : 1.5;
      if (mode === 'phrygian') { if (i === 0 || i === 4) L2 -= 0.025; if (i === 3) C *= 1.18; }
      else if (major) { if (i === 1 || i === 2) L2 += 0.04; if (i === 1) H += (80 - H) * 0.12; }
      else if (mode === 'aeolian') { if (i !== 3) L2 -= 0.02; if (i === 1 || i === 2) H += (265 - H) * 0.08; }
      const a = H * Math.PI / 180;
      out[i * 3] = L2; out[i * 3 + 1] = C * Math.cos(a); out[i * 3 + 2] = C * Math.sin(a);
    }
  }
  // What carries the tones `from` to the tones `to` as nearly as a turn, a
  // stretch and a shift of the colour plane can (and a stretch and a shift
  // of the lightness): the two washes count the most. Into out[0..5].
  const FITW = [0.6, 1.5, 1.5, 0.8, 0.5];
  function fitMood(from, to, out) {
    let w = 0, ma = 0, mb = 0, na = 0, nb = 0, ml = 0, nl = 0;
    for (let i = 0; i < 5; i++) { const k = FITW[i]; w += k; ml += k * from[i * 3]; nl += k * to[i * 3]; ma += k * from[i * 3 + 1]; mb += k * from[i * 3 + 2]; na += k * to[i * 3 + 1]; nb += k * to[i * 3 + 2]; }
    ml /= w; nl /= w; ma /= w; mb /= w; na /= w; nb /= w;
    let re = 0, im = 0, den = 1e-6, lv = 1e-6, lc = 0;
    for (let i = 0; i < 5; i++) {
      const k = FITW[i], x = from[i * 3 + 1] - ma, y = from[i * 3 + 2] - mb, X = to[i * 3 + 1] - na, Y = to[i * 3 + 2] - nb, dl = from[i * 3] - ml;
      re += k * (X * x + Y * y); im += k * (Y * x - X * y); den += k * (x * x + y * y);
      lv += k * dl * dl; lc += k * dl * (to[i * 3] - nl);
    }
    re /= den; im /= den;
    // (Never far from a plain turn: a stretch of more than two thirds either way would flatten or burn the plate.)
    const mag = Math.hypot(re, im), want = Math.max(0.62, Math.min(1.6, mag)), k = mag > 1e-4 ? want / mag : 1;
    re = mag > 1e-4 ? re * k : 1; im *= k;
    const ls = Math.max(0.75, Math.min(1.3, lc / lv));
    out[0] = ls; out[1] = nl - ls * ml; out[2] = re; out[3] = im; out[4] = na - (re * ma - im * mb); out[5] = nb - (im * ma + re * mb);
  }

  // ---- the track's fingerprint: its own material, into the plate's uniforms ----
  // (ev: how many times this track has been painted over again. Its mood,
  // its bass line and its chord stay; where the waves stand, where the eye
  // is, the balance of the washes and sometimes the school are new.)
  const pitch = new Float32Array(32), sounding = new Float32Array(32), tmp32 = new Float32Array(32);
  const blur = a => { for (let n = 0; n < 9; n++) { for (let i = 0; i < 32; i++) tmp32[i] = 0.25 * a[(i + 31) % 32] + 0.5 * a[i] + 0.25 * a[(i + 1) % 32]; a.set(tmp32); } };
  const count = pat => { let n = 0, bars = 0; if (pat) for (const b of pat) { bars++; if (b) n += b.length; } return bars ? n / bars : 0; };
  function fingerprint(score, fs, shift, ev) {
    const sc = score || {}, D = fs ? fs.dna : { deep: 0.65, crunch: 0.5, synth: 0.3, acid: 0, reese: 0, sparse: 0.65 };
    const genre = sig && sig.world || '', P = sc.pat || {}, h = (n) => hh(n + shift * 31, 40), he = (n) => hh(n + shift * 31 + ev * 53, 40);
    // The bass line, as a contour round its loop: how high, and whether a note sounds.
    const ph = P.bass && P.bass[0] && P.bass[0].length ? P.bass[0] : null;
    let lo = 1e9, hi = -1e9, notes = 0, slides = 0, rest = 0.3;
    if (ph) {
      const total = ph.length * 16;
      for (const bar of ph) for (const n of bar || []) { if (n[1] < lo) lo = n[1]; if (n[1] > hi) hi = n[1]; notes++; if (n[4]) slides++; }
      let on = 0;
      for (let i = 0; i < 32; i++) {
        const st = (i + 0.5) / 32 * total;
        let best = null, bestD = 1e9;
        for (let b = 0; b < ph.length; b++) for (const n of ph[b] || []) { let d = st - (b * 16 + n[0]); if (d < 0) d += total; if (d < bestD) { bestD = d; best = n; } }
        pitch[i] = best && hi > lo ? (best[1] - lo) / (hi - lo) : 0.5;
        sounding[i] = best && bestD < (best[2] || 1) ? 1 : 0; on += sounding[i];
      }
      rest = 1 - on / 32;
    } else { for (let i = 0; i < 32; i++) { pitch[i] = 0.5 + 0.3 * Math.sin(i / 32 * TAU + h(1) * TAU); sounding[i] = 1; } lo = 0; hi = 7; notes = 4; }
    blur(pitch); blur(sounding);
    const chords = sc.chords && sc.chords.length ? sc.chords : [[0, 3, 7, 10]], cb = sc.chord_bars && sc.chord_bars.length ? sc.chord_bars : [0];
    for (let i = 0; i < 32; i++) {
      const ch = chords[cb[Math.floor(i / 32 * cb.length)] % chords.length] || chords[0];
      phraseData[i * 4] = Math.round(255 * c01(pitch[i])); phraseData[i * 4 + 1] = Math.round(255 * c01(sounding[i]));
      phraseData[i * 4 + 2] = Math.round(255 * ((((ch[0] || 0) % 12) + 12) % 12) / 11); phraseData[i * 4 + 3] = 255;
    }
    phrase.needsUpdate = true;
    phraseBusy.fill(0.5);
    if (P.bass) for (let k = 0; k < Math.min(16, P.bass.length); k++) { const q = P.bass[k]; let nn = 0; if (q) for (const bar of q) nn += bar ? bar.length : 0; phraseBusy[k] = c01(nn / Math.max(1, q ? q.length : 1) / 8); }
    const bars = ph ? ph.length : 1, dens = c01(notes / bars / 8), drums = c01((count(P.kick) + count(P.snare) + count(P.hat)) / 20);
    const chordy = c01((count(P.stab) + count(P.skank) + count(P.organ)) / 8);
    const sparse = c01(D.sparse), busy = c01(0.5 * (1 - sparse) + 0.45 * dens + 0.25 * drums);
    B.uBassK.value.set(dens, rest, c01(notes ? slides / notes * 2.5 : 0), c01((hi - lo) / 12));
    // The chord: its intervals as ratios, and as the counts of the waves.
    const ch = chords[cb[0] % chords.length] || chords[0], iv = k => ch[k] === undefined ? [0, 4, 7, 11][k] : ch[k];
    const ratio = k => Math.pow(2, ((iv(k) % 12) + 12) % 12 / 12);
    B.uHarm.value.set(ratio(0), ratio(1), ratio(2), ratio(3));
    B.uN.value.set(1 + (busy > 0.5 ? 1 : 0) + (busy > 0.72 && iv(1) % 2 === 0 ? 1 : 0), 1 + (Math.abs(iv(2)) % 2) + (dens > 0.6 ? 1 : 0), 2 + chords.length % 3, 4 + Math.abs(iv(3)) % 4);
    B.uPh.value.set(TAU * ((ratio(1) * 7.31 + he(2)) % 1), TAU * ((ratio(2) * 5.17 + he(3)) % 1), TAU * ((ratio(3) * 3.71 + he(4)) % 1), TAU * (((sc.root || 0) / 12 + he(5)) % 1));
    // The school it is painted in: the skeleton, the tempo and the genre lean, the seed decides.
    // (Painted over again, every other time it is another school.)
    const bpm = sc.bpm || 120, sk = sc.skeleton || '', major = sc.mode === 'ionian' || sc.mode === 'mixolydian';
    // (Eight of them: the four of waves, and four that are each another medium. What the music is
    // leans the choice a little; the family of the preset (presets.js, FAMILIES) leans it more; and the
    // seed decides, so that no kind of music is ever one school only.)
    const score8 = [
      (sk === 'onedrop' ? 0.9 : 0) + (bpm < 100 ? 0.5 : 0) + 0.6 * sparse,
      (sk === 'steppers' ? 0.5 : 0) + 0.4 * c01(D.deep) + 0.5 * c01(D.reese),
      (sk === 'rockers' ? 0.9 : 0) + (bpm > 140 ? 0.7 : 0) + 0.5 * drums,
      0.8 * chordy + (major ? 0.3 : 0) + (chords.length > 2 ? 0.3 : 0),
      0.9 * c01(Math.max(D.acid, 0.8 * D.reese)) + 0.5 * rest + 0.3 * drums,
      0.6 * c01(D.deep) + 0.5 * sparse + 0.4 * c01(D.crunch),
      0.7 * chordy + (major || sc.mode === 'phrygian' ? 0.4 : 0) + (chords.length > 2 ? 0.3 : 0) + 0.3 * sparse,
      (sk === 'rockers' ? 0.6 : sk === 'onedrop' ? 0.3 : 0) + 0.5 * dens + (bpm > 150 ? 0.4 : 0),
    ];
    const fam = sig && sig.family || null;
    if (fam && fam.schools) for (let i = 0; i < fam.schools.length; i++) score8[fam.schools[i]] += 1.5 - 0.35 * i;
    const hs = n => hh(n + shift * 31 + (ev >> 1) * 71, 40);
    arch = 0; let best = -1;
    for (let i = 0; i < 8; i++) { const v = score8[i] + 1.5 * hs(10 + i); if (v > best) { best = v; arch = i; } }
    // (The Lab's School: one held by hand.)
    if (schoolPick >= 0 && schoolPick < 8) arch = schoolPick;
    B.uArch.value = arch;
    // (The oil's pools: few and wide where the bass leaves room, many where the track is busy.)
    { const n = busy > 0.7 ? 3 : busy > 0.45 ? 2 : rest > 0.45 ? 0 : 1; B.uCell.value.set([4, 5, 6, 7][n], [2, 3, 3, 4][n]); }
    focalX = 0.5 + (he(6) - 0.5) * 0.24; focalY = 0.47 + (he(7) - 0.5) * 0.14;
    B.uFocal.value.set(focalX, focalY);
    B.uDirI.value.set(1, he(8) < 0.5 ? 1 : -1);
    B.uAsym.value = he(9); B.uBal.value = (he(14) - 0.5) * 0.7;
    if (!ev) driftA = h(15) * TAU;
    const fog = sig && sig.fog !== undefined ? sig.fog : 0.5, grainK = sig && sig.grain !== undefined ? sig.grain : 0.3;
    B.uDna.value.set(-0.3 + 0.32 * c01(D.deep) + 0.2 * fog + 0.25 * rest, 0.4 + 0.8 * c01(D.crunch) + 0.6 * grainK, 0.25 + 0.5 * c01(Math.max(D.synth, D.acid, D.reese)), c01(sparse * 1.1 - 0.25 * dens));
    granBase = 0.06 + 0.1 * c01(D.crunch) + 0.08 * grainK;
    lightSpread = (iv(3) - iv(1)) / 12;
    // The five tones: the genre leans the mood and the seed deals it. And
    // the track's other two moods, for its second and third acts: two
    // more of the genre's (or of any), neither the first.
    const L = LEAN[genre] || null, r = h(20), pool = L && h(21) < 0.75 ? L.moods : null, n = pool ? pool.length : MOODS.length;
    const k0 = Math.floor(r * n) % n, pickM = k => pool ? pool[k % n] : k % n;
    // (The Lab's Palette: a mood chosen by hand for the first act, or the music's own.)
    moodI = palPick >= 0 && palPick < MOODS.length ? palPick : pickM(k0);
    acts[0] = moodI; acts[1] = pickM(k0 + 1 + Math.floor(h(22) * (n - 1)) % Math.max(1, n - 1)); acts[2] = pickM(k0 + 1 + (Math.floor(h(22) * (n - 1)) + 1 + Math.floor(h(23) * (n - 2))) % Math.max(1, n - 1));
    moodTones(moodI, sc, tonesB);
    for (let i = 0; i < 5; i++) B.uTone.value[i].set(tonesB[i * 3], tonesB[i * 3 + 1], tonesB[i * 3 + 2]);
    for (let a = 1; a < 3; a++) { moodTones(acts[a], sc, tonesAct); fitMood(tonesB, tonesAct, actT[a]); }
  }

  // Is the track the one whose plate is up? (Never the revision: Build Now
  // and a bent tempo leave the painting alone.)
  function sameTrack(sc, shift) {
    const g = sig && sig.world || '';
    return sc.seed === id.seed && sc.root === id.root && sc.mode === id.mode && sc.skeleton === id.skel && (sc.chords ? sc.chords.length : 0) === id.chords && shift === id.shift && g === id.genre;
  }
  function paintTrack(sc, fs, shift, snap, ev, same) {
    id.seed = sc.seed; id.root = sc.root; id.mode = sc.mode; id.skel = sc.skeleton; id.chords = sc.chords ? sc.chords.length : 0; id.shift = shift; id.genre = sig && sig.world || '';
    seed = sc.seed || 1; external = null; evolve = ev || 0; lastScore = sc; lastShift = shift; palWas = palKey();
    if (!evolve) { chapWas = -1; topoBump = 0; }
    fingerprint(sc, fs, shift, evolve);
    if (snap || !baked) { bakeInto(cur); fading = false; mixT = 0; }
    else { bakeInto(1 - cur); fading = true; mixT = 0; fadeLen = ev || same ? FADE : FADE_TRACK; sweepTo = ev || same ? 0 : 1; }
    baked = true; bind();
  }

  function init(c) {
    ctx = c; renderer = c.renderer; aspect = c.aspect || 1.6; seed = c.seed || 1; sig = c.signature || {};
    const gl = renderer.getContext();
    half = !!(gl.getExtension('EXT_color_buffer_float') || gl.getExtension('EXT_color_buffer_half_float'));
    low = !!(c.tier && c.tier.name === 'LOW'); big = !!(c.tier && c.tier.name === 'HIGH');
    grain = grainTexture(); V.tGrain.value = grain;
    phraseData = new Uint8Array(32 * 4);
    phrase = new THREE.DataTexture(phraseData, 32, 1, THREE.RGBAFormat, THREE.UnsignedByteType);
    phrase.wrapS = THREE.RepeatWrapping; phrase.minFilter = phrase.magFilter = THREE.LinearFilter;
    B.tPhrase.value = phrase;
    const mat = (frag, un) => new THREE.ShaderMaterial({ vertexShader: VERT, fragmentShader: frag, uniforms: un, depthTest: false, depthWrite: false });
    mBake = mat(BAKE, B); mDerive = mat(DERIVE, DV);
    const tri = new THREE.BufferGeometry();
    tri.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), 3));
    tri.setAttribute('uv', new THREE.BufferAttribute(new Float32Array([0, 0, 2, 0, 0, 2]), 2));
    quad = new THREE.Mesh(tri, mBake); quad.frustumCulled = false;
    qs = new THREE.Scene(); qs.add(quad);
    cam = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
    makePlates();
    size();
    // The sparks and the shards: one square drawn as many times as there
    // are of them. (What a soft light gives is added; a shard also takes a
    // little of what is under its halo away: see SPARK_F.)
    sparkN = low ? SPARKS_LOW : SPARKS;
    sparkGeo = new THREE.InstancedBufferGeometry();
    sparkGeo.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, -1, 0, 1, 1, 0, -1, 1, 0]), 3));
    for (const [name, arr, n] of [['iPos', iPos, 4], ['iCol', iCol, 4], ['iShp', iShp, 2]]) { const a = new THREE.InstancedBufferAttribute(arr, n); a.setUsage(THREE.DynamicDrawUsage); sparkGeo.setAttribute(name, a); }
    sparkGeo.instanceCount = 0;
    sparkMat = new THREE.ShaderMaterial({ vertexShader: SPARK_V, fragmentShader: SPARK_F, uniforms: { uExt: u(new THREE.Vector2(ASP, 1)) }, depthTest: false, depthWrite: false, transparent: true, blending: THREE.CustomBlending, blendEquation: THREE.AddEquation, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor });
    sparkMesh = new THREE.Mesh(sparkGeo, sparkMat); sparkMesh.frustumCulled = false;
    sparkScene = new THREE.Scene(); sparkScene.add(sparkMesh);
    // (Compiled now, on the black frame, and not on the first hat.)
    try { renderer.compile(sparkScene, cam); } catch (e) {}
    // A plate now, on the black frame (and both painters compiled there):
    // the track's own if the score is here already.
    const sc = c.getScore && c.getScore();
    DV.tSrc.value = grain; draw(mDerive, plates[1].field);
    // (With the Lab's palette as it stands: painted with the values the first frame will read, and not
    // with none and then again a third of a second later, which was a second painting and a fade at
    // every opening once the Lab's resting values were not the painter's own.)
    { const L0 = c.knobs && c.knobs.lab || LAB0;
      palPick = L0.palette === 'auto' || L0.palette === undefined ? -1 : +L0.palette; palWidth = L0.counterColour === undefined ? 1 : L0.counterColour;
      schoolPick = L0.plateSchool === 'auto' || L0.plateSchool === undefined ? -1 : ARCH_ID.indexOf(L0.plateSchool);
      B.uClean.value = V.uClean.value = L0.cleanMix === undefined ? 0 : L0.cleanMix; }
    paintTrack(sc || { seed, root: 0, mode: '', skeleton: '', chords: [] }, null, c.knobs && c.knobs.shift || 0, true, 0);
    tonesT.set(tonesB); tones.set(tonesB);
    if (!sc) id.seed = -1;
  }
  function size() { const s = low ? [448, 252] : [640, 360]; paint.size = aspect < 1 ? [s[1], s[0]] : s; }
  function attach(c) { canvas = c; }
  function applySignature(s) { sig = s || {}; }
  function resize(w, h) {
    aspect = w / h; size();
    if (canvas && (canvas.width !== paint.size[0] || canvas.height !== paint.size[1])) canvas.resize(paint.size[0], paint.size[1]);
  }
  // A change of quality as it stands: the plates are painted again at
  // their new size (the same picture, from the same numbers), and the wet
  // keeps what is on it.
  function quality(T, cv) {
    const was = low, wasBig = big;
    low = !!(T && T.name === 'LOW'); big = !!(T && T.name === 'HIGH');
    if (was === low && wasBig === big) return;
    sparkN = low ? SPARKS_LOW : SPARKS;
    size();
    if (cv) cv.resize(paint.size[0], paint.size[1]);
    const [w, h, fw, fh] = plateSize();
    for (const p of plates) { p.color.setSize(w, h); p.field.setSize(fw, fh); }
    fading = false; mixT = 0; bakeInto(cur); bind();
  }
  // A context that came back: nothing is in the plates. (A fade in flight
  // ends on the new one.)
  function lost() { if (fading) { cur = 1 - cur; fading = false; mixT = 0; } bakeInto(cur); bind(); reseed = true; }
  // Approach B's way in: any picture as the plate, its field found from it.
  function setPlateTexture(tex) {
    if (!tex) { if (external) unplate = true; external = null; id.seed = -1; return; }
    external = tex;
    bakeInto(1 - cur); fading = true; mixT = 0; fadeLen = FADE; sweepTo = 0; bind();
  }
  // The same track painted over again (the Lab's Re-Bake): at the next frame.
  function rebake() { evolveAsk = true; }
  // A finger (or the mouse, held) drawn across the picture: x, y in the frame's own units (0 its middle),
  // dx, dy how far it has just moved. It turns the liquid round where it is, the way it is going round
  // the frame's middle, and leaves a little ink. (The turn is the siren's, which it borrows while the
  // siren is silent; nothing is made, and untouched it costs nothing.)
  const touch = { x: 0, y: 0, amt: 0, dir: 1, ink: 0 };
  function stir(x, y, dx, dy) {
    const sp2 = Math.min(1, Math.hypot(dx, dy) / 0.04);
    touch.x = x * 2 * hx; touch.y = y * 2 * hy; touch.amt = Math.min(1.2, touch.amt + 0.5 * sp2); touch.ink += 0.5 * sp2;
    const cr2 = x * dy - y * dx; if (Math.abs(cr2) > 1e-5) touch.dir = cr2 > 0 ? 1 : -1;
  }

  function pick(fs, voice, out, maxAge) {
    for (let i = 0; i < out.length; i++) out[i] = null;
    const E = fs.events;
    for (let i = 0; i < E.length; i++) {
      const e = E[i];
      if (!e.live || e.voice !== voice || e.v < 0.02 || e.age > maxAge || e.age < 0) continue;
      for (let j = 0; j < out.length; j++) if (!out[j] || e.age < out[j].age) { for (let k = out.length - 1; k > j; k--) out[k] = out[k - 1]; out[j] = e; break; }
    }
  }
  // Something laid into the wet: kept until the canvas's next step takes it.
  // (ang, st, cv: a brushstroke's way, how far it is drawn out (negative: a quill's, tapered) and how bent;
  // left out, a dot. The Lab's Ink craft says how much of a stroke it is.)
  function deposit(key, x, y, r, amt, cr, cg, cb, ang, st, cv) {
    if (!(amt > 1e-5)) return;
    let s = null;
    for (let i = 0; i < DEPS; i++) if (slots[i].amt > 0 && slots[i].id === key) { s = slots[i]; break; }
    if (!s) for (let i = 0; i < DEPS; i++) if (slots[i].amt <= 0) { s = slots[i]; s.amt = 0; break; }
    if (!s) return;
    s.id = key; s.x = x; s.y = y; s.r = r; s.amt += amt; s.cr = cr; s.cg = cg; s.cb = cb;
    if (st === undefined || inkK <= 0) { s.dx = 1; s.dy = 0; s.st = 1; s.cv = 0; }
    else { const k = Math.min(1, inkK), m = 1 + (Math.abs(st) - 1) * k; s.dx = Math.cos(ang); s.dy = Math.sin(ang); s.st = st < 0 && k > 0.3 ? -m : m; s.cv = cv * k; }
  }
  // Where a backbeat lands: one side of the centre, then the other.
  const side = step => Math.floor(step / 8) % 2 ? 1 : -1;
  const hitX = (step, cx, ex) => cx + side(step) * (0.3 + 0.1 * hh(Math.floor(step / 16), 11)) * Math.min(1, ex / 1.4);
  const hitY = (step, cy) => cy - 0.1 + 0.26 * hh(Math.floor(step / 8), 12);

  // The bodies, where the track's seed puts them.
  function seedBodies() {
    for (let i = 0; i < NB; i++) {
      const b = bodies[i];
      b.x = (hh(i, 50) - 0.5) * 1.5 * hx; b.y = (i < 2 ? -0.45 + 0.3 * hh(i, 51) : (hh(i, 51) - 0.5) * 1.5) * hy;
      b.vx = b.vy = 0; b.heat = i < 2 ? 0.35 : hh(i, 52); b.r = BODY_R[i];
      b.nx = b.ny = b.jx = b.jy = b.sx = b.sy = b.hue = 0;
    }
    rnd = (seed | 0) || 1; seeded = true;
  }
  // A body is drawn toward a place, as hard as k.
  const steer = (i, x, y, k) => { const b = bodies[i]; if (k > b.tk) { b.tx = x; b.ty = y; b.tk = k; } };
  // A body is asked to a place by its note (w of the way, in tau seconds), and shoved by a hit.
  const call = (i, x, y, w, tau, hue) => { const b = bodies[i]; b.gx = x; b.gy = y; b.gw = w > 1 ? 1 : w; b.gt = tau; b.hueTo = hue; };
  let shoveK = 1;
  const shove = (i, jx, jy) => { const b = bodies[i]; b.jx += jx * shoveK; b.jy += jy * shoveK; };
  // A new section of the track: the seed and the block's number decide all of it.
  // (kal: how much the track leans to the folded topology: acid, a synth, a loud block.)
  function newSection(i, dyn, kal) {
    // (The same section dealt again, for a plate painted over: its topology stays.)
    const was = sec.i < -1 ? -1 : sec.topo, again = resec && sec.i === i && secSeed === seed;
    sec.i = i; resec = false;
    // (How far it may go: anywhere on a plate that closes on itself
    // smoothly, which every school's does (the eddy's corners are calm
    // washes now); a picture from outside has an edge, and is not crossed.)
    const far = i > 0 ? (external ? 0 : 1) : 0;
    sec.panX = far * (hh(i, 80) - 0.5) * 0.5; sec.panY = far * (hh(i, 81) - 0.5) * 0.34;
    sec.zoom = external ? 1 + 0.3 * hh(i, 90) + 0.1 * Math.max(0, dyn - 0.8) : 1 + 0.16 * (hh(i, 90) - 0.35) + 0.15 * (dyn - 0.8);
    sec.rot = [-1, 0, 1, 0][Math.floor(hh(i, 82) * 4) % 4] * 0.04;
    sec.strain = 0.025 + 0.03 * hh(i, 83); sec.strainA = hh(i, 84) * Math.PI;
    const f = FIG[Math.floor(hh(i, 85) * FIG.length) % FIG.length];
    sec.la = f[0]; sec.lb = f[1]; sec.p1 = TAU * hh(i, 86); sec.p2 = TAU * hh(i, 87);
    for (let j = 0; j < NB; j++) { homes[j * 2] = hh(i * NB + j, 88) - 0.5; homes[j * 2 + 1] = hh(i * NB + j, 89) - 0.5; }
    // Which way the liquid runs here: one of the five, never the one before it.
    // (Seven since 2027-01-02: the thermal columns and the spiral shear are dealt as the first four are.)
    const kw = 0.3 + 1.1 * c01(kal) + (dyn > 0.9 ? 0.6 : 0), tot = 6 + kw;
    let r = hh(i, 91) * tot, t = r < 6 ? TOPO_BASE[Math.floor(r)] : 4;
    if (t === was) { const all = kw > 0.8 ? 7 : 6, j = (Math.max(0, TOPO_BASE.indexOf(t)) + 1 + Math.floor(hh(i, 92) * 4)) % all; t = j < 6 ? TOPO_BASE[j] : 4; }
    if (!again) { sec.topo = t; topoBump = 0; }
    // (What its fold is, when there is one: a rosette of three or six where the track leans to the fold or the block is loud; a mirror otherwise, and now and then a rosette all the same.)
    // (And, in about one section in three, a piece of glass: a band for the families that dance, a magnifier for the ones that float, either for the rest.)
    { const fam = sig && sig.family ? sig.family.id : '', h = hh(i, 95), band = fam === 'house' || fam === 'techno' || fam === 'psy' || fam === 'jungle' ? 0.8 : fam === 'ambient' || fam === 'downtempo' || fam === 'deep' ? 0.2 : 0.5;
      sec.glass = i > 0 && h < 0.34 ? (hh(i, 96) < band ? 1 : 2) : 0; sec.gPh = TAU * hh(i, 97); }
    { const h = hh(i, 93); sec.fold = kal > 0.35 || dyn > 0.9 ? (h < 0.55 ? 3 : 6) : h < 0.3 ? 3 : 0; }
    // (The riddim's skeleton leans where the bodies live: a one drop's sit low, steppers' spread wide, rockers' lie along a slant.)
    if (fs_skel === 0) for (let j = 0; j < NB; j++) homes[j * 2 + 1] -= 0.12;
    else if (fs_skel === 2) for (let j = 0; j < NB; j++) homes[j * 2] *= 1.2;
    else if (fs_skel === 1) for (let j = 0; j < NB; j++) homes[j * 2 + 1] += 0.35 * homes[j * 2];
  }
  // Where a hat falls: along the section's figure, by where it is in two bars. (And which way the figure is going there.)
  // (With the riddim's swing: an off step falls nearer the one after it, so the figure lopes as the hats do.)
  let lope = 0;
  const swung = st => { const o = st % 2; return (st + lope * (o > 0.5 && o < 1.5 ? 1 : 0)) % 32 / 32; };
  const walkX = st => 0.8 * hx * Math.sin(TAU * sec.la * swung(st) + sec.p1);
  const walkY = st => 0.74 * hy * Math.sin(TAU * sec.lb * swung(st) + sec.p2);
  const walkA = st => { const dx = 0.8 * hx * sec.la * Math.cos(TAU * sec.la * ((st % 32) / 32) + sec.p1), dy = 0.74 * hy * sec.lb * Math.cos(TAU * sec.lb * ((st % 32) / 32) + sec.p2); return Math.abs(dx) + Math.abs(dy) > 0.02 ? Math.atan2(dy, dx) : sec.p1 + st; };
  // The currents at a place, as the shaders have them (FLOW): for the bodies, which go with them.
  function flowAt(x, y) {
    let vx = 0, vy = 0;
    for (let i = 0; i < 3; i++) { const w = waveU[i], c = w.z * Math.cos(w.x * x + w.y * y + w.w); vx -= w.y * c; vy += w.x * c; }
    for (let i = 0; i < 2; i++) { const o = vortU[i], ax = x - o.x, ay = y - o.y, g = Math.exp(-(ax * ax + ay * ay) * o.z); vx += (-ay * o.w + ax * vortK[i].x) * g; vy += (ax * o.w + ay * vortK[i].x) * g; }
    flowOut[0] = vx; flowOut[1] = vy;
  }
  // One spark. kind: 0 a mote, 1 a disc out of focus, 2 a petal; 3 a droplet, 4 a crescent, 5 a lozenge
  // (the shards). tint: which of the five lights, or -1 for the colour in shardC.
  function spark(x, y, vx, vy, size, life, kind, tint, gain) {
    const i = sparkNext; sparkNext = (sparkNext + 1) % sparkN;
    sp.x[i] = x; sp.y[i] = y; sp.vx[i] = vx; sp.vy[i] = vy; sp.age[i] = 0; sp.life[i] = life; sp.size[i] = size; sp.kind[i] = kind;
    sp.spin[i] = rand() * TAU; sp.w[i] = (rand() - 0.5) * 5; sp.ph[i] = rand() * TAU;
    if (tint < 0) { sp.cr[i] = shardC[0] * gain; sp.cg[i] = shardC[1] * gain; sp.cb[i] = shardC[2] * gain; }
    else { sp.cr[i] = sparkC[tint * 3] * gain; sp.cg[i] = sparkC[tint * 3 + 1] * gain; sp.cb[i] = sparkC[tint * 3 + 2] * gain; }
  }
  // What a hit throws, by what he has chosen to see (the `spark` knob):
  // `soft` is what a closed hat or a glint asks for, and not soft (an open
  // hat, a hand drum, a return) asks for something that drifts.
  function throwSparks(n, x, y, spread, soft, tint, gain, mode, up) {
    if (mode === 'off') return;
    for (let j = 0; j < n; j++) {
      const kind = mode === 'motes' ? 0 : mode === 'bokeh' ? 1 : mode === 'petals' ? 2 : soft ? 0 : 2;
      const a = rand() * TAU, rr = spread * Math.sqrt(rand()), sx = x + rr * Math.cos(a), sy = y + rr * Math.sin(a);
      const big = soft ? 1 : 1.6;
      if (kind === 0) spark(sx, sy, 0.03 * (rand() - 0.5), 0.012 + 0.03 * rand() + up, (0.028 + 0.028 * rand()) * big, (0.55 + 0.4 * rand()) * big, 0, tint, gain * (soft ? 0.8 : 1));
      else if (kind === 1) spark(sx, sy, 0.02 * (rand() - 0.5), 0.008 + 0.02 * rand() + up, (0.034 + 0.03 * rand()) * big, (0.8 + 0.5 * rand()) * big, 1, tint, gain * 0.55);
      else spark(sx, sy, 0.11 * (rand() - 0.5), 0.02 + 0.06 * rand() + up, 0.013 + 0.011 * rand(), soft ? 0.7 + 0.4 * rand() : 1.1 + 0.8 * rand(), 2, tint, gain * 0.6);
    }
  }
  // The shards of one hat, where it falls on the figure and along the way the figure is going: a closed
  // one stamps a droplet and a lozenge or two beside it; an open one flings crescents out to both sides.
  // Each hat's colour is a step on round the wheel from the last, so a bar of them is a row of jewels.
  function throwShards(x, y, ang, open, hv, n, scale, hueBase) {
    const a0 = hueBase + 0.9 * (hatIdx % 7);
    labRgb(0.66, 0.25 * Math.cos(a0), 0.25 * Math.sin(a0), shardC, 0);
    { const mx = Math.max(shardC[0], shardC[1], shardC[2], 0.7) / 0.7; shardC[0] /= mx; shardC[1] /= mx; shardC[2] /= mx; }
    const ca = Math.cos(ang), sa = Math.sin(ang), g = 0.8 + 0.25 * hv;
    if (!open) {
      spark(x, y, 0.02 * ca, 0.02 * sa, (0.13 + 0.04 * hv) * scale, 0.5 + 0.2 * rand(), 3, -1, g);
      for (let j = 1; j < n; j++) { const o = (j % 2 ? 1 : -1) * (0.1 + 0.06 * j) * scale; spark(x + ca * o, y + sa * o, 0.16 * ca * Math.sign(o), 0.16 * sa * Math.sign(o), (0.075 + 0.025 * rand()) * scale, 0.42 + 0.2 * rand(), 5, -1, g * 0.9); sp.spin[(sparkNext + sparkN - 1) % sparkN] = ang; sp.w[(sparkNext + sparkN - 1) % sparkN] = 0; }
    } else {
      for (let j = 0; j < n; j++) {
        const s = j % 2 ? 1 : -1, k = 0.25 + 0.75 * rand(), fa = ang + s * Math.PI / 2 + (rand() - 0.5) * 1.5;
        spark(x + 0.03 * Math.cos(fa), y + 0.03 * Math.sin(fa), 0.55 * k * Math.cos(fa), 0.55 * k * Math.sin(fa), (0.075 + 0.045 * rand()) * scale, 0.75 + 0.5 * rand(), 4, -1, g);
        sp.spin[(sparkNext + sparkN - 1) % sparkN] = fa;
      }
    }
  }

  function update(fs, dt, knobs, real) {
    const F = fs.future, X = fs.fx, N = fs.notes, Vs = F.visitors, L = fs.live, D = fs.dna, Au = fs.audio, G = L.gate, S = L.strip, red = !!ctx.reduced;
    const K = knobs || { motion: 1, detail: 1, soft: 0.5, pin: false };
    const LB0 = K.lab || LAB0, LB = labNow;
    if (real === undefined) real = dt;
    snapNow = first || !!fs.jump; realNow = real;
    palPick = LB0.palette === 'auto' || LB0.palette === undefined ? -1 : +LB0.palette; palWidth = LB0.counterColour === undefined ? 1 : LB0.counterColour;
    schoolPick = LB0.plateSchool === 'auto' || LB0.plateSchool === undefined ? -1 : ARCH_ID.indexOf(LB0.plateSchool);
    V.uWetHue.value = LB0.wetHue === undefined ? 0 : LB0.wetHue;
    B.uClean.value = V.uClean.value = LB0.cleanMix === undefined ? 0 : LB0.cleanMix;
    // ---- the Lab as it stands this frame: where the hand left it, moved by the desk's wandering dials ----
    for (const k in LB0) LB[k] = LB0[k];
    { const W = fs.wander, f = W ? LB0.wanderFollow : 0;
      for (let i = 0; i < WF.length; i++) {
        const w = WF[i]; let m = 1;
        if (f > 0) for (let j = 0; j < w[1].length; j++) { const a = w[1][j], v = W[a[0]]; if (a[3]) { const b = wfBase[a[0]] === undefined ? v : wfBase[a[0]] + (v - wfBase[a[0]]) * (1 - Math.exp(-real / 240)); wfBase[a[0]] = b; m += f * a[2] * (v - b); } else if (v > 0.001) m += f * a[2] * (v - a[1]) * (v < a[1] && a[2] > 0 ? 0.4 : 1); }
        m = fol('wf_' + w[0], Math.max(0.35, Math.min(2.2, m)), 1.5);
        LB[w[0]] = LB0[w[0]] * m;
      }
      // (The family of the music, presets.js: each of these dials leaned its way, as far as Genre character says.)
      { const fam = sig && sig.family, g = LB0.genreChar === undefined ? 1 : LB0.genreChar, M = fam && g > 0 ? fam.m : null, Xf = fam && g > 0 ? fam.x : null;
        for (let i = 0; i < PF_KEYS.length; i++) { const k = PF_KEYS[i], to = M && M[k] !== undefined ? Math.max(0.1, 1 + (M[k] - 1) * g) : 1; LB[k] *= fol(PF_POSE[i], to, 2.5); }
        fol('px_lift', Xf && Xf.lift ? Xf.lift * g : 0, 2.5); fol('px_stab', Xf && Xf.stab ? 1 + (Xf.stab - 1) * g : 1, 2.5); fol('px_mist', Xf && Xf.mist ? Xf.mist * g : 0, 2.5);
        fol('px_rings', Xf && Xf.rings ? Xf.rings * g : 0, 2.5); fol('px_tunnel', Xf && Xf.tunnel ? Xf.tunnel * g : 0, 2.5); fol('px_fold', Xf && Xf.fold ? Xf.fold * g : 0, 2.5);
        tel.family = fam && g > 0 ? fam.name : ''; }
      // (The ping-pong: a little of the soft mirror.)
      LB.kaleido = Math.min(1, LB0.kaleido + fol('wf_kal', f > 0 ? f * 0.35 * Math.max(0, W['echo.pingpong'] - 0.5) : 0, 2)); }
    const live = 1 - fs.standby, motion = red ? 0 : K.motion, shift = K.shift || 0;
    const ten = smooth(F.buildTension), breath = F.preDropBreath, washed = Math.max(0, (F.washDissolve - 0.4) / 0.6);
    const ds = F.dropSecs, dw = ds < 60 ? F.dropW : 0, third = fs.thirdF;
    const ex = aspect / Math.min(aspect, 1), ey = 1 / Math.min(aspect, 1), portrait = aspect < 1;
    hx = ex / 2; hy = ey / 2;

    // ---- the Lab: each sound's channel (its fader; nothing if it is cut, or if another is soloed) ----
    let anySolo = 0;
    for (let i = 0; i < chG.length; i++) anySolo += LB[CH_S[i]] ? 1 : 0;
    for (let i = 0; i < chG.length; i++) chG[i] = LB[CH_M[i]] || (anySolo && !LB[CH_S[i]]) ? 0 : LB[LAB_CHANNELS[i]];
    const cBass = chG[0], cKick = chG[1], cSnare = chG[2], cHat = chG[3], cStab = chG[4], cSkank = chG[5], cOrgan = chG[6], cVis = chG[7], cEcho = chG[8], cFx = chG[9];
    const gBass = G.bass * cBass, gKick = G.kick * cKick, gSnare = G.snare * cSnare, gHat = G.hat * cHat, gStab = G.stab * cStab, gSkank = G.skank * cSkank, gOrgan = G.organ * cOrgan;
    const fd = LB.fftDrive, pa = LB.pitchAmt, cc = LB.chordColor, fx1 = Math.min(1, cFx), cm = LB.curlAmt / 1.15, sj = LB.sectionJump;
    // (The Lab's New reactions: how much of what 2027-01-02 wired is seen. 0 is as it was.)
    const re = LB.react === undefined ? 1 : LB.react, re1 = Math.min(1, re);
    if (LB.hatMode === 'auto') { const fam = sig && sig.family; LB.hatMode = fam ? (fam.hat === 'prism' && fs.wander.x_kit > 0.5 ? 'glass' : fam.hat) : 'mercury'; }
    const hatMode = HAT_I[LB.hatMode] === undefined ? 4 : HAT_I[LB.hatMode], hatG = LB.hatGain / 1.25, hatSp = LB.hatSpread, hatOp = LB.hatOpen / 1.5;
    optics.bloomAmt = LB.bloomAmt; optics.bloomKnee = LB.bloomKnee;
    // ---- the arrangement's own moments, each followed (VISUALIZER_NEXT_STEPS.md, 4.2) ----
    // A breakdown's three flavours (only inside one: after the return the word is stale): open, filtered, stripped.
    const bdNow = F.returnIn < 1e8 ? F.inBreakdown * (1 - ten) * re1 : 0, bfl = F.breakdownFlavor;
    const bd0 = fol('bd0', bfl === 0 ? bdNow : 0, 0.6), bd1 = fol('bd1', bfl === 1 ? bdNow : 0, 0.6), bd2 = fol('bd2', bfl === 2 ? bdNow : 0, 0.6);
    const halfK = fol('halfK', F.half * re1, 0.7), fakeK = fol('fakeK', F.fakeHold * re1, 0.08), recK = fol('rec', X.recede * re1, 0.5), ghoK = fol('gho', X.ghostThrow * re1, 0.06);
    // (A track that is mixed into does not arrive out of the dark: it comes in under the last one.)
    const arrK = fol('arr', F.arrive * re1 * (1 - c01(3 * F.mixIn)), 0.5), mixo = fol('mixo', F.mixOut > 0 ? re1 : 0, 1.2), teaseK = fol('teaseK', F.tease * re1, 0.4);
    V.uWetHue.value *= 1 - 0.85 * teaseK;

    // ---- the track: a new one is painted into the other plate and faded to ----
    const sc = ctx.getScore ? ctx.getScore() : null;
    if (sc && !external && !fading && !(K.pin && id.seed >= 0) && !sameTrack(sc, shift)) { paintTrack(sc, fs, shift, first || (id.seed < 0 && !unplate), 0, unplate); unplate = false; }
    // (And the same track painted over again, and faded to: at a main
    // return, a third of a second after it lands (never on its frame);
    // when the plan turns to another chapter; when the Lab asks.)
    const Bk = fs.block;
    if (chapWas < 0) chapWas = Bk.chap;
    if (sc && !external && !fading && !snapNow && id.seed >= 0 && lastScore) {
      const ret = !K.pin && sj > 0 && dw >= 0.75 && ds >= 0.3 && dropWas < 0.3, chap = !K.pin && sj > 0 && Bk.chap !== chapWas && ds > 2 && F.returnIn > 4;
      if (evolveAsk || ret || chap) { evolveAsk = false; chapWas = Bk.chap; paintTrack(lastScore, fs, lastShift, false, evolve + 1); resec = true; }
      // (The Lab's palette moved: the same plate in its new colours, once the hand has been still a moment.)
      else { if (palKey() !== palWas) { palT += real; if (palT > 0.35) { palT = 0; paintTrack(lastScore, fs, lastShift, false, evolve, true); } } else palT = 0; }
    }
    if (fading) {
      mixT += real / fadeLen;
      if (mixT >= 1) { cur = 1 - cur; fading = false; mixT = 0; bind(); }
      else shared.uMix.value = smooth(mixT);
    }
    if (!seeded) seedBodies();
    // ---- the section of the track: another part of the plate, other homes, another current, another figure ----
    fs_skel = re > 0 ? fs.skel : -1;
    if (sec.i < -1 || resec || (!K.pin && sj > 0 && (Bk.i !== sec.i || secSeed !== seed))) { newSection(Bk.i, Bk.dyn, Math.max(D.acid, 0.6 * D.synth, 0.5 * D.reese)); secSeed = seed; }
    // (A main return throws the liquid into another topology until the section ends: the fold, where the track leans to it.)
    // (100: the fold. And in the third act the fold is more willing: the Lab's Three-act arc.)
    if (!snapNow && !K.pin && dw >= 0.75 && ds < 0.3 && dropWas >= 0.3) topoBump = Math.max(D.acid, 0.6 * D.synth) > 0.35 || F.peak > 0.7 || (actF > 1.5 && LB.arcAmt > 0.5 && hh(sec.i, 94) < 0.6) ? 100 : 1 + topoBump % 3;
    topoNow = LB.flowTopo === 'auto' ? (!topoBump ? sec.topo : topoBump >= 100 ? 4 : TOPO_BASE[(Math.max(0, TOPO_BASE.indexOf(sec.topo)) + topoBump) % 6]) : Math.max(0, FLOW_TOPOS.indexOf(LB.flowTopo));

    // ---- the track's three moods: which act it is in (the plan's chapter, or the third of the track),
    // and the plate's colours carried there ----
    if (!K.pin) { const ch3 = Bk.chap % 4; actTo = sc && sc.blocks && sc.blocks.length && sc.blocks[sc.blocks.length - 1][2] > 0 ? (ch3 === 3 ? 1 : ch3) : smooth((fs.trackProgress * 3 - 0.88) / 0.24) + smooth((fs.trackProgress * 3 - 1.88) / 0.24); }
    actF = fol('act', actTo, 3.5);
    // The track's MATERIAL over its three acts (the Lab's Three-act arc): tight and dry, then dubby, then deep.
    const arc = LB.arcAmt === undefined ? 1 : LB.arcAmt, A1 = fol('a1', c01(1 - actF) * arc, 1.5), A2 = fol('a2', c01(1 - Math.abs(actF - 1)) * arc, 1.5), A3 = fol('a3', c01(actF - 1) * arc, 1.5);
    // The Station's hour (the Lab's Station day and night): 1 at its day, -1 at its night, 0 with no station.
    const dn = fol('dn', sig && sig.night !== undefined ? (1 - 2 * sig.night) * (LB.dayNight === undefined ? 1 : LB.dayNight) : 0, 4), day = Math.max(0, dn), night = Math.max(0, -dn);
    {
      const a = Math.min(1.999, Math.max(0, actF)), i0 = Math.floor(a), t = smooth(a - i0), w = Math.min(1, cc * LB.actDrift), k = snapNow ? 1 : 1 - Math.exp(-real / 1.2);
      for (let j = 0; j < 6; j++) { const idn = j === 0 || j === 2 ? 1 : 0, v = actT[i0][j] + (actT[i0 + 1][j] - actT[i0][j]) * t; moodNow[j] += (idn + (v - idn) * w - moodNow[j]) * k; }
      // (Day: a shade lighter, and a little gold laid into the colour plane. Night: deeper, richer, and a little blue.)
      const dL = 0.04 * day - 0.05 * night, dC = 1 + 0.12 * night, dA = 0.008 * day - 0.004 * night, dB = 0.018 * day - 0.02 * night;
      V.uMoodL.value.set(moodNow[0], moodNow[1] + dL); V.uMoodM.value.set(moodNow[2] * dC, moodNow[3] * dC, moodNow[4] * dC + dA, moodNow[5] * dC + dB);
      for (let i = 0; i < 5; i++) {
        const l = tonesB[i * 3], x = tonesB[i * 3 + 1], y = tonesB[i * 3 + 2];
        tonesT[i * 3] = l * moodNow[0] + moodNow[1] + dL; tonesT[i * 3 + 1] = (x * moodNow[2] - y * moodNow[3] + moodNow[4]) * dC + dA; tonesT[i * 3 + 2] = (x * moodNow[3] + y * moodNow[2] + moodNow[5]) * dC + dB;
      }
    }
    const kc = snapNow ? 1 : 1 - Math.exp(-real / 0.8);
    for (let i = 0; i < 15; i++) tones[i] += (tonesT[i] - tones[i]) * kc;
    for (let i = 0; i < 5; i++) V.uTone.value[i].set(tones[i * 3], tones[i * 3 + 1], tones[i * 3 + 2]);

    // ---- the sends: with meters each is as loud as its strip; without, the score is believed ----
    const fresh = L.fresh > 0.5;
    for (const n in pres) {
      const to = fresh ? Math.min(1.35, S[n] / 0.5) : n === 'spring' ? 0 : n === 'echo' ? 0.6 : 0.3;
      pres[n] = snapNow ? to : pres[n] + (to - pres[n]) * (1 - Math.exp(-real / (to > pres[n] ? 0.03 : 0.7)));
    }
    // A strip that is sounding now, whether or not the score knew (a hand
    // on a visitor's key, a loaded tape): 0 with no meters.
    const now = n => fresh ? c01(S[n] * 2.5) : 0;
    // A visitor: as the score reveals it, breathing with its own strip where there are meters; or played by hand.
    const vlv = n => Math.min(1.3, Math.max(Vs[n] * (fresh ? 0.45 + 0.55 * now(n) : 1), now(n))) * live * cVis;

    // ---- the colour's slow turn: the key, the chord, the thirds, each return ----
    let returns = 0;
    if (sc && sc.builds) for (let i = 0; i < sc.builds.length; i++) if (sc.builds[i].to + (sc.builds[i].fake || 0) <= fs.stepF) returns++;
    const chF = fifths(F.chordRoot - F.keySemi);
    const hue = fol('hue', (F.harmonicHue * 0.7 + (F.chordIndex % 3 - 1) * 5 + 12 * chF + 5 * F.chordTurn) * Math.PI / 180 + 0.09 * third + (returns % 2) * 0.2 + (K.pin ? 0 : 0.1 * Math.sin(TAU * fs.phrase8Phase)), 0.9);
    const chh = Math.cos(hue), shh = Math.sin(hue);
    V.uHueA.value = hue;
    // (The chord turns the two washes apart: the primary one way round the
    // wheel and the counter wash the other, further for a chord further
    // from home, and further in a minor key than in a major one. Home is
    // the painting as it was painted.)
    {
      const dx = tones[4] - tones[7], dy = tones[5] - tones[8], dd = Math.max(1e-4, dx * dx + dy * dy);
      V.uSplitA.value.set(tones[7], tones[8], dx / dd, dy / dd);
      const away = F.chordIndex > 0 ? (F.chordIndex % 2 ? 1 : -1) : 0;
      V.uSplit.value = LB.hueTurn * (1 + 0.25 * A2 + 0.15 * A3) * fol('split', cc * (F.major > 0.5 ? 0.75 : 1.2) * (0.42 * chF + 0.2 * away + 0.12 * F.chordTurn * (away || 1)), 0.35);
    }
    // The jewel: the light of everything that is lit here (a crest, a
    // sheen, the breath). The heart's hue, deep and rich: it was the
    // heart itself, which is nearly white, and that was the veil.
    {
      const a = 1.5 * tones[10] + 0.6 * tones[4], b = 1.5 * tones[11] + 0.6 * tones[5];
      labRgb(0.74, a * chh - b * shh, a * shh + b * chh, tmp, 0);
    }
    const hr = tmp[0], hg = tmp[1], hb = tmp[2];
    jewelC.set(hr, hg, hb);
    labRgb(tones[6], tones[7] * chh - tones[8] * shh, tones[7] * shh + tones[8] * chh, tmp, 0);
    const cr = tmp[0], cg = tmp[1], cb = tmp[2], cmx = Math.max(cr, cg, cb, 1e-3);
    A.uCool.value.set(cr / cmx, cg / cmx, cb / cmx);
    // (The snare's other ink: the primary wash, rich. One side the jewel, the other this.)
    labRgb(0.68, 1.45 * (tones[4] * chh - tones[5] * shh), 1.45 * (tones[4] * shh + tones[5] * chh), tmp, 0);
    const pr1 = tmp[0], pg1 = tmp[1], pb1 = tmp[2];
    for (let i = 0; i < 6; i++) {
      const [vl, vc, vh] = VIS_HUE[i], a = vh * Math.PI / 180 + hue;
      labRgb(vl, vc * Math.cos(a), vc * Math.sin(a), tmp, 0);
      A.uVisC.value[i].set(tmp[0], tmp[1], tmp[2]);
    }
    const heartA = Math.atan2(tones[11], tones[10]), washA = Math.atan2(tones[5], tones[4]), counterA = Math.atan2(tones[8], tones[7]);
    // The stab's light: the heart's hue drawn half way to amber, as deep as molten gold.
    { let d = 1.13 - heartA; d -= TAU * Math.round(d / TAU); const a = heartA + 0.5 * d; V.uStabC.value.set(0.72, 0.19 * Math.cos(a), 0.19 * Math.sin(a)); }
    // The organ's jewel: the wash an eighth of the wheel round, richer, breathing a little.
    { const a = washA + 0.785, c = Math.min(0.24, 1.45 * Math.hypot(tones[4], tones[5])); V.uOrganC.value.set(0.62 + 0.06 * Math.sin(flowT * 2.1), c * Math.cos(a), c * Math.sin(a)); }
    // The sparks' four lights, each a colour: the jewel, the two washes made rich, and a warm one.
    sparkC[0] = hr; sparkC[1] = hg; sparkC[2] = hb;
    sparkC[3] = pr1; sparkC[4] = pg1; sparkC[5] = pb1;
    labRgb(0.7, 1.45 * (tones[7] * chh - tones[8] * shh), 1.45 * (tones[7] * shh + tones[8] * chh), sparkC, 6);
    labRgb(0.74, 0.06 + 0.5 * tones[10], 0.13 + 0.5 * tones[11], sparkC, 9);

    // ---- who is playing the tune, and how hard the liquid is driven by it ----
    const lvMel = vlv('melodica'), lvHorn = vlv('horn'), lvSiren = vlv('siren');
    const lvSigh = Math.min(1.3, vlv('sigh') + vlv('drone') + 0.5 * X.swell * live * cVis);
    // (Two voices, each its own thing below: the recordings, and the vocoder, which is the headlines and
    // the vocoder as an instrument, both on the `news` strip.)
    // (Where there are meters, it is the strip that says a voice is there, and the script only that one
    // may be: the script has its `news` and `mic` passages whether or not a headline or a recording is
    // loaded, and the bars stood at half their height through every one of them with nothing speaking
    // (Eli, 2027-01-02: "are the bars just for the vocoder? they seem to show all the time"). A strip
    // must be plainly sounding, too: above about -45 dB, not its floor.)
    const heardV = n => fresh ? c01((S[n] - 0.16) * 3) : 0;
    const lvMic = Math.min(1.3, (fresh ? heardV('mic') : Math.max(Vs.voice, X.micPresence)) * live * cVis);
    const lvVoc = Math.min(1.3, (fresh ? heardV('news') : 0.8 * X.newsPresence) * live * cVis);
    const lvVoice = Math.max(lvMic, lvVoc);
    const tapeMel = Math.max(now('tvocals'), now('tother'), now('tape')) * live * cVis;
    const lead = Math.min(1.3, Math.max(lvMel, lvHorn, lvSiren, lvVoice, 0.7 * lvSigh, 0.8 * tapeMel));
    const chordE = Math.min(1, pose.stab + 0.8 * pose.skank + pose.organ);
    const melTo = c01(0.8 * lead + 0.55 * chordE + (Au.has ? fd * (0.3 * Au.mid + 0.25 * Au.pres + 0.3 * Au.melFlux) * (anySolo ? Math.min(1, cVis) : 1) : 0)) * live;
    const mel = fol('mel', melTo, melTo > pose.mel ? 0.18 : 0.9);
    const growl = fol('growl', Math.max(now('growl'), now('mid'), 0.7 * Math.max(D.reese, 0.8 * D.acid) * c01(pose.hold)) * live * Math.min(1, cBass), 0.12);

    // ---- time, and the part of the plate in view ----
    // (The dial past its middle makes every hit and note move the picture
    // further, and the liquid's own idling hardly faster: all the way up
    // was "too busy", and it was the idling that was. Its middle is now
    // what its top was: his best look was with it all the way up.)
    const mA = Math.min(motion, 1 + 0.2 * (motion - 1)), run = fs.speed * mA, mot = red ? 0.3 : Math.min(1.35, 0.6 + 0.5 * K.motion);
    shoveK = red ? 0 : 1.5 * K.motion * live * LB.shoveAmt / 1.2;
    lope = 5 * fs.swing * re1;
    inkK = LB.inkCraft === undefined ? 1 : LB.inkCraft;
    flowT += real * run; A.uT.value = flowT;
    // The liquid's own time: it idles, and the tune, a held bass note, the hats and a busy bass phrase hurry it.
    const busy = fol('busy', phraseBusy[Math.min(15, Math.max(0, Bk.bass))], 1.5);
    const rate = LB.idleFlow + 1.07 * LB.melFlow * mel + 0.35 * pose.hold + (hatMode === 5 ? 0 : 0.25 * pose.hat) + 0.3 * (busy - 0.5);
    warpT += real * run * rate;
    filT += real * run * (0.35 + 1.5 * mel + 1.2 * growl + (Au.has ? 0.6 * fd * Au.pres : 0));
    phase = (phase + real * run / SPAN) % 1;
    V.uPhase.value = phase;
    if (!K.pin) driftT += real * fs.speed * (red ? 0.25 : Math.max(0.25, K.motion));
    // (A phone held upright has the plate turned a quarter: see toP in the shader.)
    const k = (portrait ? 0.8 : 0.72) / (portrait ? Math.max(ey / ASP, ex) : Math.max(ex / ASP, ey)), kx = k / ASP, wx = portrait ? 0.4 : 1;
    shared.uTurn.value = portrait ? 1 : 0;
    // (The plate's centre wanders the frame, and each third of the track
    // takes it further along the track's own way.)
    const far = 0.13 * third;
    const cx = fol('cx', wx * (0.2 * Math.sin(driftT * 0.031 + driftA) + 0.08 * Math.sin(driftT * 0.083 + 2 * driftA) + far * Math.cos(driftA) + (K.pin ? 0 : 0.03 * Math.sin(TAU * fs.phrase8Phase))), 0.6);
    const cy = fol('cy', 0.09 * Math.sin(driftT * 0.027 + 1.7 * driftA) + 0.04 * Math.cos(driftT * 0.071) + 0.6 * far * Math.sin(driftA), 0.6);
    centre.set(cx, cy);
    // (Each section looks at another part of the plate: glided to, quickly at a return. The wet goes with it.)
    const panTau = ds < 4 ? 0.7 : 2.4, sj1 = Math.min(sj, external ? 1 : 2);
    const panX = fol('panX', sec.panX * sj1, panTau), panY = fol('panY', sec.panY * sj1, panTau);
    const fX = focalX + panX, fY = focalY + panY;
    {
      const dxp = snapNow || real <= 0 ? 0 : (panX - panWasX) / real, dyp = snapNow || real <= 0 ? 0 : (panY - panWasY) / real;
      panWasX = panX; panWasY = panY;
      // (The plate's own units into the frame's: what is painted moves the other way to the eye.)
      if (portrait) A.uPanV.value.set(-dyp / k, dxp / kx); else A.uPanV.value.set(-dxp / kx, -dyp / k);
    }
    if (portrait) crop.set(fX - cy * kx, fY + cx * k, kx, k); else crop.set(fX - cx * kx, fY - cy * k, kx, k);
    // The build draws in; the return lets go over a fifth of a second, by
    // two followers, so neither the place nor its pace jumps.
    fol('zoomA', 1 + (red ? 0 : 0.18 * ten * Math.min(1, K.motion)), ten > 0.01 ? 0.25 : 0.06);
    shared.uZoom.value = fol('zoom', pose.zoomA * fol('secZoom', Math.max(0.85, 1 + (sec.zoom - 1) * Math.min(1.5, sj)), 2.4) * (1 - 0.1 * bd0) * (1 - 0.12 * recK) * (1 + 0.2 * arrK) * (1 + 0.07 * A3), 0.06);
    // (The dev page's ?flat=1: the whole plate as it was painted, for looking at a school.)
    if (K.flat) { shared.uZoom.value = 0.72; centre.set(0, 0); crop.set(0.5, 0.5, kx, k); }

    // ---- the swells: three, each its own way across, the track's seed choosing the ways ----
    const wAmp = Math.min(1.1, mA) * (0.7 + 0.45 * mel + 0.3 * pose.hold) * (1 - 0.5 * X.cloudFreeze);
    for (let i = 0; i < 3; i++) {
      const th = driftA + [0.9, 2.75, 4.5][i] + 0.6 * hh(i, 60), kk = [2.5, 3.6, 5.2][i], am = [0.036, 0.027, 0.018][i] * wAmp, dir = th + 1.15;
      V.uWarp.value[i].set(kk * Math.cos(th), kk * Math.sin(th), am * Math.cos(dir), am * Math.sin(dir));
    }
    { const W = V.uWarp.value; V.uWarpD.value.set(W[0].x * W[0].z + W[0].y * W[0].w, W[1].x * W[1].z + W[1].y * W[1].w, W[2].x * W[2].z + W[2].y * W[2].w); }
    V.uWarpP.value.set(0.9 * warpT + TAU * hh(1, 61), -0.72 * warpT + TAU * hh(2, 61), 1.13 * warpT + TAU * hh(3, 61));

    // ---- bass: the bend, and the weight of the two heavy bodies ----
    const bassK = gBass * live, holdTo = Math.min(1.3, Math.max(N.bassHold * bassK, 0.8 * now('tbass') * live * cBass) * (Au.has ? 0.8 + 0.4 * Math.min(1, fd) * Au.sub : fresh ? 0.8 + 0.4 * L.subRms : 1));
    const hold = fol('hold', holdTo, holdTo > pose.hold ? 0.05 : 0.45);
    V.uBass.value.set(0.02 * hold * mot, fol('grav', (N.bassPitch - 0.5) * 0.05 * bassK * mot * Math.min(1.5, pa), 0.12), fol('lean', 0.034 * N.bassSlideLean * bassK * mot, 0.1), fol('reese', 0.006 * growl * mot, 0.3));
    V.uReese.value = TAU * fs.barF * 2;
    V.uDeepen.value = hold + 0.5 * halfK + 0.6 * bd1;
    // (Growl, acid, reese: the bodies' edges wobble in the bar's time, and an oil-slick lies along the folds:
    // the acid's own dial, a flip, and how bright the middle of the sound is.)
    V.uWob.value.set(fol('wob', 0.02 * growl * mot, 0.1), TAU * fs.barF * 4);
    V.uSol.value.set(fol('sol', Math.min(1.6, LB.solarize * c01(0.22 * A3 + 0.9 * growl + 0.5 * Math.max(D.acid, 0.7 * D.reese) + 0.6 * F.flip + (Au.has ? 0.8 * fd * Math.max(0, Au.centroid - 0.6) : 0)) * live), 0.25), flowT * 1.7);

    // ---- kick, snare: each by its age ----
    pick(fs, KICK, picks.kick, 1.6); pick(fs, SNARE, picks.snare, 1.6);
    const kamp = gKick * live * (1 - 0.3 * F.half * (1 - re1)) * (red ? 0.6 : 0.5 + 0.5 * Math.min(1.5, K.motion));
    // (The Lab's choice: the kick in the bodies as it was, as a ring just inside the frame, or both.)
    const kMode = KICK_I[LB.kickMode] === undefined ? 1 : KICK_I[LB.kickMode], kBody = kMode !== 1, kRing = kMode > 0;
    // How close the kicks come: a sparse kick's ring is deep and slow, four to the floor's is tight and shallow.
    let ka1 = 9, ka2 = 9;
    for (let i = 0; i < 3; i++) { const e = picks.kick[i]; if (e) { if (e.age < ka1) { ka2 = ka1; ka1 = e.age; } else if (e.age < ka2) ka2 = e.age; } }
    const kGap = fol('kgap', ka2 < 9 ? Math.min(1.6, ka2 - ka1) : 1.2, 0.8), kTau = Math.max(0.13, Math.min(0.34, 0.42 * kGap)) * (1 + 0.3 * halfK), kDeep = (0.62 + 0.5 * c01((kGap - 0.4) / 0.8)) * (1 + 0.3 * halfK);
    let kickNow = 0, ringP = 0, ringV = 0;
    for (let i = 0; i < 3; i++) {
      const e = picks.kick[i], ka = kBody && e ? e.v * kamp : 0;
      if (e) {
        V.uKick.value[i].set(e.age, ka, 0.95, 0);
        const at = e.v * kamp * (1 - Math.exp(-e.age / 0.012));
        kickNow += at * Math.exp(-e.age / 0.2); ringP += at * Math.exp(-e.age / kTau); ringV += e.v * kamp * Math.exp(-e.age / 0.09);
      } else V.uKick.value[i].set(0, 0, 0, 0);
      if (i < 2) { rings[i][0] = e ? e.age : 0; rings[i][1] = e ? 0.2 * ka * Math.exp(-e.age / 0.3) : 0; }
    }
    kickAll = Math.min(1.4, kickNow);
    if (!kBody) kickNow = 0;
    // Every body heaves on the kick and draws in a little just before it.
    const crouch = fol('crouch', 0.5 * N.kickAnticipate * gKick * live, 0.03);
    kickNow = Math.min(1.4, kickNow + (ds < 2 ? 1.2 * dw * Math.exp(-ds / 0.4) : 0));
    V.uHeave.value = 0.5 * kickNow - 0.35 * crouch;
    V.uLurch.value = 0.03 * kickNow * mot;
    V.uKickK.value = 0.052;
    // (The ring: its swell, how deep, how far in it stands (drawn out a little just before the hit), how wide; and its push.)
    const kr = kRing ? LB.kickRing : 0, ke0 = 0.05 + 0.13 * LB.kickInset - 0.018 * crouch - 0.03 * fakeK, kp = kRing ? LB.kickPush * kDeep : 0;
    // (The kick's alone: a return's wave is not in it. And it stands only while there is a kick: it is
    // there from the first one, and gone two or three seconds after the last.)
    ringP = Math.min(1.5, ringP * kDeep);
    const kHere = fol('khere', ka1 < 1.6 ? 1 : 0, ka1 < 1.6 ? 0.05 : 1.1);
    V.uKR.value.set(ringP, kr, ke0, 0.046);
    // (Through a fakeout the ring stands drawn tight to the frame, with no kick: the breath held.)
    V.uKR2.value.set(0.055 * kp, Math.max(0.13 * Math.min(1, gKick) * live * kHere, 0.42 * fakeK * live * Math.min(1, cKick))); V.uKHue.value = 1.15 * LB.hueTurn;
    A.uKRw.value.set(0.55 * kp * Math.min(1.5, ringV) * run, 0.025 * kr * ringP, ke0 + 0.05 * ringP, 0.05);
    V.uWave2.value.set(ds < 6 ? ds : 0, ds >= 6 ? 0 : dw * (0.4 + 0.6 * Math.min(1, K.motion)), 0, 0);
    rings[2][0] = ds < 6 ? ds : 0; rings[2][1] = ds < 6 ? 0.7 * dw * Math.exp(-ds / 0.8) : 0;
    const snK = gSnare * live, snP = LB.snarePunch * (red ? 0.5 : 1);
    let snareNow = 0, snareSide = 0;
    for (let i = 0; i < 3; i++) {
      const e = picks.snare[i];
      if (e) { V.uSnare.value[i].set(hitX(e.step, cx, ex), hitY(e.step, cy), e.age, e.v * snK * side(e.step)); const en = e.v * snK * (1 - Math.exp(-e.age / 0.008)) * Math.exp(-e.age / 0.15); snareNow += en; snareSide += en * side(e.step); } else V.uSnare.value[i].set(0, 0, 0, 0);
    }
    // The snare's punch (the Lab's): with the kick gone to its ring, a bar of snare alone moved almost
    // nothing. Every body jolts on it (the lens and the swell the kick had), the whole relief lurches
    // to the snare's side and back, and its own shear is harder. At 0 it is as it was.
    snareNow = Math.min(1.4, snareNow);
    V.uSnK.value = 0.07 * (1 + 0.9 * snP);
    V.uHeave.value += 0.5 * snP * snareNow;
    V.uLurch.value += 0.045 * snP * Math.max(-1.4, Math.min(1.4, snareSide)) * mot;
    kickNow += 0.8 * snP * snareNow;

    // ---- the chords, each instrument its own; what goes into the wet; and what the hats throw ----
    let stab = 0, skank = 0, organ = 0, skS = pose.skSide, skAge = 9, stabNew = 0, hat = 0, hatOpenNow = 0;
    const lx = V.uLight.value.x, ly = V.uLight.value.y;
    const echoK = live * cEcho * (fresh ? Math.max(0.25, pres.echo) : 1), E = fs.events;
    const mode = K.spark || 'off', dens = red ? 0.5 * K.detail : K.detail;
    // (How much ink a hat leaves in the wet: most where the hats are only ink and shiver, least under the shards.)
    const hatInk = hatG * (hatMode === 5 ? 0 : hatMode === 3 ? 0.35 : 0.6);
    airAt += real; melAt += real; percAt += real;
    for (let i = 0; i < E.length; i++) {
      const e = E[i];
      if (!e.live || e.v < 0.01 || e.age < 0) continue;
      // (Heard for the first time on this frame: nothing is thrown for a hit first seen already old.)
      const born = e.a0 === 0 && e.age < 0.12 && !snapNow;
      if (e.voice === CHORD) {
        if (e.sub === 0) {
          stab += e.v * Math.exp(-e.age / 0.9);
          // (A stab shoves the bodies along its light, the chord's two the furthest.)
          if (born) { stabNew += e.v; const j = 0.07 * e.v * gStab; for (let b = 0; b < NB; b++) shove(b, lx * j * (b >= 4 ? 1 : 0.35), ly * j * (b >= 4 ? 1 : 0.35)); }
        } else if (e.sub === 1) {
          skank += e.v * (1 - Math.exp(-e.age / 0.01)) * Math.exp(-e.age / 0.22);
          const sd = Math.floor(e.step / 4) % 2 ? 1 : -1;
          if (e.age < skAge) { skAge = e.age; skS = sd; }
          // (A skank rocks the chord's two bodies, one way and then the other.)
          if (born) { const j = 0.045 * e.v * gSkank * sd; shove(4, j, 0.3 * j); shove(5, j, -0.3 * j); shove(2, 0.4 * j, 0); }
        } else organ += e.v * Math.exp(-e.age / 0.7);
      } else if (e.voice === SNARE) {
        // The bloom, dyed: the jewel on one side of the frame, the rich wash on the other.
        const sx = hitX(e.step, cx, ex), sy = hitY(e.step, cy), sd = side(e.step) > 0;
        deposit(e.id, sx, sy, 0.15 - 0.05 * Math.min(1, inkK), 3.2 * tail(e.v * snK, 0.14, e.a0, e.age), sd ? hr : pr1, sd ? hg : pg1, sd ? hb : pb1, (sd ? 0.5 : Math.PI - 0.5) + 1.2 * (hh(e.step, 35) - 0.5), 2.7, sd ? 0.5 : -0.5);
        // (And the bodies are shoved away from where it landed.)
        if (born) for (let b = 0; b < NB; b++) { const o = bodies[b], dx = o.x - sx, dy = o.y - sy, dd = Math.sqrt(dx * dx + dy * dy) + 0.05, j = 0.085 * e.v * snK * Math.exp(-dd * dd / 1.2) / dd; shove(b, dx * j, dy * j);
          // (And by the riddim's skeleton: a one drop's lands, and everything sinks; rockers rock to the snare's side; steppers step up.)
          const g = 0.035 * e.v * snK * re1; if (fs.skel === 0) shove(b, 0, -g); else if (fs.skel === 1) shove(b, g * side(e.step), 0); else if (fs.skel === 2) shove(b, 0, 0.7 * g); }
      } else if (e.voice === KICK) {
        // (The kick: every body but the heaviest outward from it, and the heaviest down.)
        if (born) {
          const j0 = 0.05 * e.v * gKick * (1 - 0.3 * F.half), km = KICK_I[LB.kickMode] === undefined ? 1 : KICK_I[LB.kickMode];
          if (km !== 1) { shove(0, 0, -0.6 * j0); for (let b = 1; b < NB; b++) { const o = bodies[b], dx = o.x - bodies[0].x, dy = o.y - bodies[0].y, dd = Math.sqrt(dx * dx + dy * dy) + 0.05; shove(b, dx / dd * j0, dy / dd * j0); } }
          // (The ring: every body in from the frame, the ones nearest it the most.)
          if (km > 0) for (let b = 0; b < NB; b++) { const o = bodies[b], j = 1.5 * j0 * LB.kickPush; shove(b, -o.x * j, -o.y * j); }
        }
      } else if (e.voice === BASS) {
        // (A new note of the bass: the two lead bodies give way a little from where it is going.)
        if (born) { const j = 0.03 * e.v * bassK * (e.pitch >= bassSemiWas ? 1 : -1); bassSemiWas = e.pitch; shove(2, 0, j); shove(3, 0, j); }
      } else if (e.voice === ECHO) {
        // A repeat: smaller, cooler, a step nearer the centre, on its side.
        const q = 1 - Math.pow(0.7, e.n), x0 = hitX(e.src, cx, ex), y0 = hitY(e.src, cy), t = Math.min(1, 0.22 * e.n);
        deposit(e.id, x0 + (cx - x0) * q + 0.1 * e.pan, y0 + (cy - y0) * q + 0.04 * e.n, 0.13 * Math.pow(0.86 - 0.08 * Math.min(1, inkK), e.n), 3.4 * tail(e.v * echoK, 0.12, e.a0, e.age), hr + (cr - hr) * t, hg + (cg - hg) * t, hb + (cb - hb) * t,
          Math.atan2(cy - y0, cx - x0) + Math.PI / 2, 2 + 0.35 * e.n, 0.7 * (x0 > cx ? 1 : -1));
      } else if (e.voice === HAT) {
        // A hat, at its place on the section's figure. What it does to the
        // painting is below (the cuts and the ripples, by their age); here,
        // a dot of rich ink into the wet, and the shards if that is the style.
        const hv = e.v * gHat * live, open = e.dur >= 0.35, x = walkX(e.step), y = walkY(e.step), tint = 1 + Math.floor(e.step / 2) % 2;
        hat += hv * (1 - Math.exp(-e.age / 0.01)) * Math.exp(-e.age / 0.2);
        if (open) hatOpenNow = Math.max(hatOpenNow, hv * Math.exp(-e.age / 0.5));
        if (hv > 0.03 && hatInk > 0) deposit(e.id, x, y, open ? 0.09 : 0.05, (open ? 6 : 7) * hatInk * tail(hv, 0.09, e.a0, e.age), sparkC[tint * 3], sparkC[tint * 3 + 1], sparkC[tint * 3 + 2]);
        if (born) {
          hatIdx++;
          if (hv > 0.03) {
            if (hatMode === 3) throwShards(x, y, walkA(e.step), open, hv, Math.max(1, Math.round((open ? 8 * hatOp : 5) * (0.6 + 0.4 * dens) * Math.min(1.6, hatG))), hatSp * (0.8 + 0.25 * Math.min(1.6, hatG)), heartA + hue);
            else throwSparks(Math.round((open ? 7 : 3.6) * dens * (0.5 + hv)), x, y, open ? 0.12 : 0.06, !open, tint, 0.7 + 0.5 * hv, mode, 0);
            fineTo += 1.3; glassTo += 1.9;
          }
          airAt = 0;
        }
      }
    }
    // ---- the hats in the painting: the eight newest, each by its age, each a cut or a ripple ----
    // (Combo: a closed hat is a cut, and an open or an accented one a ripple, so a tick and a splash are
    // told apart at a glance.)
    const hatLv = fol('hat', Math.min(1.2, hat), hat > pose.hat ? 0.03 : 0.3), dropA = gHat * live * hatG * (red ? 0.5 : 0.5 + 0.5 * Math.min(1.5, K.motion));
    const slotsOn = hatMode === 0 || hatMode === 1 || hatMode === 4;
    pick(fs, HAT, picks.hat, 1.4);
    let spare = 0, inFlight = 0;
    for (let i = 0; i < DROPS; i++) {
      const e = picks.hat[i], dv = V.uDrop.value[i], db = V.uDropB.value[i];
      let amp = 0, x = 0, y = 0, age = 0, op = 0, st = 0, v = 0.6;
      if (e) { x = walkX(e.step); y = walkY(e.step); age = e.age; amp = (0.5 + 0.7 * e.v) * dropA; op = smooth((e.dur - 0.15) / 0.4); st = e.step; v = e.v; }
      else {
        // (A hat nobody scored, heard in the sound itself: see below.)
        const a = spare < 2 ? airDrops[spare++] : null;
        if (a && a.age < 1.2 && a.amp > 0) { x = a.x; y = a.y; age = a.age; amp = a.amp * dropA; op = 0.2; st = a.step; }
      }
      const ripple = hatMode === 1 || (hatMode === 4 && (op > 0.5 || v >= 0.9));
      // (One that has all but died away is not drawn: the shader passes over it.)
      if (!slotsOn || amp <= 0 || Math.exp(-age / ((ripple ? 0.27 : 0.22) + (ripple ? 0.5 : 0.42) * Math.min(1.7, op * hatOp))) < 0.03) { dv.set(0, 0, 0, 0); continue; }
      const an = walkA(st) + Math.PI / 2;
      dv.set(x, y, age, amp); db.set(Math.min(1.7, op * hatOp + (ripple && hatMode === 4 ? 0.25 : 0)), ripple ? 1 : 0, Math.cos(an), Math.sin(an));
      inFlight++;
    }
    // A chopped break: each of its accented hits (the snares it has, as played) is a SLIT, a short bent
    // cut of glass where the hit lands, in the two slots the oldest hats had.
    { const bk = fol('brkK', D.brk > 0.3 ? c01(0.5 + D.brkChop) * re1 : 0, 0.5);
      if (bk > 0.02) for (let i = 0; i < 2; i++) {
        const e = picks.snare[i];
        if (!e || e.age > 0.77 || e.v < 0.5) continue;
        const dv = V.uDrop.value[DROPS - 1 - i], db = V.uDropB.value[DROPS - 1 - i], an = 1.1 * side(e.step) + 2.4 * hh(e.step, 33);
        if (dv.w <= 0) inFlight++;
        dv.set(hitX(e.step, cx, ex) * 0.8, hitY(e.step, cy) + 0.3 * hy * (hh(e.step, 34) - 0.5), e.age, 1.1 * bk * e.v * snK * (red ? 0.5 : 1)); db.set(0, 0.3, Math.cos(an), Math.sin(an));
      } }
    airDrops[0].age += real; airDrops[1].age += real;
    V.uHat.value.set((LB.hatWarp / 1.2) * mot, hatSp, LB.hatChroma / 1.3, heartA + hue + 0.8 * hatIdx);
    // (The stepped glass: its ribs go on a notch with each hat, snapped over a fortieth of a second; the band
    // they stand in moves a step too; an open hat widens it; and with no hats it melts flat.)
    glassT = snapNow ? glassTo : glassT + (glassTo - glassT) * (1 - Math.exp(-real / 0.012));
    if (glassTo > 1e4) { glassTo -= 1e4 - (1e4 % TAU); glassT = glassTo; }
    {
      const on = hatMode === 2 ? 1 : 0, ga = sec.p1 + 0.35 * Math.sin(sec.p2);
      const gAmp = fol('glass', on * Math.min(1.4, (0.25 + 1.5 * hatLv) * hatG) * gHat * live, 0.25), gOpen = fol('glassOpen', hatOpenNow * hatOp, 0.12);
      V.uGlass.value.set(gAmp, glassT, 24 / hatSp, flowT * 0.9);
      V.uGlassN.value.set(Math.cos(ga), Math.sin(ga), fol('glassPos', 0.5 * Math.min(hx, hy) * Math.sin(TAU * (hatIdx % 8) / 8 + sec.p2), 0.05), hatSp * (0.3 + 0.5 * gOpen));
    }
    // (The shiver goes on a step with each hat, and idles between.)
    fineTo += real * 1.5 * (1 - 0.9 * X.cloudFreeze);
    fineT = snapNow ? fineTo : fineT + (fineTo - fineT) * (1 - Math.exp(-real / 0.07));
    if (fineTo > 1e4) { fineTo -= 1e4 - (1e4 % TAU); fineT = fineTo; }
    V.uFine.value.set(0.011 * (LB.hatShiver / 0.75) * hatLv * mot * Math.min(1.5, hatG) * (hatMode === 5 ? 0 : 1), fineT, 0);
    const stabV = fol('stab', Math.min(1.3, stab * gStab * live * pose.px_stab + 0.3 * X.ghostThrow * cEcho), 0.04);
    V.uStab.value = stabV;
    pose.skSide = skS; pose.skank = Math.min(1.3, skank * gSkank * live);
    V.uSkank.value.set(pose.skank, skS, 0.5 + 0.3 * skS);
    // (The skank's flare: the counter wash's hue on one side, its opposite on the other.)
    { const a = counterA + (skS > 0 ? Math.PI : 0); V.uSkankC.value.set(0.66, 0.2 * Math.cos(a), 0.2 * Math.sin(a)); }
    V.uOrgan.value.set(fol('organ', Math.min(1.2, organ * gOrgan * live), 0.12), flowT * 0.8, 0);
    // The light turns with the chord, the short way round.
    const lightT = hh(0, 13) * TAU + 1.9 * F.chordIndex + 1.5 * lightSpread + 0.02 * flowT;
    if (snapNow) lightAz = lightT;
    else { let d = (lightT - lightAz) % TAU; if (d > Math.PI) d -= TAU; if (d < -Math.PI) d += TAU; lightAz += d * (1 - Math.exp(-real / 0.3)); }
    V.uLight.value.set(Math.cos(lightAz), Math.sin(lightAz));

    // ---- where each visitor is, in the wet and for the bodies it takes hold of ----
    // (The high-pass wherever it stands: a hand on the Board's sweep lifts the liquid as the script's does.)
    const sweepV = Math.max(X.sweep, re1 * X.sweepNow * (1 - 0.5 * ten)) * fx1;
    const lift = fol('lift', c01(pose.px_lift + 0.5 * lvSigh + 0.6 * sweepV + 0.35 * bd1 + (Au.has ? 0.5 * Math.min(1.5, fd) * (Au.centroid - 0.45) * (0.4 + 0.6 * lead) : 0.25 * (N.bassPitch - 0.5)) + 0.25 * ten) - 0.15 * breath, 0.5);
    // The tune's height: its pitch where the sound can be heard and a tone stands out of it; else how bright the middle is.
    const heard = Au.has > 0 && Au.conf > 0.25 && fd > 0.05 && cVis > 0.05, yOf = semi => Math.max(-0.8, Math.min(0.8, -0.9 + 2.2 * semi / 39)) * hy;
    const melY = fol('melY', heard ? yOf(Au.semi) : cy + (0.16 + (Au.has ? 0.7 * (Au.centroid - 0.5) : 0.12 * Math.sin(flowT * 0.21))) * Math.min(1, hy / 0.5), heard ? 0.07 : 0.18);
    const P = A.uVisP.value, hornS = hh(3, 70) < 0.5 ? -1 : 1, sa = flowT * 1.1, orb = Math.min(0.33, 0.7 * hx);
    // (The lead is a stylus drawn through the water: across the frame and back every four bars, at the
    // tune's height, turning the painting round itself one way as it goes out and the other as it comes back.)
    const styPh = TAU * fs.barF / 4 + TAU * hh(4, 70);
    let styX = 0.78 * hx * Math.sin(styPh), styDir = Math.cos(styPh);
    // (Where the tune itself can be heard, it is the tune that draws: each new note takes the stylus on,
    // to the right as it goes up and to the left as it goes down, further for a leap; a held note
    // lingers and turns gently where it is. So the ribbon has the shape of the phrase. With nothing
    // to hear it crosses every four bars, as it did.)
    if (Au.has && re > 0) {
      if (snapNow) { styTo = styX; pose.styX = styX; styWas = styX; }
      if (heard && Au.noteAge === 0 && !snapNow) {
        const st = Math.max(-12, Math.min(12, Au.noteStep));
        styTo += (st === 0 ? 0.05 * (styTo > 0 ? -1 : 1) : (0.09 + 0.04 * Math.abs(st)) * (st > 0 ? 1 : -1)) * hx;
        // (At the frame's side it turns back.)
        const lim = 0.8 * hx; if (styTo > lim) styTo = 2 * lim - styTo; else if (styTo < -lim) styTo = -2 * lim - styTo;
      }
      styTo -= styTo * (1 - Math.exp(-real / 20));
      const sx = fol('styX', styTo + 0.03 * hx * Math.sin(flowT * 1.3), 0.13), vel = real > 0 && !snapNow ? (sx - styWas) / real : 0;
      styWas = sx;
      const sv = fol('styV', Math.max(-1, Math.min(1, vel / (0.7 * hx))), 0.12) + 0.3 * Math.sin(flowT * 0.9);
      styX += (sx - styX) * re1; styDir += (sv - styDir) * re1;
    }
    const leadW0 = heard ? c01(1.4 * lead) * c01(2 * Au.conf) : 0, styLv = Math.min(1.2, Math.max(lvMel, 0.7 * leadW0, 0.6 * tapeMel));
    P[0].set(styX, melY, 0.036, 0);
    // (The horn comes in from its flank toward the middle as it swells.)
    const hornIn = fol('hornIn', c01(lvHorn), 1.4);
    P[1].set(cx + hornS * (0.62 - 0.4 * hornIn) * hx, cy - 0.05 + 0.08 * Math.sin(flowT * 0.3), 0, 0);
    P[2].set(cx + orb * Math.cos(sa), cy + orb * Math.sin(sa) * Math.min(1.6, hy / 0.5), 0, 0);
    P[4].set(0, cy - 0.12 * hy + 0.4 * hy * Math.sin(flowT * 0.11), 0, 0);
    P[5].set(cx - 0.55 * hx * hornS * 0.6, cy + 0.1, 0, 0);
    twistU[0].set(styX, melY, fol('twist0', 0.75 * styLv * styDir * mot, 0.2), 1 / (0.17 * 0.17));
    if (touch.amt > 0.01 && lvSiren < 0.05) { twistU[1].set(touch.x, touch.y, fol('twist1', 0.9 * touch.amt * touch.dir * mot, 0.12), 1 / (0.16 * 0.16));
      if (touch.ink > 0) { deposit(5000001, touch.x, touch.y, 0.045, 0.35 * touch.ink, hr, hg, hb); touch.ink = 0; } }
    else twistU[1].set(P[2].x, P[2].y, fol('twist1', 0.85 * c01(lvSiren) * mot, 0.2), 1 / (0.2 * 0.2));
    touch.amt *= Math.exp(-real / 0.7); touch.ink = 0;
    // ---- a voice recording: an iris where the voice is, as wide as it is loud, and a ring on a syllable ----
    {
      // (How loud: the middle of the sound where it can be heard, else the strip's meter, else the script's word.)
      const loud = lvMic * (Au.has ? 0.35 + 0.9 * Math.max(Au.mid, Au.pres) : 0.8), was = pose.irisL || 0;
      const lv = fol('irisL', loud, loud > was ? 0.04 : 0.22), slow = fol('irisS', loud, 0.35);
      const I = V.uIris.value, R = V.uIrisR.value, Am = V.uIrisA.value;
      const rad = (0.07 + 0.15 * Math.min(1.2, lv)) * Math.min(1, hy / 0.5);
      I.set(P[5].x, P[5].y, rad, c01(1.6 * lv) * mot);
      // (A syllable: the loudness leaving its own slow average behind; where nothing can be heard, the eighth notes.)
      irisGap += real;
      const syl = Au.has || fresh ? lv - slow > 0.14 && irisGap > 0.17 : lvMic > 0.3 && Math.floor(fs.stepF / 2) !== irisStep;
      irisStep = Math.floor(fs.stepF / 2);
      if (snapNow) { irisR[0] = irisR[1] = irisR[2] = 9; irisGap = 0; }
      else if (syl && lvMic > 0.05) { irisN = (irisN + 1) % 3; irisR[irisN] = rad; irisA[irisN] = Math.min(1.2, 0.5 + lv) * mot; irisGap = 0; }
      for (let i = 0; i < 3; i++) { irisR[i] += 0.5 * real * (red ? 0.4 : 1); irisA[i] *= Math.exp(-real / 0.55); }
      R.set(irisR[0], irisR[1], irisR[2]); Am.set(irisA[0], irisA[1], irisA[2]);
    }
    // ---- the vocoder: eight bars of glass, each as open as its band (low to high across the frame) ----
    {
      const U = V.uVoc.value, on = fol('vocOn', c01(1.5 * lvVoc), lvVoc > (pose.vocOn || 0) ? 0.06 : 0.3);
      for (let i = 0; i < 8; i++) {
        let b;
        // (Eight bands of the sound itself, 90 Hz to 9 kHz: a bar for each. They were five, drawn out to eight.)
        // (Or, on the panel, of its meters: ten times a second, the same eight.)
        if (Au.b8Live) b = 0.2 + 1.1 * Au.b8[i];
        // (Nothing to hear with: the bars speak in turn, in time, each by its own count.)
        else b = 0.35 + 0.65 * Math.pow(0.5 + 0.5 * Math.sin(TAU * (fs.stepF / (2 + (i * 3) % 5)) + i * 2.4), 2);
        const to = on * c01(b), k = 'voc' + i;
        U[i] = fol(k, to, to > (pose[k] || 0) ? 0.03 : 0.14);
      }
      // (The Lab's Vocoder bars: every number of them a dial. At rest they are as they were.)
      const bs = LB.barsAmt === undefined ? 1 : LB.barsAmt;
      V.uVocK.value.set(Math.min(1.3, on * mot * bs), flowT * 0.6, cy);
      V.uVocP.value.set(LB.barsCount, LB.barsSway, 1 / Math.max(0.2, LB.barsWidth), LB.barsHeight);
      V.uVocQ.value.set(LB.barsBend, LB.barsHue, LB.barsRim, LB.barsSoft);
      // (Their walk across the frame: so many bars a second, one way; the band a bar reads goes with where it stands.)
      barsT = (barsT + real * run * LB.barsDrift) % 64; V.uVocR.value = red ? 0 : barsT;
    }
    // ---- the rising wash into a drop: a tide's front, from under the frame to its top over the build,
    // narrower as the drop nears; on the drop it breaks (runs out over the top, wilder, and is gone) ----
    {
      const T = V.uTide.value, p = Math.pow(c01(F.buildTension), 0.476);
      // (As strong as the riser is: the desk's dial where it says, the sigh's strip where that is heard.)
      const riser = 0.55 + 0.45 * c01(Math.max(1.5 * (D.riser || 0), fresh ? 2 * now('sigh') : 0));
      if (p > 0 && !F.fakeHold) {
        tideY = -hy - 0.12 + (1.8 * hy + 0.12) * p; tideA = smooth(p * 5) * riser * live * fx1; tideW = 0.2 - 0.13 * p; tideAt = 0; tideYb = tideY;
        T.set(tideY, tideA * mot, tideW, 1 + 0.6 * p);
      } else if (F.fakeHold && re > 0 && tideA > 0 && !snapNow) {
        // (A fakeout: on the downbeat that was promised the front flashes open to the top, and snaps
        // back down and stands there, narrow, while the band stays out. The true return breaks it.)
        const t = F.fakeSecs, up = smooth(t / 0.15), dn = smooth((t - 0.15) / 0.32);
        tideY = tideYb + (hy + 0.12 - tideYb) * up + (-0.55 * hy - hy - 0.12) * dn; tideW = 0.07 + 0.12 * up * (1 - dn); tideAt = 0;
        T.set(tideY, tideA * mot, tideW, 1.6 + 3.5 * up * (1 - dn));
      } else {
        // (After it: the front goes on up and out in two thirds of a second, breaking as it goes.)
        tideAt = snapNow ? 9 : tideAt + real;
        const b = c01(tideAt / 0.65), br = ds < 2 ? 1 : 0.3;
        T.set(tideY + (hy + 0.4 - tideY) * smooth(b), tideA * (1 - smooth(b)) * mot, tideW + 0.1 * b, 1.6 + 4 * br * Math.sin(Math.PI * b));
        if (b >= 1) tideA = 0;
      }
    }

    // ---- the currents: what the topology asks of the three waves and the two eddies, glided to ----
    // (All of it slowly: the paint is carried along these for four seconds, and a current that jumped would tear it.)
    {
      const rev = fol('rev', D.reverse > 0.05 && lvMic > 0.15 && re > 0 ? -1 : 1, 0.6);
      const frz = X.cloudFreeze, spd = rev * fol('flowA', 0.042 * cm * (0.5 + 0.65 * mel + 0.5 * c01(hold) + 0.25 * (busy - 0.5)) * (1 - 0.8 * frz) * (red ? 0 : 1), 0.5);
      const shearA = fol('strainA', sec.strainA + 0.5 * Math.PI * (F.chordIndex % 2) + 0.4 * F.chordTurn, 0.8), flipS = fol('flipS', F.flip > 0.5 ? -1 : 1, 0.7), swing = fol('swing', 0.45 * F.chordTurn + 0.25 * Math.sin(TAU * fs.phrase8Phase), 0.8);
      const v1x = fol('v1x', bodies[4].x, 1.5), v1y = fol('v1y', bodies[4].y, 1.5), T = flowTo, t = topoNow, rs = sec.rot < 0 ? -1 : 1;
      // wave i: [angle, how many across, speed] at 3i; eddy j: [1/r2, round, outward] at 9 + 3j.
      if (t === 0) { T[0] = shearA; T[1] = 2.6; T[2] = 1; T[3] = shearA + 0.3; T[4] = 4.3; T[5] = -0.55; T[6] = shearA + 1.571; T[7] = 1.4; T[8] = 0.3; T[9] = 5; T[10] = 0; T[11] = 0; T[12] = 5; T[13] = 0; T[14] = 0; }
      else if (t === 1) { T[0] = shearA; T[1] = 2.2; T[2] = 0.25; T[3] = shearA + 1.1; T[4] = 3.4; T[5] = 0.2; T[6] = shearA + 2.1; T[7] = 1.4; T[8] = 0.15; T[9] = 4.6; T[10] = 8.5 * rs; T[11] = 0; T[12] = 5.5; T[13] = -8.5 * rs; T[14] = 0; }
      else if (t === 2) { T[0] = shearA; T[1] = 2.4; T[2] = 0.3; T[3] = shearA + 1.3; T[4] = 3.1; T[5] = -0.22; T[6] = shearA + 2.4; T[7] = 1.5; T[8] = 0.15; T[9] = 4; T[10] = 1.6 * rs; T[11] = 5.2; T[12] = 0.55; T[13] = -0.8 * rs; T[14] = -1.5; }
      else if (t === 3) { T[0] = 0.785 + swing; T[1] = 2.8; T[2] = 0.85 * flipS; T[3] = -0.785 + swing; T[4] = 2.8; T[5] = 0.85 * flipS; T[6] = swing; T[7] = 1.2; T[8] = 0.25; T[9] = 5; T[10] = 0; T[11] = 0; T[12] = 5; T[13] = 0; T[14] = 0; }
      else if (t === 4) { T[0] = shearA; T[1] = 2.4; T[2] = 0.45; T[3] = shearA + 1.571; T[4] = 2.4; T[5] = 0.3; T[6] = shearA + 0.8; T[7] = 1.3; T[8] = 0.15; T[9] = 1.6; T[10] = 3.2 * rs; T[11] = 0; T[12] = 0.6; T[13] = 0; T[14] = -1.3; }
      // THERMAL COLUMNS: a pan of liquid heated from below. Plumes that rise and columns that sink beside
      // them, side by side across the frame (a wave whose crests stand upright runs up in one and down in
      // the next), a wider pair under them, and a slow drift across their tops. The bodies ride them up.
      else if (t === 5) { T[0] = 0.12 * swing; T[1] = 3.3; T[2] = 1.5; T[3] = 0.1 - 0.12 * swing; T[4] = 1.7; T[5] = 0.7; T[6] = 1.571; T[7] = 1.3; T[8] = 0.3 * flipS; T[9] = 5; T[10] = 0; T[11] = 0; T[12] = 5; T[13] = 0; T[14] = 0; }
      // SPIRAL SHEAR: the whole dish turning, the middle faster than the rim, and drawn slowly inward, so
      // that a trail is wound into an arm.
      else { T[0] = shearA; T[1] = 2.2; T[2] = 0.15; T[3] = shearA + 1.571; T[4] = 2.8; T[5] = 0.12; T[6] = shearA + 0.8; T[7] = 1.3; T[8] = 0.1; T[9] = 1.1; T[10] = 5.5 * rs * flipS; T[11] = -0.5; T[12] = 7; T[13] = 7 * rs * flipS; T[14] = 0; }
      const kf = snapNow || topoWas < 0 ? 1 : 1 - Math.exp(-real / 1.7);
      topoWas = topoNow;
      for (let i = 0; i < 15; i++) flowP[i] += (T[i] - flowP[i]) * kf;
      // (A new track's plate comes in along the first river's way; the same track painted again wells up from the deep.)
      if (fading) V.uMixD.value.set(-Math.sin(flowP[0]), Math.cos(flowP[0]), 0.42 / Math.max(hx, hy), sweepTo);
      for (let i = 0; i < 3; i++) { const a = flowP[i * 3], kk = flowP[i * 3 + 1]; waveU[i].set(kk * Math.cos(a), kk * Math.sin(a), spd * flowP[i * 3 + 2] / Math.max(1, kk), [0.21, -0.17, 0.13][i] * warpT + TAU * hh(i, 62)); }
      // (The first eddy is where the bass's heavy body is, slowly; the second where the chord's is, or the middle of the frame for a drain.)
      // (Each eddy's place is glided to as its strength is: a change of topology never moves one at a stroke.)
      { const mid0 = t === 4 || t === 6, mid1 = t === 2 || t === 4 || t === 6;
        vortU[0].set(fol('vx0', mid0 ? cx : pose.ox, 1.2), fol('vy0', mid0 ? cy : pose.oy, 1.2), flowP[9], spd * flowP[10]); vortK[0].x = spd * flowP[11];
        vortU[1].set(fol('vx1', mid1 ? cx : v1x, 1.2), fol('vy1', mid1 ? cy : v1y, 1.2), flowP[12], spd * flowP[13]); vortK[1].x = spd * flowP[14]; }
      // (The plate is carried at under half the currents' speed, and the wet at all of it: the plate is two
      // readings laid over each other, and carried further they are seen as two.)
      V.uFlowA.value = red ? 0 : 0.42; A.uFlowK.value = 1.2 * (1 - 0.95 * frz);
      // The filaments: finer, and in the tune's time.
      filU.set(0.0105 * cm * mot * (0.4 + 0.9 * mel + 0.8 * growl + (Au.has ? 0.4 * Math.min(1.5, fd) * Au.pres : 0)) * (1 - 0.7 * frz), 0.8 * filT, 0.63 * filT + 1.7, 0.02 * cm * (0.3 + mel + growl) * (1 - 0.95 * frz) * (red ? 0 : 1));
      // The fold: his dial, or the kaleido topology by itself (the more the louder the passage; a breakdown unfolds it).
      const kalTo = Math.max(LB.kaleido, pose.px_fold * Math.max(F.peak, 0.4 * c01(fs.dyn - 0.6) / 0.4) * (1 - F.inBreakdown), LB.flowTopo === 'auto' || LB.flowTopo === 'kaleido' ? (t === 4 ? (0.72 + 0.28 * Math.max(F.peak, c01(dw * Math.exp(-ds / 6)))) * (1 - 0.85 * F.inBreakdown * (1 - ten)) * (1 - washed) : 0) : 0) * (red ? 0 : 1);
      const kal = fol('kal', kalTo, kalTo > pose.kal ? 1.6 : 2.4);
      kalAng = sec.p1 * 0.5 + 0.03 * flowT;
      // (Which fold: the Lab's, or the section's own. A rosette of three or six, or the mirror as it was; one
      // is never changed for the other while it is up.)
      const fWant = LB.foldSym === undefined || LB.foldSym === 'auto' ? sec.fold : FOLD_I[LB.foldSym] || 0;
      if (kal < 0.02 || snapNow) foldNow = fWant;
      V.uKal.value.set(kal < 0.004 || foldNow ? 3 : (1 - smooth(kal)) * (Math.max(hx, hy) + 0.5), flowT * 0.05, Math.cos(kalAng), Math.sin(kalAng));
      V.uKalP.value.set(foldNow || 3, foldNow ? smooth(kal) : 0, kalAng, 0.5 * Math.PI / (foldNow || 3) + 0.25 * Math.sin(0.11 * flowT));
      tel.kaleido = kal;
    }

    // ---- the bodies: a lamp's wax ----
    // Warm below the line and cooling above it, so they rise and sink and
    // never settle; carried by the currents; kept apart where two would
    // sit on each other; and each visitor takes hold of one or two.
    for (let i = 0; i < NB; i++) bodies[i].tk = 0;
    if (lvMel > 0.02) { steer(2, styX, melY, 1.5 * lvMel); steer(3, 0.78 * hx * Math.sin(styPh - 0.9), melY - 0.1, 1.1 * lvMel); }
    if (lvSiren > 0.02) steer(3, P[2].x, P[2].y, 1.8 * lvSiren);
    if (lvHorn > 0.02) steer(4, P[1].x - hornS * 0.1, P[1].y, 1.3 * lvHorn);
    if (lvVoice > 0.02) steer(5, P[5].x, P[5].y, 1.1 * lvVoice);
    if (tapeMel > 0.02) steer(2, styX, cy + 0.2 * hy, tapeMel);
    // The tease: the next track's hook, heard over the last bars of this one's way out. A ribbon of ink
    // in a colour from the far side of the wheel, drawn across the frame; and the whole wet lets go of
    // the plate's hue while it plays (above), so that what is coming is seen in what is leaving.
    if (teaseK > 0.01) {
      const tv = F.teaseVoice, lvT = teaseK * (fresh && S[tv] !== undefined ? 0.3 + 0.7 * now(tv) : 0.65 + 0.35 * Math.sin(TAU * fs.stepF / 4)) * live * Math.min(1, cVis);
      const a = heartA + hue + 2.6, tx = 0.72 * hx * Math.sin(TAU * fs.barF / 2 + 1.3), ty = cy + 0.5 * hy * Math.sin(TAU * fs.barF * 0.75);
      labRgb(0.74, 0.25 * Math.cos(a), 0.25 * Math.sin(a), teaseC, 0);
      deposit(4000001, tx, ty, 0.04, 3.2 * lvT * real, teaseC[0], teaseC[1], teaseC[2]);
      steer(5, tx, ty, 1.2 * lvT);
    }
    // (A chord's turn turns the drift; a flip turns it back the other way.)
    const turnTo = (F.flip > 0.5 ? -1 : 1) * (1 + 1.6 * F.chordTurn + 0.6 * F.chordApproach);
    circ = fol('turn', turnTo, 0.4);
    // The section's own strain (in along one axis, out along the other),
    // beside the topology's currents, which carry the bodies as they carry the paint.
    const sA = pose.strainA, c2 = Math.cos(2 * sA), s2 = Math.sin(2 * sA), rotK = sec.rot * circ * 0.5;
    // ---- pitch: each body's note calls it to a place, and turns its colour ----
    const hold1 = c01(hold), kN = red ? 0 : Math.min(1.3, 0.6 + 0.6 * K.motion) * pa, bF = fifths(N.bassSemi);
    const bx = 0.8 * hx * bF, by = hy * (-0.74 + 1.05 * N.bassPitch);
    if (N.bassStep !== bassStepWas) { bassStepWas = N.bassStep; prevBX = curBX; prevBY = curBY; }
    curBX = bx; curBY = by;
    call(0, bx, by, 0.85 * hold1 * kN, 0.13, 0.9 * bF * hold1 * pa);
    call(1, prevBX, prevBY, 0.5 * hold1 * kN, 0.3, 0.5 * bF * hold1 * pa);
    const root12 = sc ? sc.root || 0 : 0, leadW = heard ? c01(1.4 * lead) * c01(2 * Au.conf) : 0, tuneHue = heard ? 0.9 * fifths(Au.note + 9 - root12) * c01(0.3 + lead) * pa : 0;
    call(2, bodies[2].x, melY, 0.8 * leadW * kN, 0.08, tuneHue);
    call(3, bodies[3].x, melY - 0.12 * hy, 0.5 * leadW * kN, 0.3, 0.7 * tuneHue);
    const crt = ((Math.round(F.chordRoot) % 12) + 12) % 12, cF = fifths(F.chordRoot), chordW = (0.35 + 0.3 * chordE) * kN * Math.min(1, Math.max(cStab, cSkank, cOrgan));
    call(4, 0.62 * hx * cF + 0.12 * hx, hy * (-0.08 + 0.6 * crt / 11), chordW, 0.5, 0.75 * cF * pa);
    call(5, 0.62 * hx * fifths(F.chordRoot + F.chordSpan) - 0.12 * hx, hy * (0.22 + 0.5 * crt / 11), chordW, 0.7, 0.75 * fifths(F.chordRoot + F.chordSpan) * pa);
    const hollow = fol('hollow', F.hollow, 0.5);
    const dtb = red ? 0 : Math.min(0.05, real) * run * rate;
    const burst = Math.min(1, stabNew) * gStab * live;
    const lensK = Math.min(1.35, 0.5 + 0.55 * K.motion) * LB.bodyLens / 1.2 * (1 + 0.15 * A2 + 0.1 * A3);
    for (let i = 0; i < NB; i++) {
      const b = bodies[i], heavy = i < 2;
      if (snapNow) { b.vx = b.vy = 0; }
      // The line it floats at: the heavy ones low, riding the bass's pitch; all of them up with the lift.
      const eq = hy * ((heavy ? -0.5 + 0.7 * (N.bassPitch - 0.5) * bassK : 0.05) + 0.7 * lift - 0.24 * halfK);
      const want = c01(0.5 - (b.y - eq) / (0.55 * hy));
      let ax = 0, ay = 0;
      b.heat += (want - b.heat) * (1 - Math.exp(-dtb * (heavy ? 0.28 : 0.42)));
      // What the music warms: a stab two of them, the organ all of them (they rise with it), the horn the
      // ones it crosses, a visitor the ones it holds.
      if (i >= 4) b.heat = Math.min(1, b.heat + 0.55 * burst);
      const hornNear = lvHorn > 0.02 ? lvHorn * Math.exp(-((b.x - P[1].x) * (b.x - P[1].x) + (b.y - P[1].y) * (b.y - P[1].y)) / 0.2) : 0;
      const warm = Math.max(Math.min(1, b.tk) * 0.9, 0.8 * hornNear) + 0.4 * pose.organ;
      if (warm > b.heat) b.heat += (warm - b.heat) * (1 - Math.exp(-real * 2));
      ay += (b.heat - 0.5) * (heavy ? 0.12 : 0.2) + 0.05 * pose.organ;
      const ux = b.x / Math.max(0.5, hx), uy = b.y / Math.max(0.5, hy);
      ax += -uy * rotK + (c2 * ux + s2 * uy) * sec.strain * 0.6; ay += ux * rotK + (s2 * ux - c2 * uy) * sec.strain * 0.6;
      // (The currents carry it: a drag toward the water's own speed there.)
      flowAt(b.x, b.y);
      ax += 1.4 * flowOut[0]; ay += 1.4 * flowOut[1];
      // (Its home in this section: the next one has another.)
      ax -= (b.x - homes[i * 2] * 1.45 * hx) * 0.075;
      if (!heavy) ay -= (b.y - homes[i * 2 + 1] * 1.3 * hy) * 0.04;
      if (b.tk > 0) { ax += (b.tx - b.x) * 0.9 * b.tk; ay += (b.ty - b.y) * 0.9 * b.tk; }
      for (let j = 0; j < NB; j++) {
        if (j === i) continue;
        const o = bodies[j], dx = b.x - o.x, dy = b.y - o.y, dd = Math.sqrt(dx * dx + dy * dy) + 1e-4, reach = 0.75 * (b.r + o.r);
        if (dd < reach) { const f = 0.22 * (1 - dd / reach) / dd; ax += dx * f; ay += dy * f; }
      }
      const wxl = hx + 0.1, wyl = hy + 0.12;
      if (b.x > wxl) ax -= (b.x - wxl) * 3; else if (b.x < -wxl) ax -= (b.x + wxl) * 3;
      if (b.y > wyl) ay -= (b.y - wyl) * 3; else if (b.y < -wyl) ay -= (b.y + wyl) * 3;
      b.vx += ax * dtb; b.vy += ay * dtb;
      const dmp = Math.exp(-dtb * (1.1 + 1.2 * Math.min(1, b.tk)));
      b.vx *= dmp; b.vy *= dmp;
      b.x += b.vx * dtb; b.y += b.vy * dtb;
      // How big: the heavy ones swell with the held bass; every one heaves on the kick; the horn swells the ones it crosses.
      const rTo = BODY_R[i] * (1 + (heavy ? 0.3 * hold : 0.1 * mel + 0.12 * Math.min(1, b.tk)) + 0.1 * lvSigh + 0.22 * hornNear + 0.14 * halfK) * (1 - 0.3 * hollow) * (1 - 0.25 * arrK) * (1 - 0.1 * A1);
      b.r += (rTo - b.r) * (snapNow ? 1 : 1 - Math.exp(-real / 0.12));
      const r = b.r * (1 + 0.1 * kickNow - 0.05 * crouch), app = run * rate;
      // In the music's own time: toward its note's place, and what the hits have shoved it (which it comes back from).
      {
        const gw = b.gw * (1 - 0.7 * Math.min(1, b.tk)), kn = snapNow ? 1 : 1 - Math.exp(-real / b.gt), kj = snapNow ? 0 : Math.exp(-real / (0.42 * (1 + 3.5 * fs.swing * re1))), ks = snapNow ? 1 : 1 - Math.exp(-real / 0.055);
        b.nx += ((b.gx - b.x) * gw - b.nx) * kn; b.ny += ((b.gy - b.y) * gw - b.ny) * kn;
        b.jx = Math.max(-0.25, Math.min(0.25, b.jx * kj)); b.jy = Math.max(-0.25, Math.min(0.25, b.jy * kj));
        b.sx += (b.jx - b.sx) * ks; b.sy += (b.jy - b.sy) * ks;
        b.hue += (b.hueTo - b.hue) * (snapNow ? 1 : 1 - Math.exp(-real / 0.15));
      }
      blobU[i].set(b.x + b.nx + b.sx, b.y + b.ny + b.sy, 1 / (r * r), b.heat);
      V.uBlobH.value[i] = b.hue * LB.hueTurn;
      // (What it carries, as fast as it is seen to go; its lens; and drawn out tall as it rises.)
      blobV[i].set(b.vx * app, b.vy * app, (heavy ? 0.3 + 0.14 * hold : 0.27 + 0.1 * Math.min(1, b.tk)) * lensK * (1 + 0.3 * halfK), (1 + Math.min(0.45, 4 * Math.abs(b.vy) * app)) * (1 - 0.24 * halfK));
    }
    // The kick's ring leaves the heaviest body, wherever it has drifted to
    // (followed slowly: a ring does not slide). Never a fixed place.
    origin.set(fol('ox', bodies[0].x, 0.8), fol('oy', bodies[0].y, 0.8));
    // (The pump: the bodies duck on the kick and breathe back, where the desk's pump ducks the chords.)
    V.uBody.value = fol('body', (0.75 + 0.35 * mel + 0.2 * c01(hold)) * (1 - 0.4 * washed) * (1 - 0.35 * hollow) * (1 - 0.55 * arrK) * LB.bodyVis, 0.5) * (1 - 0.32 * D.pump * re1 * Math.min(1, kickAll));

    // ---- spring, and the master strip ----
    const spr = Math.max(X.springStrike, fresh ? c01((S.spring - 0.3) * 1.6) : 0) * live * fx1;
    V.uSpring.value.set(fol('spring', spr, spr > pose.spring ? 0.01 : 0.25), flowT * 26 + fs.rel * 8, 0);
    V.uSweep.value = fol('sweep', sweepV, 0.12);
    V.uFrost.value = fol('frost', X.cloudFreeze, 0.3);
    // (The chop gates on the sixteenth, eight times a second at 120: followed slowly, it breathes.)
    V.uChop.value.set(fol('chop', X.spaceChop * fx1, 0.09), flowT * 0.7, 0);
    V.uBreath.value = breath; V.uOuter.value = fol('outer', 0.55 * breath + 0.3 * F.fakeHold + 0.3 * recK + 0.2 * bd1, 0.12);
    V.uFake.value = F.fakeHold > 0 && F.fakeSecs < 4 ? 0.9 * (1 - Math.exp(-F.fakeSecs / 0.02)) * Math.exp(-F.fakeSecs / 0.35) : 0;
    // (The limiter working: the whole picture a little hotter.)
    const lim = fol('lim', L.limiterGr, 0.2);
    V.uHeart.value = fol('heart', 0.6 * ten + 0.25 * F.peak + 0.3 * dw * Math.exp(-ds / 1.5) + 0.05 * mel + 0.12 * lim, 0.1);
    V.uSat.value = fol('sat', (1 - 0.18 * F.inBreakdown * (1 - ten)) * (1 + 0.2 * ten) * (1 - 0.4 * washed) * (1 - 0.3 * F.airlockVoid) * (1 - 0.15 * X.recede) * (1 + 0.18 * lim) * (1 + 0.16 * bd1), 0.4) * LB.chroma * (1 - 0.1 * D.pump * re1 * Math.min(1, kickAll));
    V.uCon.value = LB.contrast * (1 - 0.2 * washed) * (1 + 0.18 * bd2 + 0.1 * halfK + 0.15 * ghoK + 0.07 * A3 + 0.08 * night) * (1 - 0.12 * arrK);
    V.uRelief.value = fol('relief', (1 - 0.6 * F.inBreakdown * (1 - ten) * (1 - bd2)) * (1 - 0.5 * washed) * (1 - 0.5 * arrK) + 0.5 * ten + 0.4 * bd2 + 0.3 * halfK + 0.3 * A3, 0.4);
    // The ghost throw mutes the dry and leaves the wet; the return opens the wet.
    // (The ghost throw, plainly: the dry plate drops to velvet and only the echo's ghost is left standing. A stripped breakdown the same, less far.)
    V.uDry.value = fol('dry', (1 - 0.35 * X.ghostThrow - 0.3 * ghoK) * (1 - 0.05 * third) * (1 - 0.25 * washed) * (1 - 0.12 * X.recede) * (1 - 0.38 * bd2) * (1 - 0.1 * bd1), 0.08);
    V.uWet.value = fol('wet', (0.78 - 0.16 * A1 + 0.08 * A2 + 0.1 * A3 + 0.2 * third + 0.5 * X.ghostThrow + 0.45 * ghoK + 0.55 * bd2 + 0.35 * dw * Math.exp(-ds / 4) + 0.3 * washed) * (fresh ? 0.5 + 0.6 * Math.min(1, pres.echo + pres.chamber) : 1), 0.1) * LB.wetMix / 0.75;
    V.uWetMode.value = WET_I[LB.wetBlend] || 0;
    // Never to black: the breath dims the plate, the airlock leaves its colour.
    V.uGain.value = fol('gain', (1 - 0.4 * F.arrive * F.arrive * (1 - re1 * c01(3 * F.mixIn))) * (1 - 0.25 * breath) * (1 - 0.55 * F.airlockVoid) * (0.55 + 0.45 * live) * (0.68 + 0.17 * fs.dyn), 0.1);
    // (As sharp as it was painted until the softness dial is past its middle: his best look was with it all the way down.)
    V.uLod.value = 3 * (1 - LB.plateSharp) + 3.2 * Math.max(0, K.soft - 0.5) + 1.2 * washed + 0.6 * F.inBreakdown * (1 - ten) * (1 - bd2);
    V.uGran.value = granBase * LB.grain * (0.7 + 0.3 * Math.min(1.5, K.detail)) * (1 + 0.25 * A1);
    V.uMove.value = red || K.flat ? 0 : 1;
    if (K.flat) { V.uBody.value = 0; V.uWet.value = 0; V.uKR.value.y = 0; }
    // The desk's own effects: the chorus and the phaser drift the colour along the rims; the ring and the
    // resonator stand the wet in soft rings; the tunnel draws the wet inward.
    V.uIrid.value.set(fol('irid', 0.55 * D.chorus * fx1, 0.4), flowT * 1.1);
    // ---- the optical bench (VISUALIZER_NEXT_STEPS.md, 6): caustics, the second light, the crisp wet ----
    V.uCaus.value.set(red ? 0 : 0.55 * (LB.caustics === undefined ? 1 : LB.caustics) * (1 + 0.2 * A2 + 0.1 * A3), 0.8 * (LB.rimLight === undefined ? 1 : LB.rimLight) * Math.min(1.5, V.uBody.value) * (1 + 0.3 * A3),
      fol('crisp', Math.min(1, inkK) * c01(1 - A.uDiff.value / 0.06) * (1 - X.cloudFreeze), 0.4));
    // ---- the piece of glass this section has, if it has one: drifting, and flat whenever the vocoder's
    // bars, the iris, the tide or a fold has the stage, or the band is out ----
    { const want = (LB.glassPiece === undefined ? 1 : LB.glassPiece) * (sec.glass && !K.pin ? 1 : 0) * (1 - c01(2 * Math.max(V.uVocK.value.x, V.uIris.value.w, V.uTide.value.y, pose.kal))) * (1 - F.inBreakdown) * (1 - washed) * live * (red ? 0 : 1);
      const ga = fol('gpA', Math.min(1.3, want), want > pose.gpA ? 2.5 : 0.7), G1 = V.uGP.value, G2 = V.uGQ.value, t = 0.045 * flowT + sec.gPh;
      if (sec.glass === 2) { G1.set(cx + 0.55 * hx * Math.sin(t), cy + 0.5 * hy * Math.sin(1.3 * t + 1), 1, 0); G2.set(1 / (0.3 * Math.min(1, hy / 0.5)), 1 / (0.3 * Math.min(1, hy / 0.5)), ga, 1); }
      else { const a = sec.gPh + 0.25 * Math.sin(0.7 * t); G1.set(0.75 * hx * Math.sin(t) * Math.cos(a), 0.75 * hx * Math.sin(t) * Math.sin(a) * hy / hx, Math.cos(a), Math.sin(a)); G2.set(1 / (0.26 * Math.min(1, hx / 0.8)), 0, ga, 0); } }
    // ---- the surface it is all seen through (the Lab's): liquid glass as it was, a wet lithograph, a fluted lens ----
    { const sm = LB.surface === 'litho' ? 1 : LB.surface === 'fluted' ? 2 : 0;
      V.uSurf.value.set(sm, sm === 2 ? (red ? 0.3 : 0.45 + 0.75 * fol('surfE', c01(0.5 * fs.dyn + 0.5 * F.peak + 0.4 * ten), 1.2)) : 1, 0.12 * flowT, 0); }
    V.uRingK.value.set(fol('ring', (0.3 * Math.max(D.ring, 0.7 * D.metal) + pose.px_rings) * fx1, 0.4), flowT * 4);

    // ---- the wet's physics: how fast it is carried, how long it stays, how far it spreads ----
    const frz = X.cloudFreeze, runaway = X.runaway * Math.min(1, cEcho), smear = fol('smear', X.smear, 0.3);
    shared.uVel.value = 0.11 * run * (1 + 0.8 * ten + 0.3 * F.peak + 0.9 * smear + 0.5 * mel) * (1 - 0.95 * frz);
    shared.uCurl.value = 0.5 * runaway * run * (1 - frz);
    A.uCarry.value = 0.8 * (1 - 0.95 * frz);
    A.uTunnel.value = fol('tunnel', (0.2 * D.tunnel + pose.px_tunnel) * fx1, 0.5) * run * (1 - frz);
    // (How long it stays: the echo's own feedback, where the desk says; 1 at its resting 0.55. And the Lab's.)
    const stay = 1 / ((1.0 + 0.5 * third + (fresh ? 1.6 * Math.min(1, pres.echo) : 0.8 * X.echoThrow)) * (0.6 + 0.73 * D.echoFb) * LB.wetDecay / 1.1);
    // (A way out into the next track: the trails are drawn out longer, further the more the mix throws into its echo.)
    const keepRate = (stay + (1 / 24.5 - stay) * c01(runaway)) * (1 - 0.6 * washed) * (1 - 0.97 * frz) * (1 - 0.7 * breath) * (1 - mixo * (0.3 + 0.35 * D.mixEcho));
    A.uKeep.value = Math.exp(-keepRate / paint.rate);
    // (How far it spreads each step: hardly at all, so that a trail stays a
    // trail and is folded by the currents as ink on water is. It turns to
    // mist only where the music does: the chamber well up, the cloud, a
    // breakdown, the wash, a smear; or the softness dial past its middle.)
    A.uDiff.value = fol('diff', c01(LB.wetDiff + pose.px_mist + 0.2 * Math.max(0, K.soft - 0.5) + (fresh ? 0.4 * Math.max(0, Math.min(1, pres.chamber) - 0.45) : 0) + 0.3 * D.cloud + 0.45 * washed + 0.3 * F.inBreakdown * (1 - ten) * (1 - bd2) + 0.25 * bd0 + 0.2 * recK + 0.3 * smear) * (1 - frz) * (1 - 0.9 * ghoK), 0.3);
    // (Old pigment cools toward the counter wash, slowly: quickly, a warm ink went through grey on its way.)
    A.uCoolK.value = (1 - Math.exp(-1 / 5 / paint.rate)) * (1 - frz);
    A.uAsp.value = aspect;
    // (What draws the wet up or down, beside the currents: the tape brake pulls it down as the tape
    // slows, and the snap lets it spring back; a filtered breakdown floats it; a cloud pitched up
    // rises and one pitched down sinks.)
    { const snap = X.brakeSnap * re1;
      A.uPanV.value.y += -0.2 * X.tapeBrake * re1 + 0.45 * snap * Math.sin(Math.min(Math.PI, snap * 3.6)) + 0.035 * bd1 + 0.05 * D.cloudPitch * c01(3 * D.cloud) * re1 * (1 - frz);
      if (snap > 0.5 && snapWas <= 0.5 && !snapNow) for (let b = 0; b < NB; b++) shove(b, 0, 0.09);
      snapWas = snap; }
    // The visitors' ink (brighter where the sound itself is bright just now).
    const pr = Au.has ? 0.75 + 0.5 * Au.pres : 1;
    vis[0] = fol('vis0', styLv * pr, 0.12); vis[1] = fol('vis1', lvHorn * pr, 0.15); vis[2] = fol('vis2', lvSiren * pr, 0.12);
    const lvPerc = Math.max(Vs.perc * (0.3 + 0.7 * N.hatShimmer), now('perc')) * live * cVis;
    vis[3] = fol('vis3', lvPerc, 0.05); vis[4] = fol('vis4', lvSigh, 0.4);
    vis[5] = fol('vis5', lvVoice, 0.2);
    A.uPercSeed.value = Math.floor(fs.stepF / 2) % 64;
    // The hand drums: a cluster of dimples where the second heavy body is, a new one each time they
    // speak (their strip's meter rising where there are meters; the eighth notes where there are not).
    { const pv = now('perc'), st2 = Math.floor(fs.stepF / 2), hit = lvPerc > 0.12 && percAge > 0.16 && (fresh ? pv > 0.25 && pv > percWas + 0.04 : st2 !== percStep && N.hatShimmer > 0.5);
      percWas += (pv - percWas) * (1 - Math.exp(-real / 0.08)); percStep = st2; percAge = snapNow ? 9 : percAge + real;
      if (hit && !snapNow && re > 0) { percAge = 0; percX = bodies[1].x + 0.5 * hx * (rand() - 0.5); percY = bodies[1].y + 0.28 * hy + 0.3 * hy * (rand() - 0.5); }
      const on = re > 0 && percAge < 1.2;
      V.uPerc.value.set(percX, percY, percAge, on ? Math.min(1.2, 0.4 + lvPerc) * (1 - Math.exp(-percAge / 0.015)) * Math.exp(-percAge / 0.3) * re1 * mot : 0);
      P[3].set(percX, percY, percAge, on ? 1 : 0); }

    // ---- the sparks the rest of the music throws ----
    if (!snapNow && live > 0.3) {
      // The hand drums: warm motes rising off the heavy body, on the hats' own pulse.
      if (lvPerc > 0.25 && percAt > 0.11 && (N.hatShimmer > 0.85 || now('perc') > 0.6)) { percAt = 0; throwSparks(Math.round(2 * dens), bodies[1].x, bodies[1].y + 0.5 * bodies[1].r, 0.16, false, 3, 0.8, mode, 0.05); }
      // A struck spring: a scatter of small ones across the middle.
      if (spr > 0.5 && sprWas <= 0.5) for (let j = 0; j < Math.round(9 * dens); j++) throwSparks(1, (rand() - 0.5) * 1.6 * hx, cy + (rand() - 0.5) * 0.7 * hy, 0.02, true, 0, 0.7, mode === 'mix' ? 'motes' : mode, 0);
      // The return: a slow veil of them, rising and spreading. (Not a burst.)
      if (ds < 0.25 && dropWas >= 0.25 && dw > 0.3) for (let j = 0; j < Math.round(20 * dens * dw); j++) throwSparks(1, origin.x + (rand() - 0.5) * 1.4 * hx, origin.y + (rand() - 0.5) * 0.9 * hy, 0.03, false, j % 4, 0.75, mode, 0.03);
      // What the score did not know of, heard in the sound itself: something
      // bright at the top with no hat scored for it, and a new note in the middle.
      // (The first falls as a hat does, where the figure is now, and is a cut or a ripple or shards as one is.)
      if (Au.has && fd * Au.airFlux > 0.8 && Au.air > 0.45 && airAt > 0.14 && gHat > 0.05) {
        airAt = 0; hatIdx++;
        const x = walkX(fs.stepF), y = walkY(fs.stepF), a = airDrops[airN++ % 2];
        a.x = x; a.y = y; a.age = 0; a.amp = 0.85; a.step = fs.stepF;
        fineTo += 1.3; glassTo += 1.9;
        if (hatMode === 3) throwShards(x, y, walkA(fs.stepF), false, 0.6 * gHat, 2, hatSp, heartA + hue);
        else throwSparks(Math.round(2 * dens), x, y, 0.045, true, 1, 0.6, mode, 0);
      }
      // A new note of the tune, heard: a mote and a dot of ink at its
      // height, where the stylus is, in its own colour.
      if (heard && Au.noteAge === 0 && melAt > 0.07) {
        melAt = 0;
        const y = yOf(Au.note), an = heartA + hue + 1.1 * fifths(Au.note + 9 - root12), g = 0.45 + 0.55 * c01(lead + 0.5 * chordE);
        labRgb(0.72, 0.2 * Math.cos(an), 0.2 * Math.sin(an), noteC, 0);
        sparkC[12] = noteC[0]; sparkC[13] = noteC[1]; sparkC[14] = noteC[2];
        deposit(3000000 + (noteN++ % 64), styX, y, 0.06 - 0.02 * Math.min(1, inkK), 0.7 * g, noteC[0], noteC[1], noteC[2], Math.atan2(0.25 * Math.max(-3, Math.min(3, Au.noteStep)) * 0.1, styDir >= 0 ? 1 : -1), -3, 0);
        throwSparks(Math.max(1, Math.round(1.6 * dens)), styX, y, 0.03, false, 4, 1.1 * g, mode === 'mix' ? 'motes' : mode, 0.01);
      } else if (Au.has && !heard && fd * Au.melFlux > 0.78 && lead > 0.2 && melAt > 0.2) { melAt = 0; throwSparks(Math.round(2 * dens), cx + (rand() - 0.5) * 1.5 * hx, lvMel > 0.1 ? melY + 0.05 * (rand() - 0.5) : bodies[2].y, 0.05, true, 0, 0.75, mode, 0.02); }
    }
    sprWas = spr; dropWas = ds;
    // Each as old as it is: up quickly (never at once), then away; drifting
    // with the body it is nearest; held in the air by a freeze, let sink by the brake.
    const dtp = Math.min(0.05, real) * (1 - 0.97 * frz) * (1 - 0.8 * X.tapeBrake) * (0.25 + 0.75 * Math.min(1, fs.speed / 0.5 + fs.standby));
    sparkLive = 0;
    if (snapNow) for (let i = 0; i < SPARKS; i++) sp.life[i] = 0;
    for (let i = 0; i < sparkN; i++) {
      const o4 = i * 4;
      if (!(sp.life[i] > 0)) { iPos[o4 + 2] = 0; iCol[o4] = iCol[o4 + 1] = iCol[o4 + 2] = 0; continue; }
      sp.age[i] += dtp;
      const t = sp.age[i] / sp.life[i];
      if (t >= 1) { sp.life[i] = 0; iPos[o4 + 2] = 0; iCol[o4] = iCol[o4 + 1] = iCol[o4 + 2] = 0; continue; }
      const kind = sp.kind[i];
      if (kind > 2.5) {
        // A shard: thrown, slowing in the liquid, and gone by growing a little and thinning (never a blink).
        if (!red) { const drag = Math.exp(-dtp * 4.5); sp.vx[i] *= drag; sp.vy[i] *= drag; sp.x[i] += sp.vx[i] * dtp; sp.y[i] += sp.vy[i] * dtp; sp.spin[i] += 0.35 * sp.w[i] * dtp; }
        const env = (1 - Math.exp(-sp.age[i] / (red ? 0.1 : 0.022))) * (1 - t * t) * live;
        iPos[o4] = sp.x[i]; iPos[o4 + 1] = sp.y[i]; iPos[o4 + 2] = sp.size[i] * (0.8 + 0.35 * t); iPos[o4 + 3] = sp.spin[i];
        iCol[o4] = sp.cr[i] * env; iCol[o4 + 1] = sp.cg[i] * env; iCol[o4 + 2] = sp.cb[i] * env;
        iShp[i * 2] = kind; iShp[i * 2 + 1] = 1;
        sparkLive++;
        continue;
      }
      if (!red) {
        const b = bodies[i % NB], dx = sp.x[i] - b.x, dy = sp.y[i] - b.y, near = Math.exp(-(dx * dx + dy * dy) / (2.5 * b.r * b.r));
        sp.vy[i] -= (kind === 2 ? 0.045 : 0.012) * dtp + 0.12 * X.tapeBrake * dtp;
        sp.x[i] += (sp.vx[i] + 0.6 * near * blobV[i % NB].x + (kind === 2 ? 0.03 * Math.sin(sp.spin[i]) : 0)) * dtp;
        sp.y[i] += (sp.vy[i] + 0.6 * near * blobV[i % NB].y) * dtp;
        sp.spin[i] += sp.w[i] * dtp;
      }
      const env = (1 - Math.exp(-sp.age[i] / (red ? 0.12 : 0.035))) * (1 - t) * (1 - t) * (kind === 2 ? 1 : 0.8 + 0.2 * Math.sin(sp.ph[i] + sp.age[i] * 11));
      iPos[o4] = sp.x[i]; iPos[o4 + 1] = sp.y[i]; iPos[o4 + 2] = sp.size[i] * (kind === 1 ? 0.7 + 0.3 * t : 1); iPos[o4 + 3] = sp.spin[i];
      const flut = kind === 2 ? 0.3 + 0.7 * Math.abs(Math.cos(1.7 * sp.spin[i] + sp.ph[i])) : 1, g = env * live * (kind === 2 ? 0.55 + 0.45 * flut : 1);
      iCol[o4] = sp.cr[i] * g; iCol[o4 + 1] = sp.cg[i] * g; iCol[o4 + 2] = sp.cb[i] * g;
      iShp[i * 2] = kind; iShp[i * 2 + 1] = flut;
      sparkLive++;
    }
    sparkMat.uniforms.uExt.value.set(ex, ey);

    // ---- what the Lab's readout is told (numbers into one object; nothing is made) ----
    tel.has = Au.has; tel.sub = Au.sub; tel.low = Au.low; tel.mid = Au.mid; tel.pres = Au.pres; tel.air = Au.air; tel.cent = Au.centroid; tel.conf = Au.conf;
    tel.note = Au.has && Au.conf > 0.25 ? NOTE_NAMES[((Math.round(Au.note) % 12) + 12) % 12] + (3 + Math.floor((Math.round(Au.note) + 9) / 12)) : '';
    tel.bass = hold; tel.kick = Math.min(1, kickAll); tel.snare = c01(N.snareCrack * cSnare); tel.hat = hatLv; tel.stab = stabV; tel.skank = pose.skank; tel.organ = pose.organ;
    tel.mel = Math.max(styLv, mel * 0.5); tel.horn = lvHorn; tel.siren = lvSiren; tel.sigh = lvSigh; tel.growl = growl;
    tel.school = external ? 'A picture from outside' : ARCHETYPES[arch]; tel.mood = MOODS[acts[Math.min(2, Math.round(actF))]][0]; tel.act = actF; tel.section = sec.i; tel.topo = FLOW_TOPOS[topoNow]; tel.hatMode = LB.hatMode; tel.bakes = bakes;
    tel.cuts = inFlight;
    // (What the wandering dials have moved, for the Lab's readout: the four furthest, now and then.)
    if (!(telN++ % 20)) {
      const a = [];
      for (let i = 0; i < WF.length; i++) { const m = pose['wf_' + WF[i][0]]; if (Math.abs(m - 1) > 0.04) a.push([Math.abs(m - 1), WF[i][2] + (m > 1 ? ' +' : ' \u2212') + Math.round(100 * Math.abs(m - 1)) + '%']); }
      if (pose.wf_kal > 0.01) a.push([pose.wf_kal, 'fold +' + Math.round(100 * pose.wf_kal) + '%']);
      a.sort((x, y) => y[0] - x[0]);
      tel.follow = a.slice(0, 4).map(x => x[1]).join(' \u00B7 ');
    }
    if (fs.jump || first) reseed = true;
    first = false;
  }

  // Over the picture, into the same pixels: every spark in one draw, and none when there is none.
  function overlay(target) {
    if (!sparkLive || !sparkMesh) { if (sparkGeo) sparkGeo.instanceCount = 0; return; }
    sparkGeo.instanceCount = sparkN;
    sparkGeo.attributes.iPos.needsUpdate = true; sparkGeo.attributes.iCol.needsUpdate = true; sparkGeo.attributes.iShp.needsUpdate = true;
    renderer.setRenderTarget(target);
    renderer.render(sparkScene, cam);
  }

  // (How much of each visitor's ink a second. The lead's is a stylus's point now, and not a band.)
  const VIS_RATE = [1.5, 0.6, 1.9, 3.0, 0.4, 0.7];
  // Before a step of the canvas: what waited goes into the first step
  // after it; a visitor's ink and the crests' trace into every one.
  function beforeStep(i, h) {
    for (let j = 0; j < DEPS; j++) {
      const s = slots[j];
      if (i === 0 && s.amt > 0) { A.uDep.value[j].set(s.x, s.y, s.r, s.amt); A.uDepC.value[j].set(s.cr, s.cg, s.cb); A.uDepD.value[j].set(s.dx, s.dy, s.st, s.cv); s.amt = 0; s.id = -1; }
      else A.uDep.value[j].w = 0;
    }
    for (let j = 0; j < 6; j++) A.uVis.value[j] = vis[j] > 0.003 ? vis[j] * VIS_RATE[j] * h : 0;
    for (let j = 0; j < 3; j++) A.uRing.value[j].set(rings[j][0], rings[j][1] * h, j < 2 ? 0.95 : 1.1, j < 2 ? 0.1 : 0.16);
    A.uClear.value = reseed ? 1 : 0; reseed = false;
  }
  function afterSteps(n, frac) { V.uResid.value = frac / paint.rate; }

  return { paint, init, attach, applySignature, update, overlay, resize, quality, lost, beforeStep, afterSteps, setPlateTexture, rebake, stir,
    // What the engine's optics are asked for (the glow, and from how bright), and what the Lab's readout is told.
    optics() { return optics; }, telemetry() { return tel; },
    get moodName() { const a = Math.min(2, Math.round(actF)); return MOODS[acts[a]][0] + (a ? ' (act ' + (a + 1) + ')' : ''); }, get sceneName() { return external ? 'A picture from outside' : ARCHETYPES[arch]; }, get sceneId() { return external ? 'external' : ARCH_ID[arch]; }, get bakes() { return bakes; }, get sparks() { return sparkLive; },
    // (For the checks: the section it is in, where it looks, the hats' cuts and ripples in flight, each body as it is drawn, the topology, the fold, the act.)
    get state() { return { section: sec.i, pan: [pose.panX, pose.panY], zoom: pose.secZoom, drops: V.uDrop.value.filter(d => d.w > 0).length, ripples: V.uDrop.value.filter((d, i) => d.w > 0 && V.uDropB.value[i].y > 0.5).length, glass: V.uGlass.value.x, bodies: blobU.map((b, i) => [b.x, b.y, V.uBlobH.value[i]]), half: [hx, hy],
      topo: FLOW_TOPOS[topoNow], kaleido: pose.kal, act: actF, acts: acts.map(a => MOODS[a][0]), split: pose.split, wetDiff: A.uDiff.value, stab: pose.stab, flow: Array.from(flowP),
      glassPiece: [sec.glass, V.uGQ.value.z], fold: foldNow, family: sig && sig.family ? sig.family.id : '', school: ARCH_ID[arch], caus: [V.uCaus.value.x, V.uCaus.value.y, V.uCaus.value.z], perc: V.uPerc.value.w, mixD: V.uMixD.value.w,
      tide: [V.uTide.value.x, V.uTide.value.y, V.uTide.value.z], iris: [V.uIris.value.z, V.uIris.value.w], voc: V.uVocK.value.x, bars: Array.from(V.uVoc.value) }; },
    dispose() {
      for (const p of plates) if (p) { p.color.dispose(); p.field.dispose(); }
      if (grain) grain.dispose(); if (phrase) phrase.dispose(); if (mBake) mBake.dispose(); if (mDerive) mDerive.dispose(); if (quad) quad.geometry.dispose();
      if (sparkGeo) sparkGeo.dispose(); if (sparkMat) sparkMat.dispose();
    } };
}

// direct: drawn once, at the pixels it is shown at. steady: the glass does
// not pump for it. looks: plain until one is chosen.
export default { id: 'optical_desk', name: 'Optical Desk', genre: 'All', create };
