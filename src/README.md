# src

## Overview

Core Rust crate for Tibetan tokenization: character classification, syllable chunking, trie dictionary lookup with longest-match, token modifiers, sentence/paragraph segmentation, optional dialect-pack download, optional PyO3 bindings, and the `botok` CLI entrypoint.

## Interface

- [`lib.rs:VERSION`](./lib.rs) — crate version from `CARGO_PKG_VERSION`
- [`lib.rs`](./lib.rs) re-exports: `get_char_category`, `BoString`, `CharCategory`, `Chunk`, `Chunker`, `apply_all_modifiers`, `merge_dagdra`, `split_affixed`, `generate_default_lemmas`, `sentence_tokenize`, `paragraph_tokenize`, `Sentence`, `Paragraph`, `SylComponents`, `AffixData`, `is_dagdra`, `DAGDRA`, `TSEK`, `AffixationInfo`, `ChunkType`, `Sense`, `Token`, `SimpleTokenizer`, `Tokenizer`, `AffixInfo`, `Trie`, `TrieBuilder`, `TrieNode`, `WordData`
- [`lib.rs`](./lib.rs) feature `download` re-exports: `get_dialect_pack`, `get_default_dialect_pack`, `download_dialect_pack`, `dialect_pack_path`, `dialect_pack_exists`, `list_dictionary_files`, `list_pack_component_by_category`, `build_trie_from_dialect_pack`, `build_trie_from_category_maps`, `default_base_path`, `legacy_pybo_base_path`, `resolve_dialect_pack_path`, `resolve_dialect_pack_path_with_bases`, `is_valid_dialect_pack`, `DialectPackError`, `DEFAULT_DIALECT_PACK`, `Config`, `WordTokenizer`, `WordTokenizerError`
- [`lib.rs`](./lib.rs) always: `normalize_unicode`, `normalize_unicode_with_form`, `AdjustTokens`, `AdjustRule`, `AdjustOp`, `AdjustError`, `SplitMode`, `token_merge`, `token_split`, `CqlQuery`, `CqlError`, `parse_replace_cql`, `apply_replace_attrs`
- [`char_categories.rs:CharCategory`](./char_categories.rs) — `is_syllable_part`, `is_tibetan`; [`get_char_category`](./char_categories.rs); [`BoString`](./char_categories.rs) — `new`, `with_ignore_chars`, `len`, `is_empty`, `get_category`, `get_categories`
- [`chunker.rs:Chunk`](./chunker.rs) — `Chunk::new`; [`Chunker`](./chunker.rs) — `new`, `with_ignore_chars`, `string`, `make_chunks`
- [`token.rs:ChunkType`](./token.rs) — variants `Text`, `Punct`, `Num`, `Sym`, `Latin`, `Cjk`, `Other`; `as_str`
- [`token.rs:Token`](./token.rs) — `new`, `with_text`, `is_word`, `is_punct`, `text_cleaned` (Rust `Token` has no `to_dict`; that exists only on the PyO3 wrapper); [`Sense`](./token.rs), [`AffixationInfo`](./token.rs)
- [`trie.rs:Trie`](./trie.rs) — `new`, `len`, `is_empty`, `add`, `add_word`, `add_word_and_get_node`, `add_word_with_sense`, `walk`, `has_word`, `get_word_data`, `add_data`, `deactivate`, `root`, `merge`
- [`trie.rs:TrieBuilder`](./trie.rs) — `new`, `with_inflection`, `set_inflection`, `set_skrt`, `load_tsv`, `add_inflected_word`, `deactivate_inflected_word`, `build`, `trie`, `trie_mut`; [`TrieNode`](./trie.rs), [`WordData`](./trie.rs), [`AffixInfo`](./trie.rs)
- [`tokenizer.rs:Tokenizer`](./tokenizer.rs) — `new`, `with_arc`, `trie`, `trie_arc`, `tokenize`, `tokenize_with_options`, `tokenize_with_full_options`, `tokenize_with_ignore_chars`, `tokenize_raw`, `tokenize_chunks`
- [`config.rs:Config`](./config.rs) (feature `download`) — `new`, `from_path`, `profile`, `add_dialect_pack`, `rule_paths`, `particle_lemma_paths`, `build_trie`, `build_tokenizer`
- [`word_tokenizer.rs:WordTokenizer`](./word_tokenizer.rs) (feature `download`) — `new`, `from_config`, `set_ignore_chars`, `set_trie`, `trie_arc`, `tokenize`, `tokenize_with_options`, `trie`
- [`adjust.rs:AdjustTokens`](./adjust.rs) — `from_rule_files`, `from_tsv_content`, `adjust`, `adjust_replace_only`, `rules`; ops `=`, `+`, `:`, `::`; primitives `token_merge`, `token_split` (`SplitMode`)
- [`normalize.rs:normalize_unicode`](./normalize.rs) — Tibetan Unicode prep (Python-familiar)
- [`tokenizer.rs:SimpleTokenizer::tokenize`](./tokenizer.rs) — syllable tokenization without dictionary
- [`modifiers.rs:split_affixed`](./modifiers.rs), [`merge_dagdra`](./modifiers.rs), [`generate_default_lemmas`](./modifiers.rs), [`choose_default_senses`](./modifiers.rs), [`apply_all_modifiers`](./modifiers.rs)
- [`sentence.rs:sentence_tokenize`](./sentence.rs), [`paragraph_tokenize`](./sentence.rs); [`Sentence`](./sentence.rs) — `text`, `normalized_text`; [`Paragraph`](./sentence.rs) — `text`
- [`syllable.rs:SylComponents`](./syllable.rs) — `new`, `is_affixable`, `is_thame`, `get_all_affixed`; [`AffixData`](./syllable.rs), [`is_dagdra`](./syllable.rs), [`DAGDRA`](./syllable.rs), [`TSEK`](./syllable.rs)
- [`dialect_pack.rs`](./dialect_pack.rs) (feature `download`) — `DEFAULT_DIALECT_PACK`, `default_base_path`, `legacy_pybo_base_path`, `resolve_dialect_pack_path*`, `is_valid_dialect_pack`, `dialect_pack_path`, `dialect_pack_exists`, `download_dialect_pack`, `get_dialect_pack`, `get_default_dialect_pack`, `list_dictionary_files`, `list_adjustment_files`, `list_pack_component_by_category`, `build_trie_from_dialect_pack`, `build_trie_from_category_maps`, `DialectPackError`
- [`python.rs`](./python.rs) (feature `python`) — PyO3 classes/functions: `Token` (`text_cleaned`, `is_word`, `is_punct`, `to_dict`), `WordTokenizer` (`ignore_chars` / `set_ignore_chars`, `load_tsv`, `load_tsv_file`, `load_dialect_pack`, `add_word`, `tokenize` via Rust `WordTokenizer` pipeline), `Trie` (`has_word`), `TrieBuilder` (`with_inflection`, `set_inflection`, `load_tsv`, `load_tsv_file`, `add_word`, `deactivate_word`, `build`), `SimpleTokenizer`, `Sentence` (`text`, `normalized_text`), `Paragraph` (`text`), plus `chunk`, `get_syls`, `tokenize_simple`, `sentence_tokenize`, `paragraph_tokenize`, dialect helpers
- [`main.rs:main`](./main.rs) — `botok` CLI (`-d`/`--dict`, `-s`/`--simple`, `-j`/`--json`)
- [bin](./bin/README.md) — debug chunker helper binary

## Invariants

- [`tokenizer.rs:Tokenizer::tokenize`](./tokenizer.rs) — delegates to `tokenize_with_options(text, true)` (affix splitting on by default)
- [`tokenizer.rs:tokenize_with_full_options`](./tokenizer.rs) / [`tokenize_raw`](./tokenizer.rs) / [`SimpleTokenizer::tokenize`](./tokenizer.rs) — input is NFC-normalized via `unicode_normalization` before chunking
- [`tokenizer.rs:tokenize_chunks`](./tokenizer.rs) — non-syllable chunks pass through; syllable sequences use longest trie match (`longest_match`)
- [`tokenizer.rs:longest_match`](./tokenizer.rs) — on no trie match, emits a single-syllable token with `pos = Some("NO_POS")`
- [`trie.rs:Trie::add`](./trie.rs) — `word_count` increments only when the leaf was not already marked (`!current.is_leaf`)
- [`dialect_pack.rs:dialect_pack_exists`](./dialect_pack.rs) — true only when pack path is a directory and contains a `dictionary` subdirectory
- [`dialect_pack.rs:DEFAULT_DIALECT_PACK`](./dialect_pack.rs) — constant `"general"`
- [`token.rs:Token::start`](./token.rs) / [`Token::len`](./token.rs) — byte offsets/lengths into the (normalized) source string
- [`chunker.rs:Chunk::start`](./chunker.rs) / [`Chunk::len`](./chunker.rs) — byte offsets into the chunker input string
- [`lib.rs`](./lib.rs) — `dialect_pack` and its re-exports compile only with feature `download`; `python` module only with feature `python`

## Side Effects

- [`dialect_pack.rs:download_dialect_pack`](./dialect_pack.rs) — HTTP GET to GitHub API/releases (`Esukhia/botok-data`), creates dirs under base path, extracts zip via `zip::ZipArchive`, writes files, logs to stderr with `eprintln!`
- [`dialect_pack.rs:get_dialect_pack`](./dialect_pack.rs) / [`get_default_dialect_pack`](./dialect_pack.rs) — may trigger `download_dialect_pack`
- [`dialect_pack.rs:list_dictionary_files`](./dialect_pack.rs) / [`list_adjustment_files`](./dialect_pack.rs) — recursive directory reads for `.tsv` files
- [`dialect_pack.rs:default_base_path`](./dialect_pack.rs) — reads `dirs::document_dir()` when feature `download` is enabled
- [`python.rs:PyWordTokenizer::new`](./python.rs) — when `auto_download` is true (default), builds `Config` (may download), loads trie with category inflection, and loads AdjustTokens rule TSVs
- [`python.rs:load_tsv_file`](./python.rs) / [`load_dialect_pack`](./python.rs) — filesystem reads; dialect load uses `Config` and may download
- [`dialect_pack.rs:resolve_dialect_pack_path`](./dialect_pack.rs) — when `base_path` is `None`, may resolve under `~/Documents/pybo/dialect_packs/` (ADR 0002) before downloading to the botok-rs default
- [`python.rs:download_dialect_pack`](./python.rs) — network + filesystem via Rust dialect pack helpers
- [`main.rs:main`](./main.rs) — reads argv/stdin, may `fs::read_to_string` dictionary path, writes token lines or JSON to stdout, `std::process::exit` on errors
- [`char_categories.rs:get_char_category`](./char_categories.rs) / [`BoString::new`](./char_categories.rs) — first use triggers a lazy one-time parse of embedded `data/bo_uni_table.csv` (`include_str!`; private table/map, not part of the public interface)
- [bin](./bin/README.md) — stdout from debug chunker

## Verification

- Run: `cargo test`
