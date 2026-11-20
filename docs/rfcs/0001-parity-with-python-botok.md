# RFC 0001: Feature parity with Python botok

**Status:** Proposed  
**Reference:** [WeBuddhist/Botok](https://github.com/WeBuddhist/Botok) **v1.1.7** (OpenPecha/botok redirects to the same repo)  
**Glossary:** [`GLOSSARY.md`](../../GLOSSARY.md)  
**ADRs:** [0001 CQL](../adr/0001-port-python-cql-subset.md), [0002 dialect paths](../adr/0002-dialect-pack-paths.md)

## Summary

Bring **botok-rs** to **feature parity** with Python botok v1.1.7: every user-facing capability Python exposes must exist in the Rust crate (and enough PyO3 surface to keep the WordTokenizer path honest). Delivery is **phased**. After Phase 3, botok-rs is a feature-level replacement for Python botok; **PyPI `botok` packaging is not touched**.

## Motivation

botok-rs already ports the core longest-match tokenizer, chunking, affix/dagdra/lemma modifiers, sentence/paragraph APIs, dialect download, CLI, and PyO3 bindings. It does **not** yet match Python’s full public surface. The largest behavioral gap on the default word path is missing **AdjustTokens/CQL** and incomplete **Config**-faithful dialect load (inflection always on for `words`/`words_skrt`; adjustments unused). Broader gaps include **Text/PipelineBase**, stack tokenization, normalization utils, and related APIs.

Without a single RFC, catch-up work risks either (a) stopping at “fast WordTokenizer-ish” or (b) an unscoped mega-port. This document fixes the end state, phases, done-bar, and non-goals.

## Goals

1. **Feature parity** with Python botok v1.1.7 (see backlog below).
2. **WordTokenizer pipeline** behavior matches Python on golden fixtures (Phase 1).
3. Public names prefer **Python-familiar** counterparts (`Config`, `AdjustTokens`, `Text`, …).
4. **Golden fixtures** vs installed `botok==1.1.7`, checked in with a regenerator; CI fails on drift.
5. Preserve Rust-only extras: CLI, PyO3 package `botok_rs`, debug bin, Arc trie, benchmarks.

## Non-goals

- Replacing or republishing the PyPI package `botok`; no drop-in cutover from this repo.
- Changing [Esukhia/botok-data](https://github.com/Esukhia/botok-data).
- Removing the Rust CLI.
- Bit-identical internals or line-by-line module clones — public features + fixture behavior matter.
- Freezing today’s `0.1.0` Rust API — breaking changes are allowed for parity/naming (document them).

## Reference inventory (gap list)

### Missing in botok-rs (must build)

| Feature | Notes |
|---------|--------|
| `AdjustTokens` | Final WordTokenizer step; dialect `rules` TSVs |
| CQL matcher / parser | Substrate for AdjustTokens ([ADR 0001](../adr/0001-port-python-cql-subset.md)) |
| `MergingMatcher` / `SplittingMatcher` / `ReplacingMatcher` | Ops `+` / `:` / `::` / `=` |
| `TokenMerge` / `TokenSplit` | Low-level rewrite primitives |
| `Config` | Structured dictionary + adjustments; pack merge |
| `Text` / `PipelineBase` | File/string prep→tok→mod→form pipelines |
| `tokenize_in_stacks` | Grapheme-stack tokenizer |
| `expose_data` | Export bundled resource tables |
| Tibetan `normalize_unicode` | Beyond NFC; path-affecting cleanup |
| Normalization utils suite | punct / old Tib / graphical / corpus / spaces / … |
| Sanskrit syllable helpers | e.g. `has_skrt_syl` |

### Partial (exists, incomplete vs Python)

| Feature | Gap |
|---------|-----|
| `WordTokenizer` | No Config; inflection off on dialect load; adjustments unused; weaker particle/lemma fidelity |
| Trie / dialect populate | No cache; load order/semantics differ; WordTokenizer path must inflect like Python |
| `BoSyl` / `SylComponents` | Affix logic present but not first-class `BoSyl` parity |
| Chunk framework | Fixed `Chunker`, not pipeable `ChunkFramework` / `TokChunks` API |
| Sentence / paragraph | Present; may need fixture-driven fidelity |
| Markers / constants | Incomplete vs Python `vars` exports |
| Dialect download | Helpers exist; not full `Config` surface; default path differs ([ADR 0002](../adr/0002-dialect-pack-paths.md)) |

### Extra in botok-rs (keep)

CLI (`botok`), `debug_chunker`, PyO3 `botok_rs`, explicit `TrieBuilder`, Arc-shared trie, `benchmark.py`.

### Data facts (Phase 1 relevant)

- Packs from Esukhia/botok-data: `general` has real TSVs; `kangyur` is empty scaffolding.
- `general` `dictionary/rules/rdr_basis.tsv`: **18** rules, ops **`=` only**; `adjustments/rules` empty in that pack.
- Code must still support **`+` / `:` / `::`** (used in Python tests / custom packs).
- Python WordTokenizer **always** builds with inflection for `words` / `words_skrt`; `words_non_inflected` skips inflection for that category only.

## Phased plan

### Phase 1 — WordTokenizer pipeline parity

Ship everything required for the default word path to match Python v1.1.7 on fixtures:

1. **`Config`**-faithful dialect load: dictionary + adjustments; inflection on for inflectable categories; deactivate/remove overlays as Python does.
2. **CQL + AdjustTokens** (+ merge/split/replace primitives); wire into WordTokenizer after dagdra/lemmas.
3. Particle / lemma / sense fidelity gaps that fixtures expose.
4. Tibetan `normalize_unicode` / `ignore_chars` **if** they affect the WordTokenizer path.
5. Golden fixtures + regenerator against `botok==1.1.7`; CI gate.
6. PyO3: enough surface that Python-facing `WordTokenizer` stays honest (not full API re-export).

**Not in Phase 1:** `Text`/`PipelineBase`, stacks, full normalization suite, trie pickle/cache equivalent.

**Version:** bump toward **0.2.0** with breaking-change notes when Phase 1 lands.

### Phase 2 — Text pipelines

`Text`, `PipelineBase`, and the prep/tok/mod/form presets Python documents (string and file entry points), with golden fixtures for the main pipelines.

### Phase 3 — Remaining public surface

Chunk-framework depth, `tokenize_in_stacks`, `expose_data`, normalization utils suite, Sanskrit helpers, marker/constant parity, trie cache equivalent (performance/API; not a Phase 1 blocker).

**Version:** declare **1.0.0** when Phases 1–3 feature parity is done. At that point botok-rs is a **feature-level** replacement for Python botok; packaging/PyPI stays unchanged.

### Phase 4 — Broader PyO3

Expose remaining parity surfaces through `botok_rs` beyond the WordTokenizer-honest Phase 1 bindings.

## Done bar

A feature is **done** when:

1. An equivalent capability is publicly available under a Python-familiar name where applicable, and
2. Golden fixtures vs **botok v1.1.7** pass for that feature’s agreed cases.

## Dialect paths

- Default: `~/Documents/botok-rs/dialect_packs/` (unchanged).
- Optional: resolve `~/Documents/pybo/dialect_packs/` if present.
- See [ADR 0002](../adr/0002-dialect-pack-paths.md).

## CQL strategy

Port Python’s embedded CQL subset needed for real pack rule ops — not a new DSL. See [ADR 0001](../adr/0001-port-python-cql-subset.md).

## Testing strategy

- Pin comparison dependency: `botok==1.1.7`.
- Check in golden fixtures (inputs + expected token/pipeline outputs).
- Provide a small regenerator script; CI fails on unexpected drift.
- Prefer fixture-driven regressions over theory when Rust and Python disagree.

## Risks

| Risk | Mitigation |
|------|------------|
| Subtle BoSyl / inflection mismatches | Fixture corpus from Python; fix until green |
| CQL edge cases beyond `general` | Support all four ops; expand fixtures from Python tests |
| Scope creep into “rewrite everything” | Phase gates; Phase 1 is WordTokenizer-only |
| Breaking Rust 0.1.0 callers | Changelog; 0.2.0 minor pre-1.0 bump |

## Success

- Phase 1: WordTokenizer golden fixtures match Python v1.1.7; AdjustTokens applied; Config-faithful load.
- Phase 3 complete: gap list cleared (missing + agreed partials); crate at 1.0.0 feature parity.
- PyPI `botok` untouched throughout.

## Out of this session

Implementation, tickets, and `/tdd` slices wait for a follow-up pass (`/to-tickets` → `/implement` or `/implement-spec`).
