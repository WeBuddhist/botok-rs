# python

## Overview

Python packaging source root for maturin (`pyproject.toml` `python-source = "python"`). Contains the `botok_rs` package that re-exports the compiled Rust extension module.

## Subdirectories & Boundaries

- [botok_rs](./botok_rs/README.md) — public Python API re-exports for Token, WordTokenizer, SimpleTokenizer, Trie builders, sentence helpers, and dialect-pack utilities
