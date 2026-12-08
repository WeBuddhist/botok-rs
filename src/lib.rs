//! # botok-rs
//!
//! A fast Tibetan tokenizer written in Rust.
//!
//! This is a Rust port of the Python [botok](https://github.com/OpenPecha/botok) library.
//! It provides efficient tokenization of Tibetan text using a dictionary-based
//! longest-match algorithm.
//!
//! ## Quick Start
//!
//! ```rust
//! use botok_rs::{Tokenizer, TrieBuilder};
//!
//! // Build a trie from TSV data
//! let tsv = "བཀྲ་ཤིས\tNOUN\t\t\t1000\nབདེ་ལེགས\tNOUN\t\t\t500";
//! let mut builder = TrieBuilder::new();
//! builder.load_tsv(tsv);
//! let trie = builder.build();
//!
//! // Create tokenizer and tokenize text
//! let tokenizer = Tokenizer::new(trie);
//! let tokens = tokenizer.tokenize("བཀྲ་ཤིས་བདེ་ལེགས།");
//!
//! for token in &tokens {
//!     println!("{}: {:?}", token.text, token.pos);
//! }
//! ```
//!
//! ## Simple Tokenization (No Dictionary)
//!
//! If you just need syllable-level tokenization without a dictionary:
//!
//! ```rust
//! use botok_rs::SimpleTokenizer;
//!
//! let tokens = SimpleTokenizer::tokenize("བཀྲ་ཤིས་བདེ་ལེགས།");
//! for token in &tokens {
//!     println!("{}", token.text);
//! }
//! ```
//!
//! ## Python Bindings
//!
//! This library can be compiled as a Python extension module. See the README for details.

pub mod char_categories;
pub mod chunker;
pub mod modifiers;
pub mod normalize;
pub mod punctuation;
pub mod sentence;
pub mod syllable;
pub mod token;
pub mod tokenizer;
pub mod trie;

// Dialect pack downloading (only compiled when the "download" feature is enabled)
#[cfg(feature = "download")]
pub mod dialect_pack;

#[cfg(feature = "download")]
pub mod config;

pub mod cql;
pub mod adjust;

#[cfg(feature = "download")]
pub mod word_tokenizer;

// Python bindings (only compiled when the "python" feature is enabled)
#[cfg(feature = "python")]
pub mod python;

// Re-export main types for convenience
pub use char_categories::{get_char_category, BoString, CharCategory};
pub use chunker::{Chunk, Chunker};
pub use modifiers::{apply_all_modifiers, merge_dagdra, split_affixed, generate_default_lemmas};
pub use normalize::{
    normalize_corpus, normalize_corpus_with_options, normalize_unicode,
    normalize_unicode_with_form,
};
pub use punctuation::{
    normalize_punctuation, normalize_punctuation_with_options, PunctuationNormalization,
    PunctuationOptions,
};
pub use sentence::{sentence_tokenize, paragraph_tokenize, Sentence, Paragraph};
pub use syllable::{SylComponents, AffixData, is_dagdra, DAGDRA, TSEK};
pub use token::{AffixationInfo, ChunkType, Sense, Token};
pub use tokenizer::{SimpleTokenizer, Tokenizer};
pub use trie::{AffixInfo, Trie, TrieBuilder, TrieNode, WordData};

// Re-export dialect pack functions when available
#[cfg(feature = "download")]
pub use dialect_pack::{
    get_dialect_pack, get_default_dialect_pack, download_dialect_pack,
    dialect_pack_path, dialect_pack_exists, list_dictionary_files,
    list_pack_component_by_category, build_trie_from_dialect_pack,
    build_trie_from_category_maps, default_base_path, legacy_pybo_base_path,
    resolve_dialect_pack_path, resolve_dialect_pack_path_with_bases,
    is_valid_dialect_pack, DialectPackError, DEFAULT_DIALECT_PACK,
};

#[cfg(feature = "download")]
pub use config::Config;

pub use cql::{parse_replace_cql, apply_replace_attrs, Query as CqlQuery, CqlError};
pub use adjust::{
    token_merge, token_split, AdjustError, AdjustOp, AdjustRule, AdjustTokens, SplitMode,
};

#[cfg(feature = "download")]
pub use word_tokenizer::{WordTokenizer, WordTokenizerError};

/// Version of the library
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_full_pipeline() {
        // Build a simple trie
        let tsv = r#"བཀྲ་ཤིས	NOUN			1000
བདེ་ལེགས	NOUN			500
བཀྲ་ཤིས་བདེ་ལེགས	PHRASE			2000"#;

        let mut builder = TrieBuilder::new();
        builder.load_tsv(tsv);
        let trie = builder.build();

        // Tokenize
        let tokenizer = Tokenizer::new(trie);
        let tokens = tokenizer.tokenize("བཀྲ་ཤིས་བདེ་ལེགས། བཀྲ་ཤིས།");

        // Verify results
        assert!(!tokens.is_empty());

        // First token should be the full phrase (longest match)
        assert_eq!(tokens[0].syls.len(), 4);

        // Should have punctuation
        assert!(tokens.iter().any(|t| t.chunk_type == ChunkType::Punct));
    }

    #[test]
    fn test_simple_tokenizer() {
        let tokens = SimpleTokenizer::tokenize("བཀྲ་ཤིས་བདེ་ལེགས།");

        // Should have 4 syllables + 1 punctuation
        assert_eq!(tokens.len(), 5);
    }
}
