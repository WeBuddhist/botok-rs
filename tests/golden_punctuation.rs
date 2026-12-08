//! Golden-fixture comparison of `normalize_punctuation` vs Python botok 1.1.7.
//!
//! Regenerate with `python3 scripts/regenerate_punctuation_fixtures.py`.

use botok_rs::{normalize_punctuation_with_options, PunctuationOptions};
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
struct FixtureFile {
    cases: Vec<FixtureCase>,
}

#[derive(Debug, Deserialize)]
struct FixtureCase {
    id: String,
    input: String,
    use_gter_shad: bool,
    original_eol: bool,
    text: String,
    positions: Vec<usize>,
    counts: Vec<(String, usize)>,
}

fn load_fixture() -> FixtureFile {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/golden/punctuation.json");
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn matches_python_normalize_punctuation() {
    let mut failures = Vec::new();
    for case in load_fixture().cases {
        let options = PunctuationOptions {
            use_gter_shad: case.use_gter_shad,
            original_eol: case.original_eol,
        };
        let got = normalize_punctuation_with_options(&case.input, options);
        let counts: Vec<(String, usize)> = got
            .counts
            .iter()
            .map(|&(name, n)| (name.to_string(), n))
            .collect();
        if got.text != case.text || got.positions != case.positions || counts != case.counts {
            failures.push(format!(
                "{} {:?}\n  want {:?} {:?}\n  got  {:?} {:?}",
                case.id, options, case.text, case.counts, got.text, counts
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
