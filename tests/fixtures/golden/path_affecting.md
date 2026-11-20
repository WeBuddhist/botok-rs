# Path-affecting normalize / ignore_chars (#8)

Evidence vs Python botok 1.1.7 WordTokenizer:

| Mechanism | Changes WordTokenizer output? | Notes |
|-----------|-------------------------------|-------|
| `ignore_chars` (constructor) | **Yes** | e.g. `ignore_chars=['་']` collapses syllables into `NON_WORD` |
| `normalize_unicode` (prep) | **Yes** | e.g. `ཀཱི` → `ཀཱི`; tokenization differs before vs after |

Python does **not** auto-apply `normalize_unicode` inside WordTokenizer; callers prep the string. `ignore_chars` is on the WordTokenizer path.

botok-rs ports:
- `normalize_unicode` / `normalize_unicode_with_form` (public)
- `Tokenizer::tokenize_with_ignore_chars` / `Chunker::with_ignore_chars` / `BoString::with_ignore_chars`
