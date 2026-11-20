# bin

## Overview

Debug CLI helper binary that exercises `Chunker` on a fixed Tibetan sample string and prints chunk boundaries to stdout. Not the primary `botok` CLI (`src/main.rs`).

## Interface

- [`debug_chunker.rs:main`](./debug_chunker.rs) — constructs `Chunker::new`, calls `make_chunks`, filters `ChunkType::Text`, prints results

## Invariants

- None

## Side Effects

- [`debug_chunker.rs:main`](./debug_chunker.rs) — writes chunk listings to stdout via `println!`

## Verification

- Run: `cargo test`
