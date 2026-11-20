# botok-rs

Shared language for the Rust port of Python botok and the catch-up work that brings them to feature parity.

## Language

**Python botok**:
The reference Tibetan tokenizer library at WeBuddhist/Botok (OpenPecha/botok redirects here). For parity work, the pinned reference is release **v1.1.7**.
_Avoid_: OpenPecha/botok (as a separate project), pybo (historical package name, except when discussing legacy paths)

**botok-rs**:
This Rust crate and optional PyO3 package (`botok_rs`) that ports Python botok.
_Avoid_: botok (unqualified — say Python botok or botok-rs)

**Feature parity**:
botok-rs contains every user-facing feature Python botok v1.1.7 exposes (tokenizers, Config/dialect packs, AdjustTokens/CQL, Text pipelines, normalization utils, chunk/stack/sentence/paragraph APIs). Delivery may be phased; the end state is the full feature set, not WordTokenizer-only.
_Avoid_: behavioral parity (as a narrower goal), API clone (line-by-line mirroring), match (unqualified)

**Parity phases**:
Delivery order toward feature parity. **Phase 1** = WordTokenizer pipeline (Config-faithful load, CQL/AdjustTokens, lemma fidelity, path-affecting normalize/ignore_chars, golden fixtures). **Phase 2** = Text/PipelineBase. **Phase 3** = remaining public surface. **Phase 4** = broader PyO3 bindings. After Phase 3, botok-rs is a **feature-level** replacement for Python botok (same capabilities); PyPI/`botok` packaging is left untouched.
_Avoid_: PyPI takeover, drop-in `pip install botok` from this repo (out of scope)

**WordTokenizer pipeline**:
The default word-tokenization path: chunk → longest-match trie → optional affix split → default lemmas → dagdra merge → AdjustTokens/CQL.
_Avoid_: tokenize (unqualified)

**Dialect pack**:
A named data bundle from Esukhia/botok-data (e.g. `general`) with `dictionary/` and `adjustments/` trees used to build the trie and post-token rules.
_Avoid_: dictionary (alone), profile (unless discussing Python pickle cache names)

**AdjustTokens**:
Post-tokenization rule application driven by CQL match/replace TSV rules from the dialect pack (`dictionary/rules`, `adjustments/rules`).
_Avoid_: adjustments (when meaning the rule engine), modifiers (Rust module that today covers affix/dagdra/lemmas only)

**CQL**:
Corpus Query Language over token streams; the matching substrate for AdjustTokens. botok-rs ports the subset needed for real dialect-pack rule ops (`=`, `+`, `:`, `::`), not a new rule language.
_Avoid_: regex rules, custom DSL

**Config**:
The structured dialect-pack configuration surface (dictionary + adjustments paths, profile/pack merge). Python’s entry point for loading packs; the Rust equivalent should be publicly named `Config`.
_Avoid_: dialect_pack helpers (as the user-facing name for this concept)

**Golden fixture**:
A pinned input/expected-output pair comparing botok-rs to Python botok v1.1.7. A feature is done only when the API exists and its golden fixtures pass.
_Avoid_: smoke test, snapshot (unqualified)

**Inflection (trie)**:
Automatic generation of affixed forms when loading inflectable lexicon categories (`words`, `words_skrt`). In Python botok’s WordTokenizer this is always on for those categories; `words_non_inflected` skips it. botok-rs must match that default on the WordTokenizer path.
_Avoid_: optional inflection (as the WordTokenizer default), with_inflection (the builder opt-in name alone)

**AdjustTokens ops**:
Rule TSV `op` values AdjustTokens understands: `=` replace, `+` merge, `:` split-by-syllable, `::` split-by-character. The shipped `general` pack’s `rdr_basis.tsv` uses `=` only; tests also cover `+` and `::`.
