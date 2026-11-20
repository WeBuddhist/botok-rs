# Keep botok-rs dialect-pack default; optionally resolve legacy pybo

Default on-disk dialect packs stay at `~/Documents/botok-rs/dialect_packs/` so existing Rust installs are not broken. Lookup may also resolve the legacy Python path `~/Documents/pybo/dialect_packs/` when present. We do not switch the default to `pybo`.
