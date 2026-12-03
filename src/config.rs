//! Public `Config` surface for dialect packs (Python-familiar name).
//!
//! Resolves dictionary and adjustment paths, supports pack merge, and builds
//! a WordTokenizer trie with Python-matching inflection categories.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::dialect_pack::{
    build_trie_from_category_maps, get_dialect_pack, list_pack_component_by_category,
    DialectPackError, DEFAULT_DIALECT_PACK,
};
use crate::tokenizer::Tokenizer;
use crate::trie::Trie;

/// Structured dialect-pack configuration (Python `botok.Config`).
#[derive(Debug, Clone)]
pub struct Config {
    /// Absolute path to the resolved dialect pack directory.
    pub dialect_pack_path: PathBuf,
    /// Dictionary category → TSV files.
    pub dictionary: BTreeMap<String, Vec<PathBuf>>,
    /// Adjustments category → TSV files.
    pub adjustments: BTreeMap<String, Vec<PathBuf>>,
}

impl Config {
    /// Create a config for `dialect_name` under optional `base_path`.
    ///
    /// Downloads the pack when missing (download feature). Uses ADR 0002
    /// resolution when `base_path` is `None`.
    pub fn new(
        dialect_name: Option<&str>,
        base_path: Option<&Path>,
    ) -> Result<Self, DialectPackError> {
        let name = dialect_name.unwrap_or(DEFAULT_DIALECT_PACK);
        let path = get_dialect_pack(name, base_path)?;
        Self::from_pack_path(path)
    }

    /// Create a config from an already-resolved dialect pack directory.
    pub fn from_path(dialect_pack_path: impl AsRef<Path>) -> Result<Self, DialectPackError> {
        Self::from_pack_path(dialect_pack_path.as_ref().to_path_buf())
    }

    fn from_pack_path(dialect_pack_path: PathBuf) -> Result<Self, DialectPackError> {
        let dictionary = list_pack_component_by_category(&dialect_pack_path, "dictionary")
            .map_err(|e| DialectPackError::Io(e.to_string()))?;
        let adjustments = list_pack_component_by_category(&dialect_pack_path, "adjustments")
            .map_err(|e| DialectPackError::Io(e.to_string()))?;
        Ok(Config {
            dialect_pack_path,
            dictionary,
            adjustments,
        })
    }

    /// Profile / pack name (directory basename).
    pub fn profile(&self) -> &str {
        self.dialect_pack_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(DEFAULT_DIALECT_PACK)
    }

    /// Merge another dialect pack's dictionary/adjustments into this config
    /// (Python `Config.add_dialect_pack`).
    pub fn add_dialect_pack(&mut self, path: &Path) -> Result<(), DialectPackError> {
        self.dialect_pack_path = path.to_path_buf();
        let dict = list_pack_component_by_category(path, "dictionary")
            .map_err(|e| DialectPackError::Io(e.to_string()))?;
        for (k, mut files) in dict {
            self.dictionary.entry(k).or_default().append(&mut files);
        }
        let adj = list_pack_component_by_category(path, "adjustments")
            .map_err(|e| DialectPackError::Io(e.to_string()))?;
        for (k, mut files) in adj {
            self.adjustments.entry(k).or_default().append(&mut files);
        }
        Ok(())
    }

    /// Ordered AdjustTokens rule TSV paths (`dictionary/rules` then `adjustments/rules`).
    pub fn rule_paths(&self) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        if let Some(p) = self.dictionary.get("rules") {
            paths.extend(p.iter().cloned());
        }
        if let Some(p) = self.adjustments.get("rules") {
            paths.extend(p.iter().cloned());
        }
        paths
    }

    /// Paths to `particles.tsv` under dictionary `words_non_inflected` (merge-aware).
    pub fn particle_lemma_paths(&self) -> Vec<PathBuf> {
        self.dictionary
            .get("words_non_inflected")
            .into_iter()
            .flatten()
            .filter(|p| {
                p.file_name()
                    .and_then(|s| s.to_str())
                    .is_some_and(|n| n == "particles.tsv")
            })
            .cloned()
            .collect()
    }

    /// Build a trie from the merged dictionary/adjustments maps.
    pub fn build_trie(&self) -> Result<Trie, DialectPackError> {
        build_trie_from_category_maps(&self.dictionary, &self.adjustments)
    }

    /// Construct a `Tokenizer` from this config's merged maps.
    pub fn build_tokenizer(&self) -> Result<Tokenizer, DialectPackError> {
        Ok(Tokenizer::new(self.build_trie()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("botok-config-{}-{}", label, nanos));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_mini_pack(base: &Path, name: &str, word_tsv: &str) -> PathBuf {
        let pack = base.join(name);
        fs::create_dir_all(pack.join("dictionary/words")).unwrap();
        fs::create_dir_all(pack.join("dictionary/words_non_inflected")).unwrap();
        fs::create_dir_all(pack.join("adjustments/rules")).unwrap();
        fs::write(pack.join("dictionary/words/a.tsv"), word_tsv).unwrap();
        fs::write(
            pack.join("dictionary/words_non_inflected/p.tsv"),
            "གིས\tPART\t\t\t1\n",
        )
        .unwrap();
        fs::write(pack.join("adjustments/rules/r.tsv"), "").unwrap();
        pack
    }

    #[test]
    fn config_from_path_lists_categories() {
        let base = unique_temp("from-path");
        let pack = write_mini_pack(&base, "mini", "བུམ་པ\tNOUN\t\t\t1\n");

        let cfg = Config::from_path(&pack).unwrap();
        assert_eq!(cfg.profile(), "mini");
        assert!(cfg.dictionary.contains_key("words"));
        assert!(cfg.dictionary.contains_key("words_non_inflected"));
        assert!(cfg.adjustments.contains_key("rules"));
        let trie = cfg.build_trie().unwrap();
        assert!(trie.has_word(&["བུམ", "པ"]));
        assert!(trie.has_word(&["བུམ", "པར"]));

        fs::remove_dir_all(base).ok();
    }

    #[test]
    fn add_dialect_pack_merge_affects_build_trie() {
        let base = unique_temp("merge");
        let pack_a = write_mini_pack(&base, "a", "བུམ་པ\tNOUN\t\t\t1\n");
        let pack_b = write_mini_pack(&base, "b", "ཆུ\tNOUN\t\t\t1\n");

        let mut cfg = Config::from_path(&pack_a).unwrap();
        cfg.add_dialect_pack(&pack_b).unwrap();

        let trie = cfg.build_trie().unwrap();
        assert!(
            trie.has_word(&["བུམ", "པ"]),
            "base pack words must remain after merge"
        );
        assert!(
            trie.has_word(&["ཆུ"]),
            "merged pack words must be visible to build_trie"
        );

        fs::remove_dir_all(base).ok();
    }
}
