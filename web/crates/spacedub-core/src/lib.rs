//! spacedub-core: the whole machine, portable. The composition stack
//! (`music`: riddims, the clock, the sequencer, the conductor), the desk's
//! parameters, presets and station (`params`), and the sound (`dsp`: the
//! band's voices, the desk, the effects and the master safety bus).
//!
//! It is a port of the SuperCollider engine in `engine/`, file for file.
//! Two thin shells use it: `spacedub-wasm` in the browser and
//! `spacedub-cli` for offline renders and parity dumps.

pub mod dsp;
pub mod music;
pub mod params;
pub mod prng;
pub mod safety;
pub mod events;
pub mod controller;
pub mod machine;
pub mod wav;
pub mod analysis;
pub mod viz;
