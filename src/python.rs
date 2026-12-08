//! Python bindings for botok-rs using PyO3
//!
//! This module provides Python-compatible wrappers around the Rust tokenizer.

use std::sync::Arc;

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};

use crate::chunker::Chunker;
use crate::token::{ChunkType, Token as RustToken};
use crate::tokenizer::{SimpleTokenizer as RustSimpleTokenizer, Tokenizer as RustTokenizer};
use crate::trie::{Trie, TrieBuilder, WordData};

#[cfg(feature = "download")]
use crate::config::Config;
#[cfg(feature = "download")]
use crate::dialect_pack;
#[cfg(feature = "download")]
use crate::word_tokenizer::WordTokenizer as RustWordTokenizer;

/// A Python-compatible Token class
#[pyclass(name = "Token")]
#[derive(Clone)]
pub struct PyToken {
    #[pyo3(get)]
    pub text: String,
    #[pyo3(get)]
    pub start: usize,
    #[pyo3(get)]
    pub len: usize,
    #[pyo3(get)]
    pub chunk_type: String,
    #[pyo3(get)]
    pub pos: Option<String>,
    #[pyo3(get)]
    pub lemma: Option<String>,
    #[pyo3(get)]
    pub freq: Option<u32>,
    #[pyo3(get)]
    pub syls: Vec<String>,
    #[pyo3(get)]
    pub is_affix: bool,
    #[pyo3(get)]
    pub is_affix_host: bool,
    #[pyo3(get)]
    pub is_skrt: bool,
}

impl From<RustToken> for PyToken {
    fn from(t: RustToken) -> Self {
        PyToken {
            text: t.text,
            start: t.start,
            len: t.len,
            chunk_type: t.chunk_type.as_str().to_string(),
            pos: t.pos,
            lemma: t.lemma,
            freq: t.freq,
            syls: t.syls,
            is_affix: t.is_affix,
            is_affix_host: t.is_affix_host,
            is_skrt: t.is_skrt,
        }
    }
}

#[pymethods]
impl PyToken {
    fn __repr__(&self) -> String {
        if let Some(ref pos) = self.pos {
            format!("Token('{}', pos='{}')", self.text, pos)
        } else {
            format!("Token('{}', chunk_type='{}')", self.text, self.chunk_type)
        }
    }

    fn __str__(&self) -> String {
        self.text.clone()
    }

    /// Get the cleaned text (with proper tsek placement)
    fn text_cleaned(&self) -> String {
        if self.syls.is_empty() {
            return String::new();
        }
        let mut cleaned = self.syls.join("་");
        if !(self.is_affix_host && !self.is_affix) {
            cleaned.push('་');
        }
        cleaned
    }

    /// Check if this is a word token
    fn is_word(&self) -> bool {
        self.chunk_type == "TEXT" && !self.syls.is_empty()
    }

    /// Check if this is punctuation
    fn is_punct(&self) -> bool {
        self.chunk_type == "PUNCT"
    }

    /// Convert to dictionary
    fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let dict = PyDict::new_bound(py);
        dict.set_item("text", &self.text)?;
        dict.set_item("start", self.start)?;
        dict.set_item("len", self.len)?;
        dict.set_item("chunk_type", &self.chunk_type)?;
        dict.set_item("pos", &self.pos)?;
        dict.set_item("lemma", &self.lemma)?;
        dict.set_item("freq", self.freq)?;
        dict.set_item("syls", &self.syls)?;
        dict.set_item("is_affix", self.is_affix)?;
        dict.set_item("is_affix_host", self.is_affix_host)?;
        dict.set_item("is_skrt", self.is_skrt)?;
        Ok(dict)
    }
}

/// Word Tokenizer - the main tokenizer class
///
/// This provides dictionary-based tokenization using longest-match.
/// By default, it automatically downloads the dialect pack on first use and
/// runs the same pipeline as Rust `WordTokenizer` (modifiers, particle lemmas,
/// AdjustTokens).
///
/// Example:
///     >>> from botok_rs import WordTokenizer
///     >>> wt = WordTokenizer()  # Auto-downloads dialect pack
///     >>> tokens = wt.tokenize("བཀྲ་ཤིས་བདེ་ལེགས།")
///     >>> for t in tokens:
///     ...     print(t.text, t.pos)
#[pyclass(name = "WordTokenizer")]
pub struct PyWordTokenizer {
    /// Full Config-backed pipeline when a dialect pack is loaded.
    #[cfg(feature = "download")]
    pipeline: Option<RustWordTokenizer>,
    /// Fallback trie when no dialect pack is loaded (manual TSV / empty).
    fallback_trie: Arc<Trie>,
    ignore_chars: Vec<char>,
}

#[pymethods]
impl PyWordTokenizer {
    /// Create a new WordTokenizer.
    ///
    /// Args:
    ///     dialect_name: Name of the dialect pack to use (default: "general")
    ///     base_path: Base path for dialect packs (default: ~/Documents/botok-rs/dialect_packs/)
    ///     auto_download: Whether to automatically download the dialect pack (default: True)
    ///     ignore_chars: Characters to strip before chunking (default: none)
    ///
    /// If auto_download is True and the dialect pack is not found locally,
    /// it will be downloaded from GitHub automatically.
    #[new]
    #[pyo3(signature = (dialect_name=None, base_path=None, auto_download=true, ignore_chars=None))]
    fn new(
        dialect_name: Option<&str>,
        base_path: Option<&str>,
        auto_download: bool,
        ignore_chars: Option<Vec<char>>,
    ) -> PyResult<Self> {
        let ignore_chars = ignore_chars.unwrap_or_default();

        #[cfg(feature = "download")]
        if auto_download {
            let dialect = dialect_name.unwrap_or(dialect_pack::DEFAULT_DIALECT_PACK);
            let base = base_path.map(std::path::Path::new);
            let config = Config::new(Some(dialect), base)
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
            let mut pipeline = RustWordTokenizer::from_config(&config)
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
            pipeline.set_ignore_chars(ignore_chars.clone());
            return Ok(PyWordTokenizer {
                pipeline: Some(pipeline),
                fallback_trie: Arc::new(Trie::new()),
                ignore_chars,
            });
        }

        Ok(PyWordTokenizer {
            #[cfg(feature = "download")]
            pipeline: None,
            fallback_trie: Arc::new(Trie::new()),
            ignore_chars,
        })
    }

    /// Set characters stripped before chunking (Python `ignore_chars`).
    fn set_ignore_chars(&mut self, chars: Vec<char>) {
        self.ignore_chars = chars.clone();
        #[cfg(feature = "download")]
        if let Some(pipeline) = self.pipeline.as_mut() {
            pipeline.set_ignore_chars(chars);
        }
    }

    /// Load words from a TSV string
    ///
    /// Format: form\tpos\tlemma\tsense\tfreq
    /// Lines starting with # are comments.
    fn load_tsv(&mut self, tsv_content: &str) {
        let mut builder = TrieBuilder::new();
        builder.load_tsv(tsv_content);
        let new_trie = builder.build();
        self.merge_into_trie(new_trie);
    }

    /// Load words from a TSV file
    fn load_tsv_file(&mut self, path: &str) -> PyResult<()> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyIOError, _>(e.to_string()))?;
        self.load_tsv(&content);
        Ok(())
    }

    /// Load a dialect pack by name
    ///
    /// Args:
    ///     dialect_name: Name of the dialect pack (e.g., "general")
    ///     base_path: Base path for dialect packs (optional)
    ///
    /// This will download the dialect pack if not already present.
    #[cfg(feature = "download")]
    #[pyo3(signature = (dialect_name, base_path=None))]
    fn load_dialect_pack(&mut self, dialect_name: &str, base_path: Option<&str>) -> PyResult<()> {
        let base = base_path.map(std::path::Path::new);
        let config = Config::new(Some(dialect_name), base)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
        let mut pipeline = RustWordTokenizer::from_config(&config)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
        pipeline.set_ignore_chars(self.ignore_chars.clone());
        self.pipeline = Some(pipeline);
        self.fallback_trie = Arc::new(Trie::new());
        Ok(())
    }

    /// Add a single word to the dictionary
    ///
    /// Args:
    ///     word: The word form (with tsek between syllables)
    ///     pos: Part-of-speech tag (optional)
    ///     lemma: Base form (optional)
    ///     freq: Frequency (optional)
    #[pyo3(signature = (word, pos=None, lemma=None, freq=None))]
    fn add_word(&mut self, word: &str, pos: Option<&str>, lemma: Option<&str>, freq: Option<u32>) {
        let data = WordData {
            pos: pos.map(|s| s.to_string()),
            lemma: lemma.map(|s| s.to_string()),
            freq,
            ..Default::default()
        };
        let mut trie = self.active_trie();
        trie.add_word(word, Some(data));
        self.replace_trie(trie);
    }

    /// Tokenize a string
    ///
    /// Args:
    ///     text: The Tibetan text to tokenize
    ///     split_affixes: Whether to split affixed particles (default: True)
    ///     spaces_as_punct: Whether to treat spaces as punctuation tokens (default: False)
    ///
    /// Returns:
    ///     List of Token objects
    #[pyo3(signature = (text, split_affixes=true, spaces_as_punct=false))]
    fn tokenize(
        &self,
        text: &str,
        split_affixes: bool,
        spaces_as_punct: bool,
    ) -> PyResult<Vec<PyToken>> {
        #[cfg(feature = "download")]
        if let Some(pipeline) = &self.pipeline {
            let tokens = pipeline
                .tokenize_with_options(text, split_affixes, spaces_as_punct)
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
            return Ok(tokens.into_iter().map(PyToken::from).collect());
        }

        let tokenizer = RustTokenizer::with_arc(Arc::clone(&self.fallback_trie));
        let tokens = tokenizer.tokenize_with_ignore_chars(
            text,
            split_affixes,
            spaces_as_punct,
            &self.ignore_chars,
        );
        Ok(tokens.into_iter().map(PyToken::from).collect())
    }

    /// Get the number of words in the dictionary
    fn __len__(&self) -> usize {
        self.active_trie_len()
    }

    fn __repr__(&self) -> String {
        format!("WordTokenizer(words={})", self.active_trie_len())
    }
}

impl PyWordTokenizer {
    fn active_trie_len(&self) -> usize {
        #[cfg(feature = "download")]
        if let Some(pipeline) = &self.pipeline {
            return pipeline.trie().len();
        }
        self.fallback_trie.len()
    }

    fn active_trie(&self) -> Trie {
        #[cfg(feature = "download")]
        if let Some(pipeline) = &self.pipeline {
            return (*pipeline.trie_arc()).clone();
        }
        (*self.fallback_trie).clone()
    }

    fn replace_trie(&mut self, trie: Trie) {
        #[cfg(feature = "download")]
        if let Some(pipeline) = self.pipeline.as_mut() {
            pipeline.set_trie(trie);
            return;
        }
        self.fallback_trie = Arc::new(trie);
    }

    fn merge_into_trie(&mut self, new_trie: Trie) {
        let mut trie = self.active_trie();
        trie.merge(&new_trie);
        self.replace_trie(trie);
    }
}

/// Trie data structure wrapper for Python
/// 
/// This wraps the internal Trie for advanced usage.
#[pyclass(name = "Trie")]
pub struct PyTrie {
    trie: Trie,
}

#[pymethods]
impl PyTrie {
    /// Get the number of words in the trie
    fn __len__(&self) -> usize {
        self.trie.len()
    }

    /// Check if a word exists in the trie
    fn has_word(&self, word: &str) -> bool {
        let syls: Vec<&str> = word.split('་').filter(|s| !s.is_empty()).collect();
        self.trie.has_word(&syls)
    }

    fn __repr__(&self) -> String {
        format!("Trie(words={})", self.trie.len())
    }
}

/// Trie Builder - for building custom dictionaries
/// 
/// Example:
///     >>> from botok_rs import TrieBuilder
///     >>> builder = TrieBuilder()  # Without inflection
///     >>> builder = TrieBuilder.with_inflection()  # With auto-inflection
///     >>> builder.load_tsv("བཀྲ་ཤིས\tNOUN\t\t\t1000")
///     >>> trie = builder.build()
#[pyclass(name = "TrieBuilder")]
pub struct PyTrieBuilder {
    builder: TrieBuilder,
}

#[pymethods]
impl PyTrieBuilder {
    /// Create a new TrieBuilder without inflection
    #[new]
    fn new() -> Self {
        PyTrieBuilder {
            builder: TrieBuilder::new(),
        }
    }

    /// Create a new TrieBuilder with auto-inflection enabled
    /// 
    /// When inflection is enabled, all affixed forms of each word
    /// are automatically generated and added to the trie.
    #[staticmethod]
    fn with_inflection() -> Self {
        PyTrieBuilder {
            builder: TrieBuilder::with_inflection(),
        }
    }

    /// Enable or disable auto-inflection
    fn set_inflection(&mut self, enable: bool) {
        self.builder.set_inflection(enable);
    }

    /// Load words from a TSV string
    /// 
    /// Format: form\tpos\tlemma\tsense\tfreq
    /// Lines starting with # are comments.
    fn load_tsv(&mut self, tsv_content: &str) {
        self.builder.load_tsv(tsv_content);
    }

    /// Load words from a TSV file
    fn load_tsv_file(&mut self, path: &str) -> PyResult<()> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyIOError, _>(e.to_string()))?;
        self.builder.load_tsv(&content);
        Ok(())
    }

    /// Add a word with all its inflected forms (if inflection is enabled)
    #[pyo3(signature = (word, pos=None, lemma=None, freq=None))]
    fn add_word(&mut self, word: &str, pos: Option<&str>, lemma: Option<&str>, freq: Option<u32>) {
        let data = WordData {
            pos: pos.map(|s| s.to_string()),
            lemma: lemma.map(|s| s.to_string()),
            freq,
            ..Default::default()
        };
        self.builder.add_inflected_word(word, Some(data));
    }

    /// Deactivate a word and all its inflected forms
    fn deactivate_word(&mut self, word: &str) {
        self.builder.deactivate_inflected_word(word);
    }

    /// Build and return the Trie
    /// 
    /// Note: This consumes the builder. Create a new builder for additional tries.
    fn build(&mut self) -> PyTrie {
        // We need to swap out the builder since we can't consume self in PyO3
        let builder = std::mem::replace(&mut self.builder, TrieBuilder::new());
        PyTrie {
            trie: builder.build(),
        }
    }

    /// Get the current number of words in the trie being built
    fn __len__(&self) -> usize {
        self.builder.trie().len()
    }

    fn __repr__(&self) -> String {
        format!("TrieBuilder(words={})", self.builder.trie().len())
    }
}

/// Simple Tokenizer - syllable-level tokenization without dictionary
/// 
/// This tokenizer just splits text into syllables without dictionary lookup.
/// Useful for basic segmentation or when you don't have a dictionary.
/// 
/// Example:
///     >>> from botok_rs import SimpleTokenizer
///     >>> tokens = SimpleTokenizer.tokenize("བཀྲ་ཤིས་བདེ་ལེགས།")
///     >>> for t in tokens:
///     ...     print(t.text)
#[pyclass(name = "SimpleTokenizer")]
pub struct PySimpleTokenizer;

#[pymethods]
impl PySimpleTokenizer {
    #[new]
    fn new() -> Self {
        PySimpleTokenizer
    }

    /// Tokenize text into syllables (no dictionary lookup)
    /// 
    /// Args:
    ///     text: The Tibetan text to tokenize
    /// 
    /// Returns:
    ///     List of Token objects
    #[staticmethod]
    fn tokenize(text: &str) -> Vec<PyToken> {
        RustSimpleTokenizer::tokenize(text)
            .into_iter()
            .map(PyToken::from)
            .collect()
    }
}

/// Chunk text into typed segments (syllables, punctuation, etc.)
/// 
/// This is a lower-level function that segments text without tokenization.
/// 
/// Args:
///     text: The text to chunk
/// 
/// Returns:
///     List of tuples: (chunk_type, text, start, len)
#[pyfunction]
fn chunk<'py>(py: Python<'py>, text: &str) -> PyResult<Bound<'py, PyList>> {
    let chunker = Chunker::new(text);
    let chunks = chunker.make_chunks();

    let list = PyList::empty_bound(py);
    for chunk in chunks {
        let tuple = (
            match chunk.chunk_type {
                ChunkType::Text => "TEXT",
                ChunkType::Punct => "PUNCT",
                ChunkType::Num => "NUM",
                ChunkType::Sym => "SYM",
                ChunkType::Latin => "LATIN",
                ChunkType::Cjk => "CJK",
                ChunkType::Other => "OTHER",
            },
            &text[chunk.start..chunk.start + chunk.len],
            chunk.start,
            chunk.len,
        );
        list.append(tuple)?;
    }

    Ok(list)
}

/// Get syllables from Tibetan text
/// 
/// Args:
///     text: The Tibetan text
/// 
/// Returns:
///     List of syllable strings (without tsek)
#[pyfunction]
fn get_syls(text: &str) -> Vec<String> {
    let chunker = Chunker::new(text);
    let chunks = chunker.make_chunks();

    chunks
        .into_iter()
        .filter_map(|c| c.syl)
        .collect()
}

/// Tokenize text using simple syllable tokenization
/// 
/// This is a convenience function equivalent to SimpleTokenizer.tokenize()
/// 
/// Args:
///     text: The Tibetan text to tokenize
/// 
/// Returns:
///     List of Token objects
#[pyfunction]
fn tokenize_simple(text: &str) -> Vec<PyToken> {
    PySimpleTokenizer::tokenize(text)
}

/// Normalize raw Tibetan corpus text into a single cleaned line
///
/// Args:
///     text: The Tibetan text to normalize
///     strip_control: Drop Unicode category C characters except newlines
///
/// Returns:
///     The normalized text with all line breaks merged
#[pyfunction]
#[pyo3(signature = (text, strip_control=true))]
fn normalize_corpus(text: &str, strip_control: bool) -> String {
    crate::normalize::normalize_corpus_with_options(text, strip_control)
}

/// Normalize Tibetan punctuation (port of botok's normalize_punctuation)
///
/// Args:
///     text: The Tibetan text to normalize
///     use_gter_shad: Write shads as gter tsheg ༔
///     original_eol: Keep line breaks; if False, lines are joined
///     return_positions: Return (text, positions, counts) instead of text
///
/// Returns:
///     The normalized text, or a (text, positions, counts) tuple where
///     positions[j] is the character offset in the input that produced
///     character j of text (plus a final sentinel), and counts maps each
///     rule name to the number of changes it made
#[pyfunction]
#[pyo3(signature = (text, use_gter_shad=false, original_eol=true, return_positions=false))]
fn normalize_punctuation(
    py: Python<'_>,
    text: &str,
    use_gter_shad: bool,
    original_eol: bool,
    return_positions: bool,
) -> PyResult<PyObject> {
    use crate::punctuation::{normalize_punctuation_with_options, PunctuationOptions};

    let options = PunctuationOptions {
        use_gter_shad,
        original_eol,
    };
    let result = normalize_punctuation_with_options(text, options);
    if !return_positions {
        return Ok(result.text.into_py(py));
    }
    let counts = PyDict::new_bound(py);
    for (name, n) in result.counts {
        counts.set_item(name, n)?;
    }
    Ok((result.text, result.positions, counts).into_py(py))
}

/// Download a dialect pack from GitHub
/// 
/// Args:
///     dialect_name: Name of the dialect pack (default: "general")
///     base_path: Base path for dialect packs (optional)
///     version: Specific version to download (optional, defaults to latest)
/// 
/// Returns:
///     Path to the downloaded dialect pack
#[cfg(feature = "download")]
#[pyfunction]
#[pyo3(signature = (dialect_name=None, base_path=None, version=None))]
fn download_dialect_pack(
    dialect_name: Option<&str>,
    base_path: Option<&str>,
    version: Option<&str>,
) -> PyResult<String> {
    let dialect = dialect_name.unwrap_or(dialect_pack::DEFAULT_DIALECT_PACK);
    let base = base_path.map(std::path::Path::new);
    
    let path = dialect_pack::download_dialect_pack(dialect, base, version)
        .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
    
    Ok(path.to_string_lossy().to_string())
}

/// Get the path to a dialect pack
/// 
/// Args:
///     dialect_name: Name of the dialect pack (default: "general")
///     base_path: Base path for dialect packs (optional)
/// 
/// Returns:
///     Path to the dialect pack directory
#[cfg(feature = "download")]
#[pyfunction]
#[pyo3(signature = (dialect_name=None, base_path=None))]
fn get_dialect_pack_path(dialect_name: Option<&str>, base_path: Option<&str>) -> String {
    let dialect = dialect_name.unwrap_or(dialect_pack::DEFAULT_DIALECT_PACK);
    let base = base_path.map(std::path::Path::new);
    dialect_pack::dialect_pack_path(dialect, base).to_string_lossy().to_string()
}

/// Check if a dialect pack exists locally
/// 
/// Args:
///     dialect_name: Name of the dialect pack (default: "general")
///     base_path: Base path for dialect packs (optional)
/// 
/// Returns:
///     True if the dialect pack exists locally
#[cfg(feature = "download")]
#[pyfunction]
#[pyo3(signature = (dialect_name=None, base_path=None))]
fn dialect_pack_exists(dialect_name: Option<&str>, base_path: Option<&str>) -> bool {
    let dialect = dialect_name.unwrap_or(dialect_pack::DEFAULT_DIALECT_PACK);
    let base = base_path.map(std::path::Path::new);
    dialect_pack::dialect_pack_exists(dialect, base)
}

/// Get the default base path for dialect packs
/// 
/// Returns:
///     Default path where dialect packs are stored (~/Documents/botok-rs/dialect_packs/)
#[cfg(feature = "download")]
#[pyfunction]
fn get_default_base_path() -> String {
    dialect_pack::default_base_path().to_string_lossy().to_string()
}

/// A Python-compatible Sentence class
#[pyclass(name = "Sentence")]
#[derive(Clone)]
pub struct PySentence {
    #[pyo3(get)]
    pub tokens: Vec<PyToken>,
    #[pyo3(get)]
    pub word_count: usize,
    #[pyo3(get)]
    pub start_idx: usize,
    #[pyo3(get)]
    pub end_idx: usize,
}

#[pymethods]
impl PySentence {
    /// Get the text of this sentence
    fn text(&self) -> String {
        self.tokens.iter().map(|t| t.text.as_str()).collect()
    }

    /// Get the normalized text of this sentence
    fn normalized_text(&self) -> String {
        let text = self.text();
        text.replace("༑", "།")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn __repr__(&self) -> String {
        format!("Sentence(words={}, text='{}')", self.word_count, self.text())
    }

    fn __len__(&self) -> usize {
        self.tokens.len()
    }
}

/// A Python-compatible Paragraph class
#[pyclass(name = "Paragraph")]
#[derive(Clone)]
pub struct PyParagraph {
    #[pyo3(get)]
    pub sentences: Vec<PySentence>,
    #[pyo3(get)]
    pub word_count: usize,
}

#[pymethods]
impl PyParagraph {
    /// Get the text of this paragraph
    fn text(&self) -> String {
        self.sentences.iter().map(|s| s.text()).collect()
    }

    fn __repr__(&self) -> String {
        format!("Paragraph(sentences={}, words={})", self.sentences.len(), self.word_count)
    }

    fn __len__(&self) -> usize {
        self.sentences.len()
    }
}

/// Tokenize word tokens into sentences
/// 
/// Args:
///     tokens: List of Token objects from WordTokenizer
/// 
/// Returns:
///     List of Sentence objects
#[pyfunction]
fn sentence_tokenize(tokens: Vec<PyToken>) -> Vec<PySentence> {
    use crate::sentence::sentence_tokenize as rust_sentence_tokenize;
    use crate::token::Token as RustToken;

    // Convert PyTokens to RustTokens
    let rust_tokens: Vec<RustToken> = tokens.iter().map(|t| {
        let mut token = RustToken::with_text(
            t.text.clone(),
            t.start,
            t.len,
            match t.chunk_type.as_str() {
                "TEXT" => crate::token::ChunkType::Text,
                "PUNCT" => crate::token::ChunkType::Punct,
                "NUM" => crate::token::ChunkType::Num,
                "SYM" => crate::token::ChunkType::Sym,
                "LATIN" => crate::token::ChunkType::Latin,
                "CJK" => crate::token::ChunkType::Cjk,
                _ => crate::token::ChunkType::Other,
            },
        );
        token.pos = t.pos.clone();
        token.lemma = t.lemma.clone();
        token.freq = t.freq;
        token.syls = t.syls.clone();
        token.is_affix = t.is_affix;
        token.is_affix_host = t.is_affix_host;
        token.is_skrt = t.is_skrt;
        token
    }).collect();

    // Call the Rust sentence tokenizer
    let sentences = rust_sentence_tokenize(&rust_tokens);

    // Convert back to Python types
    sentences.into_iter().map(|s| {
        PySentence {
            tokens: s.tokens.into_iter().map(PyToken::from).collect(),
            word_count: s.word_count,
            start_idx: s.start_idx,
            end_idx: s.end_idx,
        }
    }).collect()
}

/// Tokenize word tokens into paragraphs
/// 
/// Args:
///     tokens: List of Token objects from WordTokenizer
/// 
/// Returns:
///     List of Paragraph objects
#[pyfunction]
fn paragraph_tokenize(tokens: Vec<PyToken>) -> Vec<PyParagraph> {
    use crate::sentence::paragraph_tokenize as rust_paragraph_tokenize;
    use crate::token::Token as RustToken;

    // Convert PyTokens to RustTokens
    let rust_tokens: Vec<RustToken> = tokens.iter().map(|t| {
        let mut token = RustToken::with_text(
            t.text.clone(),
            t.start,
            t.len,
            match t.chunk_type.as_str() {
                "TEXT" => crate::token::ChunkType::Text,
                "PUNCT" => crate::token::ChunkType::Punct,
                "NUM" => crate::token::ChunkType::Num,
                "SYM" => crate::token::ChunkType::Sym,
                "LATIN" => crate::token::ChunkType::Latin,
                "CJK" => crate::token::ChunkType::Cjk,
                _ => crate::token::ChunkType::Other,
            },
        );
        token.pos = t.pos.clone();
        token.lemma = t.lemma.clone();
        token.freq = t.freq;
        token.syls = t.syls.clone();
        token.is_affix = t.is_affix;
        token.is_affix_host = t.is_affix_host;
        token.is_skrt = t.is_skrt;
        token
    }).collect();

    // Call the Rust paragraph tokenizer
    let paragraphs = rust_paragraph_tokenize(&rust_tokens);

    // Convert back to Python types
    paragraphs.into_iter().map(|p| {
        PyParagraph {
            sentences: p.sentences.into_iter().map(|s| {
                PySentence {
                    tokens: s.tokens.into_iter().map(PyToken::from).collect(),
                    word_count: s.word_count,
                    start_idx: s.start_idx,
                    end_idx: s.end_idx,
                }
            }).collect(),
            word_count: p.word_count,
        }
    }).collect()
}

/// Create the Python module
#[pymodule]
fn botok_rs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyToken>()?;
    m.add_class::<PyWordTokenizer>()?;
    m.add_class::<PySimpleTokenizer>()?;
    m.add_class::<PyTrie>()?;
    m.add_class::<PyTrieBuilder>()?;
    m.add_class::<PySentence>()?;
    m.add_class::<PyParagraph>()?;
    m.add_function(wrap_pyfunction!(chunk, m)?)?;
    m.add_function(wrap_pyfunction!(get_syls, m)?)?;
    m.add_function(wrap_pyfunction!(tokenize_simple, m)?)?;
    m.add_function(wrap_pyfunction!(normalize_corpus, m)?)?;
    m.add_function(wrap_pyfunction!(normalize_punctuation, m)?)?;
    m.add_function(wrap_pyfunction!(sentence_tokenize, m)?)?;
    m.add_function(wrap_pyfunction!(paragraph_tokenize, m)?)?;
    
    // Dialect pack functions (only available with download feature)
    #[cfg(feature = "download")]
    {
        m.add_function(wrap_pyfunction!(download_dialect_pack, m)?)?;
        m.add_function(wrap_pyfunction!(get_dialect_pack_path, m)?)?;
        m.add_function(wrap_pyfunction!(dialect_pack_exists, m)?)?;
        m.add_function(wrap_pyfunction!(get_default_base_path, m)?)?;
    }

    // Add version
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;

    Ok(())
}
