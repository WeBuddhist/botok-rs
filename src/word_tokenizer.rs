//! WordTokenizer pipeline: Config-backed trie + modifiers + AdjustTokens.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;

use crate::adjust::{AdjustError, AdjustTokens};
use crate::config::Config;
use crate::dialect_pack::DialectPackError;
use crate::modifiers::apply_all_modifiers;
use crate::syllable::TSEK;
use crate::token::Token;
use crate::tokenizer::Tokenizer;
use crate::trie::Trie;

#[derive(Debug)]
pub enum WordTokenizerError {
    Dialect(DialectPackError),
    Adjust(AdjustError),
}

impl std::fmt::Display for WordTokenizerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WordTokenizerError::Dialect(e) => write!(f, "{e}"),
            WordTokenizerError::Adjust(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for WordTokenizerError {}

impl From<DialectPackError> for WordTokenizerError {
    fn from(value: DialectPackError) -> Self {
        WordTokenizerError::Dialect(value)
    }
}

impl From<AdjustError> for WordTokenizerError {
    fn from(value: AdjustError) -> Self {
        WordTokenizerError::Adjust(value)
    }
}

/// Python-familiar WordTokenizer: Config load + full post-processing including AdjustTokens.
pub struct WordTokenizer {
    tokenizer: Tokenizer,
    adjust: AdjustTokens,
    ignore_chars: Vec<char>,
    /// form → lemma from `words_non_inflected/particles.tsv` (Python `part_lemmas`)
    part_lemmas: HashMap<String, String>,
}

impl WordTokenizer {
    /// Build from a `Config` (dictionary + adjustment rules).
    pub fn from_config(config: &Config) -> Result<Self, WordTokenizerError> {
        let trie = config.build_trie()?;
        Self::from_trie_and_config(trie, config)
    }

    /// Convenience: resolve/download named pack and build.
    pub fn new(
        dialect_name: Option<&str>,
        base_path: Option<&Path>,
    ) -> Result<Self, WordTokenizerError> {
        let config = Config::new(dialect_name, base_path)?;
        Self::from_config(&config)
    }

    fn from_trie_and_config(trie: Trie, config: &Config) -> Result<Self, WordTokenizerError> {
        let mut rule_paths = Vec::new();
        if let Some(paths) = config.dictionary.get("rules") {
            rule_paths.extend(paths.iter().cloned());
        }
        if let Some(paths) = config.adjustments.get("rules") {
            rule_paths.extend(paths.iter().cloned());
        }
        let adjust = AdjustTokens::from_rule_files(&rule_paths)?;
        let part_lemmas = load_part_lemmas(
            &config
                .dialect_pack_path
                .join("dictionary/words_non_inflected/particles.tsv"),
        );
        Ok(WordTokenizer {
            tokenizer: Tokenizer::with_arc(Arc::new(trie)),
            adjust,
            ignore_chars: Vec::new(),
            part_lemmas,
        })
    }

    pub fn set_ignore_chars(&mut self, chars: Vec<char>) {
        self.ignore_chars = chars;
    }

    pub fn tokenize(&self, text: &str) -> Result<Vec<Token>, WordTokenizerError> {
        self.tokenize_with_options(text, true, false)
    }

    pub fn tokenize_with_options(
        &self,
        text: &str,
        split_affixes: bool,
        spaces_as_punct: bool,
    ) -> Result<Vec<Token>, WordTokenizerError> {
        let mut tokens = self.tokenizer.tokenize_with_ignore_chars(
            text,
            split_affixes,
            spaces_as_punct,
            &self.ignore_chars,
        );
        apply_particle_lemmas(&mut tokens, &self.part_lemmas);
        self.adjust.adjust(&mut tokens)?;
        Ok(tokens)
    }

    /// Expose underlying trie for tests/inspection.
    pub fn trie(&self) -> &Trie {
        self.tokenizer.trie()
    }
}

/// Tokenize without AdjustTokens but with modifiers — used when building raw paths.
pub fn tokenize_with_modifiers(tokenizer: &Tokenizer, text: &str, split_affixes: bool) -> Vec<Token> {
    let mut tokens = tokenizer.tokenize_raw(text);
    apply_all_modifiers(&mut tokens, split_affixes);
    tokens
}

fn load_part_lemmas(path: &Path) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Ok(content) = fs::read_to_string(path) else {
        return map;
    };
    for (i, line) in content.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if i == 0 && line.starts_with("form") {
            continue;
        }
        let mut cols = line.split('\t');
        let form = cols.next().unwrap_or("").to_string();
        let _pos = cols.next();
        let lemma = cols.next().unwrap_or("").to_string();
        if !form.is_empty() {
            map.insert(form, lemma);
        }
    }
    map
}

/// Apply Python WordTokenizer `_get_default_lemma` particle/host rules.
///
/// Does not overwrite a lemma already present from the dictionary (after
/// tsek-normalized load), except for affix particles which always use
/// `part_lemmas`.
fn apply_particle_lemmas(tokens: &mut [Token], part_lemmas: &HashMap<String, String>) {
    for token in tokens.iter_mut() {
        if token.syls.is_empty() {
            continue;
        }
        if token.is_affix && !token.is_affix_host {
            let part: String = token.syls.concat();
            let base = part_lemmas.get(&part).cloned().unwrap_or(part);
            token.lemma = Some(format!("{base}{TSEK}"));
            continue;
        }
        if !token.is_affix && token.is_affix_host {
            let unaffixed = token.text_cleaned().trim_end_matches(TSEK).to_string();
            let aa = token.affixation.as_ref().map(|a| a.aa).unwrap_or(false);
            token.lemma = Some(if aa {
                format!("{unaffixed}འ{TSEK}")
            } else {
                format!("{unaffixed}{TSEK}")
            });
            continue;
        }
        if token.lemma.is_none() {
            let cleaned = token.text_cleaned();
            token.lemma = Some(if cleaned.is_empty() {
                format!("{}{TSEK}", token.text.trim_end_matches(TSEK))
            } else if cleaned.ends_with(TSEK) {
                cleaned
            } else {
                format!("{cleaned}{TSEK}")
            });
        }
    }
}
