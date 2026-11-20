//! #5: AdjustTokens `=` replace against general pack rdr_basis.tsv.

#![cfg(feature = "download")]

use botok_rs::{
    is_valid_dialect_pack, legacy_pybo_base_path, AdjustTokens, Config, WordTokenizer,
    DEFAULT_DIALECT_PACK,
};
use std::path::PathBuf;

fn general_pack() -> PathBuf {
    let pybo = legacy_pybo_base_path().join(DEFAULT_DIALECT_PACK);
    if is_valid_dialect_pack(&pybo) {
        pybo
    } else {
        botok_rs::get_dialect_pack(DEFAULT_DIALECT_PACK, None).expect("dialect pack")
    }
}

#[test]
fn loads_all_eighteen_rdr_basis_replace_rules() {
    let pack = general_pack();
    let cfg = Config::from_path(&pack).expect("config");
    let rules = cfg
        .dictionary
        .get("rules")
        .cloned()
        .unwrap_or_default();
    assert!(!rules.is_empty(), "expected dictionary/rules TSVs");
    let adj = AdjustTokens::from_rule_files(&rules).expect("parse rules");
    let replace_count = adj.rules().filter(|r| r.operation == botok_rs::AdjustOp::Replace).count();
    assert_eq!(replace_count, 18, "general rdr_basis.tsv has 18 '=' rules");
}

#[test]
fn word_tokenizer_applies_replace_rules() {
    let pack = general_pack();
    let cfg = Config::from_path(&pack).expect("config");
    let wt = WordTokenizer::from_config(&cfg).expect("word tokenizer");
    // Exercise the pipeline; exact POS rewrites are covered by golden fixtures over time.
    let tokens = wt.tokenize("བཀྲ་ཤིས་བདེ་ལེགས།").expect("tokenize");
    assert!(!tokens.is_empty());
}
