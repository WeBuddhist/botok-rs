//! Dialect pack downloading and management.
//!
//! This module handles automatic downloading of dialect packs from GitHub,
//! similar to how Python botok works.

use std::fs::{self, File};
use std::io::{self, Cursor};
use std::path::{Path, PathBuf};

/// Default dialect pack name
pub const DEFAULT_DIALECT_PACK: &str = "general";

/// GitHub repository for dialect packs
const BOTOK_DATA_REPO: &str = "Esukhia/botok-data";

/// Get the default base path for dialect packs
/// Returns ~/Documents/botok-rs/dialect_packs/
pub fn default_base_path() -> PathBuf {
    #[cfg(feature = "download")]
    {
        dirs::document_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("botok-rs")
            .join("dialect_packs")
    }
    #[cfg(not(feature = "download"))]
    {
        PathBuf::from(".")
    }
}

/// Legacy Python botok base path: ~/Documents/pybo/dialect_packs/
///
/// Used only as a fallback when the default botok-rs location has no pack (ADR 0002).
pub fn legacy_pybo_base_path() -> PathBuf {
    #[cfg(feature = "download")]
    {
        dirs::document_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("pybo")
            .join("dialect_packs")
    }
    #[cfg(not(feature = "download"))]
    {
        PathBuf::from(".")
    }
}

/// Whether `path` looks like an installed dialect pack (has a `dictionary/` dir).
pub fn is_valid_dialect_pack(path: &Path) -> bool {
    path.is_dir() && path.join("dictionary").is_dir()
}

/// Get the path to a specific dialect pack under a single base (no legacy fallback).
pub fn dialect_pack_path(dialect_name: &str, base_path: Option<&Path>) -> PathBuf {
    let base = base_path
        .map(PathBuf::from)
        .unwrap_or_else(default_base_path);
    base.join(dialect_name)
}

/// Resolve a dialect pack under explicit primary/legacy bases.
///
/// Preference: primary if valid, else legacy if provided and valid.
pub fn resolve_dialect_pack_path_with_bases(
    dialect_name: &str,
    primary_base: &Path,
    legacy_base: Option<&Path>,
) -> Option<PathBuf> {
    let primary = primary_base.join(dialect_name);
    if is_valid_dialect_pack(&primary) {
        return Some(primary);
    }
    if let Some(legacy) = legacy_base {
        let legacy_path = legacy.join(dialect_name);
        if is_valid_dialect_pack(&legacy_path) {
            return Some(legacy_path);
        }
    }
    None
}

/// Resolve a dialect pack path with ADR 0002 fallback.
///
/// - If `base_path` is `Some`, only that base is searched (no legacy fallback).
/// - If `base_path` is `None`, try `default_base_path()` then `legacy_pybo_base_path()`.
pub fn resolve_dialect_pack_path(
    dialect_name: &str,
    base_path: Option<&Path>,
) -> Option<PathBuf> {
    match base_path {
        Some(base) => resolve_dialect_pack_path_with_bases(dialect_name, base, None),
        None => resolve_dialect_pack_path_with_bases(
            dialect_name,
            &default_base_path(),
            Some(&legacy_pybo_base_path()),
        ),
    }
}

/// Check if a dialect pack exists locally (including legacy pybo fallback when
/// `base_path` is `None`).
pub fn dialect_pack_exists(dialect_name: &str, base_path: Option<&Path>) -> bool {
    resolve_dialect_pack_path(dialect_name, base_path).is_some()
}

/// Get the latest release version from GitHub
#[cfg(feature = "download")]
fn get_latest_version() -> Result<String, DialectPackError> {
    let url = format!("https://api.github.com/repos/{}/releases/latest", BOTOK_DATA_REPO);
    
    let client = reqwest::blocking::Client::builder()
        .user_agent("botok-rs")
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| DialectPackError::Network(e.to_string()))?;
    
    let response = client.get(&url)
        .send()
        .map_err(|e| DialectPackError::Network(e.to_string()))?;
    
    if !response.status().is_success() {
        return Err(DialectPackError::Network(format!(
            "GitHub API returned status: {}", response.status()
        )));
    }
    
    let json: serde_json::Value = response.json()
        .map_err(|e| DialectPackError::Network(e.to_string()))?;
    
    json["tag_name"]
        .as_str()
        .map(String::from)
        .ok_or_else(|| DialectPackError::Network("Could not find tag_name in response".into()))
}

/// Download a dialect pack from GitHub
#[cfg(feature = "download")]
pub fn download_dialect_pack(
    dialect_name: &str,
    base_path: Option<&Path>,
    version: Option<&str>,
) -> Result<PathBuf, DialectPackError> {
    // Prefer an already-resolved local pack (botok-rs default, or legacy pybo).
    if let Some(existing) = resolve_dialect_pack_path(dialect_name, base_path) {
        return Ok(existing);
    }

    let base = base_path
        .map(PathBuf::from)
        .unwrap_or_else(default_base_path);
    
    // Create base directory if it doesn't exist
    fs::create_dir_all(&base)
        .map_err(|e| DialectPackError::Io(e.to_string()))?;
    
    let pack_path = base.join(dialect_name);
    
    // If already exists, return the path
    if is_valid_dialect_pack(&pack_path) {
        return Ok(pack_path);
    }
    
    // Get version (latest if not specified)
    let version = match version {
        Some(v) => v.to_string(),
        None => get_latest_version()?,
    };
    
    let url = format!(
        "https://github.com/{}/releases/download/{}/{}.zip",
        BOTOK_DATA_REPO, version, dialect_name
    );
    
    eprintln!("[INFO] Downloading {} dialect pack (version {})...", dialect_name, version);
    
    // Download the zip file
    let client = reqwest::blocking::Client::builder()
        .user_agent("botok-rs")
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| DialectPackError::Network(e.to_string()))?;
    
    let response = client.get(&url)
        .send()
        .map_err(|e| DialectPackError::Network(e.to_string()))?;
    
    if !response.status().is_success() {
        return Err(DialectPackError::Network(format!(
            "Failed to download dialect pack: HTTP {}", response.status()
        )));
    }
    
    let bytes = response.bytes()
        .map_err(|e| DialectPackError::Network(e.to_string()))?;
    
    // Extract the zip file
    let cursor = Cursor::new(bytes);
    let mut archive = zip::ZipArchive::new(cursor)
        .map_err(|e| DialectPackError::Zip(e.to_string()))?;
    
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)
            .map_err(|e| DialectPackError::Zip(e.to_string()))?;
        
        let outpath = match file.enclosed_name() {
            Some(path) => base.join(path),
            None => continue,
        };
        
        if file.name().ends_with('/') {
            fs::create_dir_all(&outpath)
                .map_err(|e| DialectPackError::Io(e.to_string()))?;
        } else {
            if let Some(p) = outpath.parent() {
                if !p.exists() {
                    fs::create_dir_all(p)
                        .map_err(|e| DialectPackError::Io(e.to_string()))?;
                }
            }
            let mut outfile = File::create(&outpath)
                .map_err(|e| DialectPackError::Io(e.to_string()))?;
            io::copy(&mut file, &mut outfile)
                .map_err(|e| DialectPackError::Io(e.to_string()))?;
        }
    }
    
    eprintln!("[INFO] Download completed!");
    
    Ok(pack_path)
}

/// Get a dialect pack, downloading if necessary
#[cfg(feature = "download")]
pub fn get_dialect_pack(
    dialect_name: &str,
    base_path: Option<&Path>,
) -> Result<PathBuf, DialectPackError> {
    download_dialect_pack(dialect_name, base_path, None)
}

/// Get the default dialect pack (general), downloading if necessary
#[cfg(feature = "download")]
pub fn get_default_dialect_pack() -> Result<PathBuf, DialectPackError> {
    get_dialect_pack(DEFAULT_DIALECT_PACK, None)
}

/// List all TSV files in a dialect pack's dictionary
pub fn list_dictionary_files(dialect_pack_path: &Path) -> io::Result<Vec<PathBuf>> {
    let dict_path = dialect_pack_path.join("dictionary");
    if !dict_path.is_dir() {
        return Ok(Vec::new());
    }
    
    let mut files = Vec::new();
    collect_tsv_files(&dict_path, &mut files)?;
    Ok(files)
}

/// List all TSV files in a dialect pack's adjustments
pub fn list_adjustment_files(dialect_pack_path: &Path) -> io::Result<Vec<PathBuf>> {
    let adj_path = dialect_pack_path.join("adjustments");
    if !adj_path.is_dir() {
        return Ok(Vec::new());
    }
    
    let mut files = Vec::new();
    collect_tsv_files(&adj_path, &mut files)?;
    Ok(files)
}

/// Collect TSV files under a pack component (`dictionary` / `adjustments`),
/// keyed by immediate subdirectory name (Python Config category).
pub fn list_pack_component_by_category(
    dialect_pack_path: &Path,
    component: &str,
) -> io::Result<std::collections::BTreeMap<String, Vec<PathBuf>>> {
    use std::collections::BTreeMap;

    let mut out: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    let root = dialect_pack_path.join(component);
    if !root.is_dir() {
        return Ok(out);
    }

    let mut dirs: Vec<_> = fs::read_dir(&root)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();

    for dir in dirs {
        let category = dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        if category.is_empty() {
            continue;
        }
        let mut files = Vec::new();
        collect_tsv_files(&dir, &mut files)?;
        files.sort();
        if !files.is_empty() {
            out.insert(category, files);
        }
    }
    Ok(out)
}

/// Build a trie from already-resolved category → TSV maps (Config merge-aware).
///
/// Loads `dictionary` then `adjustments` with Python WordTokenizer inflection:
/// on for `words` / `words_skrt`, off for `words_non_inflected`, then `remove`
/// overlays. Skips `rules` (AdjustTokens).
pub fn build_trie_from_category_maps(
    dictionary: &std::collections::BTreeMap<String, Vec<PathBuf>>,
    adjustments: &std::collections::BTreeMap<String, Vec<PathBuf>>,
) -> Result<crate::trie::Trie, DialectPackError> {
    use crate::trie::TrieBuilder;

    let mut builder = TrieBuilder::new();

    for categories in [dictionary, adjustments] {
        // Stable Python-like order: lexica first, then remove. Skip rules (AdjustTokens).
        for category in ["words", "words_skrt", "words_non_inflected"] {
            if let Some(files) = categories.get(category) {
                let inflect = category != "words_non_inflected";
                let skrt = category == "words_skrt";
                builder.set_inflection(inflect);
                builder.set_skrt(skrt);
                for file in files {
                    let content = fs::read_to_string(file)
                        .map_err(|e| DialectPackError::Io(format!("{}: {e}", file.display())))?;
                    builder.load_tsv(&content);
                }
            }
        }

        if let Some(files) = categories.get("remove") {
            builder.set_inflection(true);
            builder.set_skrt(false);
            for file in files {
                let content = fs::read_to_string(file)
                    .map_err(|e| DialectPackError::Io(format!("{}: {e}", file.display())))?;
                for line in content.lines() {
                    let line = line.trim();
                    if line.is_empty() || line.starts_with('#') {
                        continue;
                    }
                    let word = line.split('\t').next().unwrap_or(line);
                    builder.deactivate_inflected_word(word);
                }
            }
        }
    }

    Ok(builder.build())
}

/// Build a trie from a dialect pack the way Python WordTokenizer does.
pub fn build_trie_from_dialect_pack(
    dialect_pack_path: &Path,
) -> Result<crate::trie::Trie, DialectPackError> {
    let dictionary = list_pack_component_by_category(dialect_pack_path, "dictionary")
        .map_err(|e| DialectPackError::Io(e.to_string()))?;
    let adjustments = list_pack_component_by_category(dialect_pack_path, "adjustments")
        .map_err(|e| DialectPackError::Io(e.to_string()))?;
    build_trie_from_category_maps(&dictionary, &adjustments)
}

fn collect_tsv_files(dir: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    if dir.is_dir() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                collect_tsv_files(&path, files)?;
            } else if path.extension().map_or(false, |ext| ext == "tsv") {
                files.push(path);
            }
        }
    }
    Ok(())
}

/// Errors that can occur when working with dialect packs
#[derive(Debug)]
pub enum DialectPackError {
    /// Network error during download
    Network(String),
    /// Error extracting zip file
    Zip(String),
    /// IO error
    Io(String),
    /// Dialect pack not found
    NotFound(String),
}

impl std::fmt::Display for DialectPackError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DialectPackError::Network(msg) => write!(f, "Network error: {}", msg),
            DialectPackError::Zip(msg) => write!(f, "Zip error: {}", msg),
            DialectPackError::Io(msg) => write!(f, "IO error: {}", msg),
            DialectPackError::NotFound(msg) => write!(f, "Dialect pack not found: {}", msg),
        }
    }
}

impl std::error::Error for DialectPackError {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("botok-rs-{}-{}", label, nanos));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn write_fake_pack(base: &Path, name: &str) -> PathBuf {
        let pack = base.join(name);
        fs::create_dir_all(pack.join("dictionary")).expect("create dictionary");
        pack
    }

    #[test]
    fn test_default_base_path() {
        let path = default_base_path();
        assert!(path.to_string_lossy().contains("botok-rs"));
    }

    #[test]
    fn test_legacy_pybo_base_path() {
        let path = legacy_pybo_base_path();
        assert!(path.to_string_lossy().contains("pybo"));
        assert!(path.to_string_lossy().contains("dialect_packs"));
    }

    #[test]
    fn test_dialect_pack_path() {
        let path = dialect_pack_path("general", None);
        assert!(path.to_string_lossy().contains("general"));
    }

    #[test]
    fn resolve_prefers_primary_when_both_exist() {
        let primary = unique_temp_dir("primary");
        let legacy = unique_temp_dir("legacy");
        let primary_pack = write_fake_pack(&primary, "general");
        let _legacy_pack = write_fake_pack(&legacy, "general");

        let resolved =
            resolve_dialect_pack_path_with_bases("general", &primary, Some(&legacy)).unwrap();
        assert_eq!(resolved, primary_pack);

        fs::remove_dir_all(primary).ok();
        fs::remove_dir_all(legacy).ok();
    }

    #[test]
    fn resolve_falls_back_to_legacy_when_primary_missing() {
        let primary = unique_temp_dir("primary-empty");
        let legacy = unique_temp_dir("legacy-only");
        let legacy_pack = write_fake_pack(&legacy, "general");

        let resolved =
            resolve_dialect_pack_path_with_bases("general", &primary, Some(&legacy)).unwrap();
        assert_eq!(resolved, legacy_pack);

        fs::remove_dir_all(primary).ok();
        fs::remove_dir_all(legacy).ok();
    }

    #[test]
    fn resolve_with_explicit_base_skips_legacy() {
        let primary = unique_temp_dir("explicit");
        let legacy = unique_temp_dir("legacy-ignored");
        let _legacy_pack = write_fake_pack(&legacy, "general");

        // Explicit base only: no fallback even if legacy has the pack.
        assert!(resolve_dialect_pack_path("general", Some(&primary)).is_none());

        fs::remove_dir_all(primary).ok();
        fs::remove_dir_all(legacy).ok();
    }

    #[test]
    fn build_trie_inflects_words_not_particles() {
        let base = unique_temp_dir("inflect-pack");
        let pack = write_fake_pack(&base, "mini");
        let words_dir = pack.join("dictionary/words");
        let particles_dir = pack.join("dictionary/words_non_inflected");
        fs::create_dir_all(&words_dir).unwrap();
        fs::create_dir_all(&particles_dir).unwrap();
        // བུམ་པ should get affixed form བུམ་པར when inflected
        fs::write(
            words_dir.join("words.tsv"),
            "བུམ་པ\tNOUN\t\t\t100\n",
        )
        .unwrap();
        // particles stay non-inflected
        fs::write(
            particles_dir.join("particles.tsv"),
            "གིས\tPART\tགིས\t\t50\n",
        )
        .unwrap();

        let trie = build_trie_from_dialect_pack(&pack).expect("build trie");
        assert!(trie.has_word(&["བུམ", "པ"]), "base form present");
        assert!(
            trie.has_word(&["བུམ", "པར"]),
            "inflected la-form should be generated for words/"
        );
        assert!(trie.has_word(&["གིས"]), "particle present");
        // A particle should not gain the full la-affix family just from being loaded
        // (གིསར is not a real particle form we expect from inflection of གིས).
        assert!(
            !trie.has_word(&["གིསར"]),
            "words_non_inflected must not be auto-inflected"
        );

        fs::remove_dir_all(base).ok();
    }
}

