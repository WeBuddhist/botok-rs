# Port Python botok’s CQL subset for AdjustTokens

Dialect-pack rule TSVs are written in Python botok’s Corpus Query Language. We port the CQL subset and ops those rules actually use (`=`, `+`, `:`, `::`) into botok-rs, rather than inventing a new rule language, so `general` (and custom) packs keep working without rewriting data.
