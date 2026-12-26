// Chamber reverb for the browser port of the spacedub desk: a thin wrapper
// around the standard library's JPverb, which is the Faust source the
// SuperCollider JPverb UGen was generated from. The arguments match
// JPverb.ar(in, time, damp, size, 0.707, 0.12, 0.7, 1, 0.9, 0.5, 400, 2500)
// in engine/desk.scd. Stereo in, stereo out.
//
// Built to Rust by web/build-faust.sh. The SuperCollider engine does not
// use this file: it has the JPverb UGen from sc3-plugins.
declare name "SdChamber";
import("stdfaust.lib");

t60  = hslider("[0]time", 5.0, 0.3, 30.0, 0.01);
damp = hslider("[1]damp", 0.7, 0.0, 1.0, 0.01);
size = hslider("[2]size", 3.0, 0.5, 5.0, 0.01);

process = re.jpverb(t60, damp, size, 0.707, 0.12, 0.7, 1.0, 0.9, 0.5, 400.0, 2500.0);
