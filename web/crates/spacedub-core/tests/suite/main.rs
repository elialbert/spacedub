//! Every integration test in one binary: one link, and libtest runs them
//! all side by side. `scripts/test.sh` says which are run when.
mod bass;
mod bassline;
mod between;
mod catalog;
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

/// `f` of each item, side by side, in the items' order. Most of a test's
/// time is rendering, a minute of sound in four to nine seconds, and a
/// test that renders its cases one after another holds the whole run up
/// while the machine's other cores wait (2027-01-02: the quick tier was
/// three minutes on the clock with ten of twenty-four threads busy). A
/// failure in any of them fails the test, with its own message.
pub fn par<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).min(items.len());
    let mut out: Vec<(usize, R)> = std::thread::scope(|s| {
        let hands: Vec<_> = (0..workers)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if i >= items.len() {
                            break mine;
                        }
                        mine.push((i, f(&items[i])));
                    }
                })
            })
            .collect();
        hands.into_iter().flat_map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    });
    out.sort_by_key(|x| x.0);
    out.into_iter().map(|x| x.1).collect()
}

/// Two things at once.
pub fn both<A: Send, B: Send>(a: impl FnOnce() -> A + Send, b: impl FnOnce() -> B + Send) -> (A, B) {
    std::thread::scope(|s| {
        let h = s.spawn(a);
        let y = b();
        (h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)), y)
    })
}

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
    // (Read once for a rate and a time zone: the seventy files were 8 ms
    // of every machine a test made.)
    static READ: std::sync::Mutex<Vec<((u64, u64), spacedub_core::controller::Config)>> = std::sync::Mutex::new(Vec::new());
    let key = (sr.to_bits(), tz.to_bits());
    let mut read = READ.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(c) = read.iter().find(|c| c.0 == key) {
        return c.1.clone();
    }
    let mut cfg = spacedub_core::controller::Config::from_repo_with(root, &root.join("web/crates/spacedub-core/tests/fixtures/presets"), sr, tz).with("x_mix", 0.0);
    // (Classic basslines: one track in three of a Roots dub preset plays
    // a line of the catalog since 2027-01-02. The tests were measured
    // with every track the generator's: a test of the catalog brings
    // its own, `catalog.rs`.)
    cfg.catalog = Some(std::sync::Arc::new(spacedub_core::music::catalog::Catalog::default()));
    read.push((key, cfg.clone()));
    cfg
}
