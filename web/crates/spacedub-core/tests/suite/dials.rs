//! One table of dials (`config/dials.tsv`), and everything that has to
//! know a dial knows every one: this engine's desk, the SuperCollider
//! engine's files and the page. Nothing here starts an engine: the
//! SuperCollider side is read as text. `scripts/check-dials.py` asks a
//! running dev engine for its table and compares the numbers.

use spacedub_core::params::{dials, Desk};
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{}: {}", rel, e))
}
/// `word` is in `text` with no letter, digit or _ after it.
fn has_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(i, _)| !text[i + word.len()..].chars().next().is_some_and(|c| c.is_ascii_alphanumeric() || c == '_'))
}
fn strips_own(key: &str) -> bool {
    key.contains(".send_") || key.contains(".throw_") || [".fader", ".mute", ".hpf", ".pre", ".ride"].iter().any(|e| key.ends_with(e))
}

#[test]
fn every_line_of_the_table_is_on_the_desk_and_nothing_else_is() {
    let d = Desk::new();
    for t in dials() {
        let p = d.index.get(t.key).map(|i| &d.params[*i]).unwrap_or_else(|| panic!("{} is in config/dials.tsv and params.rs does not add it", t.key));
        assert_eq!((p.lo, p.hi, p.def, p.save), (t.lo, t.hi, t.def, t.save), "{}", t.key);
    }
    for p in &d.params {
        assert!(spacedub_core::params::dial(&p.key).is_some() || strips_own(&p.key), "{} is on the desk and not in config/dials.tsv", p.key);
    }
}

#[test]
fn the_supercollider_engine_names_every_dial_of_the_table() {
    let sc: String = ["desk", "clock", "seq", "conductor", "band", "riddim", "main"].iter().map(|n| read(&format!("engine/{}.scd", n))).collect();
    let mut missing = Vec::new();
    for t in dials() {
        // `\name`, or 'echo.time' in quotes; the visitors' buttons are made
        // from the visitors' names (`"visit_" ++ v`).
        let named = has_word(&sc, &format!("\\{}", t.key))
            || sc.contains(&format!("'{}'", t.key))
            || t.key.strip_prefix("visit_").is_some_and(|v| sc.contains("\"visit_\" ++") && has_word(&sc, &format!("\\{}", v)));
        if !named {
            missing.push(t.key);
        }
    }
    assert!(missing.is_empty(), "in config/dials.tsv and nowhere in engine/*.scd: {:?}", missing);
}

/// What no page shows: the conductor's own, what the pages send without a
/// control of that name, and the band's trim.
const NOT_ON_THE_PAGE: [&str; 13] = [
    "cloud.shift", "lean_warm", "lean_light", "band_trim", "visit_horn", "visit_melodica", "visit_perc", "visit_sigh", "visit_siren",
    "visit_drone", "lean_density", "lean_wetness", "lean_tension",
];

#[test]
fn the_page_has_every_dial_of_the_table_and_no_dial_that_is_not_in_it() {
    let dials_js = read("panel/static/dials.js");
    let page = [dials_js.clone(), read("panel/static/index.html"), read("panel/static/board.js")].concat();
    let missing: Vec<&str> = dials().iter().map(|t| t.key).filter(|k| !has_word(&page, k) && !NOT_ON_THE_PAGE.contains(k)).collect();
    assert!(missing.is_empty(), "in config/dials.tsv and on no page (panel/static/dials.js): {:?}", missing);
    for k in NOT_ON_THE_PAGE {
        assert!(spacedub_core::params::dial(k).is_some(), "{} is no longer a dial: take it out of NOT_ON_THE_PAGE", k);
    }
    // Every slider and switch dials.js makes is of a dial there is.
    let mut n = 0;
    for call in ["ctl('", "sw('", "toggle('"] {
        for (i, _) in dials_js.match_indices(call) {
            if i > 0 && dials_js[..i].chars().next_back().is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                continue;
            }
            // The second argument, where it is a name in quotes.
            let rest = &dials_js[i + call.len()..];
            let Some(after) = rest.find("', '").map(|j| &rest[j + 4..]) else { continue };
            let Some(key) = after.find('\'').map(|j| &after[..j]) else { continue };
            assert!(spacedub_core::params::dial(key).is_some() || strips_own(key), "dials.js has a control for {}, which is not in config/dials.tsv", key);
            n += 1;
        }
    }
    assert!(n > 150, "only {} controls were read out of dials.js", n);
    // And the two pages load the one file.
    for p in ["panel/static/index.html", "web/app/index.html"] {
        assert!(read(p).contains("<script src=\"dials.js\"></script>"), "{} does not load dials.js", p);
    }
}
