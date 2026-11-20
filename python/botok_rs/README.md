# botok_rs

## Overview

Python package surface for the Rust `botok_rs` extension. Re-exports PyO3 classes and helpers from the compiled `botok_rs.botok_rs` module for dictionary-based and simple Tibetan tokenization.

## Interface

- [`__init__.py:Token`](./__init__.py) — re-export of Rust `Token`
- [`__init__.py:WordTokenizer`](./__init__.py) — re-export of Rust `WordTokenizer`
- [`__init__.py:SimpleTokenizer`](./__init__.py) — re-export of Rust `SimpleTokenizer`
- [`__init__.py:Trie`](./__init__.py) — re-export of Rust `Trie`
- [`__init__.py:TrieBuilder`](./__init__.py) — re-export of Rust `TrieBuilder`
- [`__init__.py:Sentence`](./__init__.py) — re-export of Rust `Sentence`
- [`__init__.py:Paragraph`](./__init__.py) — re-export of Rust `Paragraph`
- [`__init__.py:chunk`](./__init__.py) — low-level chunking helper
- [`__init__.py:get_syls`](./__init__.py) — syllable extraction helper
- [`__init__.py:tokenize_simple`](./__init__.py) — simple syllable tokenization
- [`__init__.py:sentence_tokenize`](./__init__.py) — sentence segmentation over tokens
- [`__init__.py:paragraph_tokenize`](./__init__.py) — paragraph segmentation over tokens
- [`__init__.py:download_dialect_pack`](./__init__.py) — dialect pack download
- [`__init__.py:get_dialect_pack_path`](./__init__.py) — dialect pack path helper
- [`__init__.py:dialect_pack_exists`](./__init__.py) — local dialect pack presence check
- [`__init__.py:get_default_base_path`](./__init__.py) — default dialect pack base path
- [`__init__.py:__version__`](./__init__.py) — package version string
- [`__init__.py:__all__`](./__init__.py) — public export list matching the symbols above

## Invariants

- [`__init__.py:__all__`](./__init__.py) — public names are exactly the re-exports listed in `__all__`; symbols are imported from `.botok_rs` (the compiled extension)

## Side Effects

- None in this package file itself; imported dialect helpers and `WordTokenizer` construction may perform network/filesystem I/O when invoked (implemented in Rust `src/python.rs` / `src/dialect_pack.rs`)

## Verification

- Run: `cargo test`
