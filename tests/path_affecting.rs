//! Fixtures for path-affecting normalize_unicode / ignore_chars (#8).

use botok_rs::{normalize_unicode, Chunker, Tokenizer, TrieBuilder};

#[test]
fn normalize_unicode_changes_discouraged_forms() {
    let raw = "ཀ\u{0f73}་";
    let norm = normalize_unicode(raw);
    assert_ne!(raw, norm);
    assert_eq!(norm, "ཀ\u{0f71}\u{0f72}་");
}

#[test]
fn ignore_chars_changes_chunking() {
    let text = "བཀྲ་ཤིས་";
    let normal = Chunker::new(text).make_chunks();
    let ignored = Chunker::with_ignore_chars(text, &['་']).make_chunks();
    assert_ne!(
        normal.len(),
        ignored.len(),
        "ignoring tsek must change chunk boundaries"
    );
}

#[test]
fn ignore_chars_changes_tokenizer_output() {
    let mut builder = TrieBuilder::with_inflection();
    builder.load_tsv("བཀྲ་ཤིས\tNOUN\t\t\t1\nབདེ་ལེགས\tNOUN\t\t\t1\n");
    let tok = Tokenizer::new(builder.build());
    let text = "བཀྲ་ཤིས་བདེ་ལེགས།";
    let a = tok.tokenize(text);
    let b = tok.tokenize_with_ignore_chars(text, true, false, &['་']);
    let a_texts: Vec<_> = a.iter().map(|t| t.text.as_str()).collect();
    let b_texts: Vec<_> = b.iter().map(|t| t.text.as_str()).collect();
    assert_ne!(a_texts, b_texts);
}
