# EGM Drift Report — 2026-11-16

Scope: contracts modified by egm-bootstrap (`README.md`, `src/README.md`, `src/bin/README.md`, `python/README.md`, `python/botok_rs/README.md`) vs current source.

## src/bin/README.md

No drift detected.

## python/botok_rs/README.md

No drift detected.

## python/README.md

No drift detected.

## src/README.md

- Interface bullet for `Trie` / `TrieBuilder` conflates APIs: it attributes `load_tsv` and `build` alongside `Trie` methods (`add`, `add_word`, `walk`, `has_word`). In code, `load_tsv` / `build` are on [`TrieBuilder`](src/trie.rs), not `Trie`.
- Missing public `Trie` surface not referenced in the contract: `len`, `is_empty`, `add_word_and_get_node`, `add_word_with_sense`, `get_word_data`, `add_data`, `deactivate`, `root`, `merge` ([`src/trie.rs`](src/trie.rs)).
- Missing public `TrieBuilder` surface not referenced: `with_inflection`, `set_inflection`, `add_inflected_word`, `deactivate_inflected_word`, `trie`, `trie_mut` ([`src/trie.rs`](src/trie.rs)).
- Missing public `Tokenizer` accessors not referenced: `trie`, `trie_arc` ([`src/tokenizer.rs`](src/tokenizer.rs)).
- Missing public `Chunker` / `Chunk` APIs not referenced: `Chunker::string`, `Chunk::new` ([`src/chunker.rs`](src/chunker.rs)).
- Missing public `CharCategory` / `BoString` methods not referenced: `CharCategory::is_syllable_part`, `CharCategory::is_tibetan`; `BoString::new`, `len`, `is_empty`, `get_category`, `get_categories` ([`src/char_categories.rs`](src/char_categories.rs)).
- Missing public `ChunkType::as_str` and enum variants (`Text`, `Punct`, `Num`, `Sym`, `Latin`, `Cjk`, `Other`) not referenced ([`src/token.rs`](src/token.rs)).
- Missing public `Token` constructors not referenced: `Token::new`, `Token::with_text` ([`src/token.rs`](src/token.rs)).
- Missing public `Sentence` / `Paragraph` methods not referenced: `Sentence::text`, `Sentence::normalized_text`, `Paragraph::text` ([`src/sentence.rs`](src/sentence.rs)).
- Missing public `SylComponents` methods not referenced: `new`, `is_affixable`, `is_thame`, `get_all_affixed` ([`src/syllable.rs`](src/syllable.rs)).
- `python.rs` coverage is class/function-name only; public PyO3 methods are absent from the contract, including `PyToken::{text_cleaned,is_word,is_punct,to_dict}`, `PyWordTokenizer::{load_tsv,load_tsv_file,load_dialect_pack,add_word,tokenize}`, `PyTrie::has_word`, `PyTrieBuilder::{with_inflection,set_inflection,load_tsv,load_tsv_file,add_word,deactivate_word,build}`, and `PySentence` / `PyParagraph` helpers ([`src/python.rs`](src/python.rs)).
- Side Effects cites private `CHAR_MAP` ([`src/char_categories.rs`](src/char_categories.rs)); the lazy parse side effect is real, but the symbol is not part of the public interface (also true of private `BO_UNI_TABLE`).

## README.md

- Preserved Usage examples document `Token.to_dict()` for Python; that method exists on the PyO3 `Token` (`PyToken::to_dict` in [`src/python.rs`](src/python.rs)), not on the Rust [`Token`](src/token.rs) type — fine for the Python section, but the root contract does not state that Rust `Token` lacks `to_dict`.
- Local / global contract sections omit the richer public Rust and PyO3 surfaces listed under `src/README.md` above (acceptable for a Hay rollup only if `src/README.md` is complete; currently that child contract is incomplete, so the root inherits the same coverage gap by reference).
- No other doc→code hallucinations found in the EGM System Overview / Local Interface / Subdirectories / Global Invariants / Global Side Effects / System Verification sections.
