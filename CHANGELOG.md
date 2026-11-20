# Changelog

## 0.2.0 — Phase 1 WordTokenizer pipeline parity

### Added
- Golden fixtures vs Python botok 1.1.7 with regenerator and CI gate
- ADR 0002 legacy `~/Documents/pybo/dialect_packs/` fallback
- Public `Config` and `WordTokenizer` with category-aware inflection
- AdjustTokens / CQL subset for `=`, `+`, `:`, `::` (ADR 0001)
- `normalize_unicode` and `ignore_chars` on the word path
- Particle lemma fidelity from `particles.tsv`

### Breaking
- Dialect-pack load now inflects `words` / `words_skrt` by default (Python WordTokenizer semantics)
- PyO3 `WordTokenizer` loads via `Config` and applies AdjustTokens
- Lemma strings from TSV are normalized with trailing tsek like Python

### Docs
- RFC 0001, ADRs 0001–0002, GLOSSARY, module contracts committed
- Drift report from 2026-11-16 superseded by this release’s public surface
