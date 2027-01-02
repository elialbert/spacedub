//! Every integration test in one binary: one link, and libtest runs them
//! all side by side. `scripts/test.sh` says which are run when.
mod bass;
mod bassline;
mod between;
mod contemporary;
mod creative;
mod dials;
mod drops;
mod drumbus;
mod ground0;
mod ground1;
mod ground2;
mod ground3;
mod ground4;
mod ground5;
mod ground6;
mod house;
mod jungle;
mod keepplace;
mod next_gen_sounds;
mod parity;
mod random;
mod safety;
mod story;
mod swap;
mod leftovers;
mod mix;
mod timing;
mod viz;
mod vocoder;
mod wander;

/// The repository's config with the presets as the tests keep them
/// (`tests/fixtures/presets`), which is what every test but the safety
/// tier plays. A preset Eli saves from the panel is another preset: the
/// limits are checked on it at once (`safety.rs` reads `config/presets`),
/// and nothing else can fail over it until `scripts/post-fixtures.py
/// stale` has asked SuperCollider about it and copied it here. That is
/// the moment to look at what a test pinned of it.
pub fn kept(root: &std::path::Path, sr: f64, tz: f64) -> spacedub_core::controller::Config {
    // (Mix between tracks, `x_mix`, is on in the dance presets since
    // 2027-01-01 and moves every track's start. The tests were measured
    // with every track washing out: a test of the mix turns it up.)
    spacedub_core::controller::Config::from_repo_with(root, &root.join("web/crates/spacedub-core/tests/fixtures/presets"), sr, tz).with("x_mix", 0.0)
}
