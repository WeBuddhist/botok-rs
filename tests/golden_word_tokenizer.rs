//! Golden-fixture comparison of botok-rs WordTokenizer output vs Python botok 1.1.7.
//!
//! Seam: `WordTokenizer` from `Config` on the `general` dialect pack (category-aware
//! inflection, particle lemmas, AdjustTokens).
//!
//! Cases listed in `tests/fixtures/golden/expected_fail.json` must fail.
//! An expected-fail case that starts passing fails this test so the list only shrinks.

use botok_rs::{
    get_dialect_pack, is_valid_dialect_pack, legacy_pybo_base_path, Config, WordTokenizer,
    DEFAULT_DIALECT_PACK,
};
use serde::Deserialize;
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

#[derive(Debug, Deserialize)]
struct FixtureFile {
    botok_version: String,
    cases: Vec<FixtureCase>,
}

#[derive(Debug, Deserialize)]
struct FixtureCase {
    id: String,
    input: String,
    tokens: Vec<FixtureToken>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
struct FixtureToken {
    text: String,
    pos: String,
    lemma: String,
    /// Primary dictionary sense lemma (from `token.senses[0].lemma`).
    sense: String,
}

#[derive(Debug, Deserialize)]
struct ExpectedFailFile {
    ids: Vec<String>,
}

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/golden")
}

fn load_fixture() -> FixtureFile {
    let path = fixtures_dir().join("word_tokenizer.json");
    let raw = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let fixture: FixtureFile =
        serde_json::from_str(&raw).unwrap_or_else(|e| panic!("parse {}: {e}", path.display()));
    assert_eq!(
        fixture.botok_version, "1.1.7",
        "fixture botok_version must stay pinned to 1.1.7"
    );
    fixture
}

fn load_expected_fail() -> HashSet<String> {
    let path = fixtures_dir().join("expected_fail.json");
    let raw = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let file: ExpectedFailFile =
        serde_json::from_str(&raw).unwrap_or_else(|e| panic!("parse {}: {e}", path.display()));
    file.ids.into_iter().collect()
}

/// Pack used by Python `WordTokenizer()` / Config default (`~/Documents/pybo/...`).
/// Golden fixtures are regenerated against that pack, so comparison must use it when present.
fn golden_dialect_pack() -> PathBuf {
    let pybo = legacy_pybo_base_path().join(DEFAULT_DIALECT_PACK);
    if is_valid_dialect_pack(&pybo) {
        return pybo;
    }
    get_dialect_pack(DEFAULT_DIALECT_PACK, None)
        .unwrap_or_else(|e| panic!("resolve/download general dialect pack: {e}"))
}

fn word_tokenizer_from_general_pack() -> &'static WordTokenizer {
    static TOKENIZER: OnceLock<WordTokenizer> = OnceLock::new();
    TOKENIZER.get_or_init(|| {
        let pack = golden_dialect_pack();
        let cfg = Config::from_path(&pack)
            .unwrap_or_else(|e| panic!("config from {}: {e}", pack.display()));
        WordTokenizer::from_config(&cfg)
            .unwrap_or_else(|e| panic!("WordTokenizer from {}: {e}", pack.display()))
    })
}

fn primary_sense_lemma(token: &botok_rs::Token) -> String {
    token
        .senses
        .first()
        .and_then(|s| s.lemma.clone().or_else(|| s.sense.clone()))
        .unwrap_or_default()
}

fn actual_tokens(input: &str) -> Vec<FixtureToken> {
    word_tokenizer_from_general_pack()
        .tokenize(input)
        .unwrap_or_else(|e| panic!("tokenize {input:?}: {e}"))
        .into_iter()
        .map(|t| FixtureToken {
            text: t.text.clone(),
            pos: t.pos.clone().unwrap_or_default(),
            lemma: t.lemma.clone().unwrap_or_default(),
            sense: primary_sense_lemma(&t),
        })
        .collect()
}

#[test]
fn golden_word_tokenizer_matches_botok_1_1_7() {
    let fixture = load_fixture();
    let expected_fail = load_expected_fail();
    let known_ids: HashSet<_> = fixture.cases.iter().map(|c| c.id.clone()).collect();

    for id in &expected_fail {
        assert!(
            known_ids.contains(id),
            "expected_fail id {id:?} is not a fixture case"
        );
    }

    let mut unexpected_failures = Vec::new();
    let mut unexpected_passes = Vec::new();

    for case in &fixture.cases {
        let actual = actual_tokens(&case.input);
        let matches = actual == case.tokens;
        let listed = expected_fail.contains(&case.id);

        if !matches && !listed {
            unexpected_failures.push(format!(
                "{}: expected {:?}, got {:?}",
                case.id, case.tokens, actual
            ));
        } else if matches && listed {
            unexpected_passes.push(case.id.clone());
        }
    }

    if !unexpected_failures.is_empty() || !unexpected_passes.is_empty() {
        let mut msg = String::new();
        if !unexpected_failures.is_empty() {
            msg.push_str("Unexpected golden failures (add to expected_fail.json only if intentional):\n");
            for line in &unexpected_failures {
                msg.push_str("  - ");
                msg.push_str(line);
                msg.push('\n');
            }
        }
        if !unexpected_passes.is_empty() {
            msg.push_str(
                "Cases on expected_fail.json now pass — remove them from the list:\n",
            );
            for id in &unexpected_passes {
                msg.push_str("  - ");
                msg.push_str(id);
                msg.push('\n');
            }
        }
        panic!("{msg}");
    }
}
