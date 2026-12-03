//! AdjustTokens: apply dialect-pack CQL rules after dagdra/lemmas.

use std::fs;
use std::path::{Path, PathBuf};

use crate::cql::{apply_replace_attrs, parse_replace_cql, CqlError, Query};
use crate::token::{ChunkType, Token};

#[derive(Debug, Clone)]
pub struct AdjustRule {
    pub matchcql: String,
    pub matchidx: usize,
    pub operation: AdjustOp,
    pub splitidx: Option<usize>,
    pub splitmode: Option<SplitMode>,
    pub replacecql: String,
    pub source: String,
    pub line: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdjustOp {
    Replace,
    Merge,
    Split,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitMode {
    Syl,
    Char,
}

#[derive(Debug)]
pub enum AdjustError {
    Cql(CqlError),
    Io(String),
    Syntax { source: String, line: usize, message: String },
    UnsupportedOp { source: String, line: usize, op: String },
}

impl std::fmt::Display for AdjustError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AdjustError::Cql(e) => write!(f, "{e}"),
            AdjustError::Io(e) => write!(f, "IO error: {e}"),
            AdjustError::Syntax {
                source,
                line,
                message,
            } => write!(f, "{source}:{line}: {message}"),
            AdjustError::UnsupportedOp {
                source,
                line,
                op,
            } => write!(f, "{source}:{line}: unsupported AdjustTokens op {op:?}"),
        }
    }
}

impl std::error::Error for AdjustError {}

/// Post-tokenization CQL adjustments (Python `AdjustTokens`).
#[derive(Debug)]
pub struct AdjustTokens {
    rules: Vec<(AdjustRule, Query)>,
}

impl AdjustTokens {
    pub fn from_rule_files(paths: &[PathBuf]) -> Result<Self, AdjustError> {
        let mut rules = Vec::new();
        let mut sorted = paths.to_vec();
        sorted.sort();
        for path in sorted {
            load_rules_file(&path, &mut rules)?;
        }
        Ok(AdjustTokens { rules })
    }

    pub fn from_tsv_content(content: &str, source: &str) -> Result<Self, AdjustError> {
        let mut rules = Vec::new();
        parse_rules_content(content, source, &mut rules)?;
        Ok(AdjustTokens { rules })
    }

    /// Apply all AdjustTokens ops (`=`, `+`, `:`, `::`).
    pub fn adjust(&self, tokens: &mut Vec<Token>) -> Result<(), AdjustError> {
        for (rule, query) in &self.rules {
            match rule.operation {
                AdjustOp::Replace => replace_on_matches(tokens, query, rule)?,
                AdjustOp::Merge => {
                    *tokens = merge_on_matches(tokens, query, rule)?;
                }
                AdjustOp::Split => {
                    let mode = rule.splitmode.unwrap_or(SplitMode::Syl);
                    *tokens = split_on_matches(tokens, query, rule, mode)?;
                }
            }
        }
        Ok(())
    }

    /// Apply only `=` rules (general pack path).
    pub fn adjust_replace_only(&self, tokens: &mut Vec<Token>) -> Result<(), AdjustError> {
        for (rule, query) in &self.rules {
            if rule.operation == AdjustOp::Replace {
                replace_on_matches(tokens, query, rule)?;
            }
        }
        Ok(())
    }

    pub fn rules(&self) -> impl Iterator<Item = &AdjustRule> {
        self.rules.iter().map(|(r, _)| r)
    }
}

fn replace_on_matches(
    tokens: &mut [Token],
    query: &Query,
    rule: &AdjustRule,
) -> Result<(), AdjustError> {
    let span = query.span();
    let replace_idx = rule.matchidx.saturating_sub(1);
    let mut i = 0;
    while i + span < tokens.len() {
        if query.matches_window(&tokens[i..=i + span]) {
            let idx = i + replace_idx;
            if idx < tokens.len() && !rule.replacecql.is_empty() {
                apply_replace_attrs(&mut tokens[idx], &rule.replacecql).map_err(AdjustError::Cql)?;
            }
        }
        i += 1;
    }
    Ok(())
}

fn merge_on_matches(
    tokens: &[Token],
    query: &Query,
    rule: &AdjustRule,
) -> Result<Vec<Token>, AdjustError> {
    let span = query.span();
    let replace_idx = rule.matchidx.saturating_sub(1);
    let mut out = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        if i + span < tokens.len() && query.matches_window(&tokens[i..=i + span]) {
            let idx = i + replace_idx;
            for t in &tokens[i..idx] {
                out.push(t.clone());
            }
            if idx + 1 >= tokens.len() {
                out.push(tokens[idx].clone());
                i = idx + 1;
                continue;
            }
            let mut merged = token_merge(&tokens[idx], &tokens[idx + 1]);
            if !rule.replacecql.is_empty() {
                apply_replace_attrs(&mut merged, &rule.replacecql).map_err(AdjustError::Cql)?;
            }
            out.push(merged);
            i = idx + 1; // Python advances once after merge helper consumed token2 via i+=1 then loop i+=1
            // Mirrors MergingMatcher: after merge, i points at token2, then outer i+=1 skips past it.
            i += 1;
        } else {
            out.push(tokens[i].clone());
            i += 1;
        }
    }
    Ok(out)
}

fn split_on_matches(
    tokens: &[Token],
    query: &Query,
    rule: &AdjustRule,
    mode: SplitMode,
) -> Result<Vec<Token>, AdjustError> {
    let span = query.span();
    let replace_idx = rule.matchidx.saturating_sub(1);
    let split_idx = rule.splitidx.unwrap_or(1);
    let mut out = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        if i + span < tokens.len() && query.matches_window(&tokens[i..=i + span]) {
            let idx = i + replace_idx;
            for t in &tokens[i..idx] {
                out.push(t.clone());
            }
            let parts = token_split(&tokens[idx], split_idx, mode, &rule.replacecql)?;
            out.extend(parts);
            i = idx; // Python then does i+=1 at end of loop
            i += 1;
        } else {
            out.push(tokens[i].clone());
            i += 1;
        }
    }
    Ok(out)
}

/// Low-level merge primitive (Python `TokenMerge` / MergingMatcher substrate).
pub fn token_merge(a: &Token, b: &Token) -> Token {
    let mut merged = a.clone();
    merged.text.push_str(&b.text);
    merged.len += b.len;
    merged.syls.extend(b.syls.iter().cloned());
    if merged.lemma.is_none() {
        merged.lemma = b.lemma.clone();
    }
    // Clear lemma like Python __del_lemma when merging hosts
    merged.lemma = None;
    merged
}

/// Low-level split primitive (Python `TokenSplit` / SplittingMatcher substrate).
///
/// `split_idx` is 1-based. `mode` selects syllable (`:`) or character (`::`) split.
pub fn token_split(
    token: &Token,
    split_idx: usize,
    mode: SplitMode,
    replacecql: &str,
) -> Result<Vec<Token>, AdjustError> {
    if mode == SplitMode::Syl && token.syls.len() <= 1 {
        return Ok(vec![token.clone()]);
    }

    let byte_idx = match mode {
        SplitMode::Char => {
            // split_idx is 1-based character index into text
            let chars: Vec<(usize, char)> = token.text.char_indices().collect();
            if split_idx == 0 || split_idx > chars.len() {
                return Ok(vec![token.clone()]);
            }
            chars[split_idx - 1].0 + chars[split_idx - 1].1.len_utf8()
        }
        SplitMode::Syl => {
            // split after syllable `split_idx` (1-based) using reconstructed syl boundaries
            if split_idx == 0 || split_idx > token.syls.len() {
                return Ok(vec![token.clone()]);
            }
            let left = token.syls[..split_idx].join("་");
            // Prefer matching against token.text prefix
            if token.text.starts_with(&left) {
                left.len()
            } else if token.text.starts_with(&(left.clone() + "་")) {
                left.len() + '་'.len_utf8()
            } else {
                // Fall back: split by syllable count on text with tseks
                let parts: Vec<&str> = token.text.split('་').filter(|s| !s.is_empty()).collect();
                if split_idx > parts.len() {
                    return Ok(vec![token.clone()]);
                }
                parts[..split_idx].join("་").len()
                    + if token.text.contains('་') {
                        '་'.len_utf8()
                    } else {
                        0
                    }
            }
        }
    };

    if byte_idx == 0 || byte_idx >= token.text.len() {
        return Ok(vec![token.clone()]);
    }

    let mut first = token.clone();
    let mut second = token.clone();
    first.text = token.text[..byte_idx].to_string();
    second.text = token.text[byte_idx..].to_string();
    first.len = first.text.len();
    second.len = second.text.len();
    second.start = token.start + byte_idx;

    match mode {
        SplitMode::Syl => {
            first.syls = token.syls[..split_idx.min(token.syls.len())].to_vec();
            second.syls = token.syls[split_idx.min(token.syls.len())..].to_vec();
        }
        SplitMode::Char => {
            // Best-effort: leave syls on first if unknown
            first.syls = token.syls.clone();
            second.syls.clear();
            second.chunk_type = ChunkType::Text;
        }
    }

    if !replacecql.is_empty() {
        let changes = parse_replace_cql(replacecql).map_err(AdjustError::Cql)?;
        if changes.len() == 2 {
            for (attr, value) in &changes[0] {
                apply_one_attr(&mut first, attr, value);
            }
            for (attr, value) in &changes[1] {
                apply_one_attr(&mut second, attr, value);
            }
        } else if changes.len() == 1 {
            apply_replace_attrs(&mut first, replacecql).map_err(AdjustError::Cql)?;
        }
    }

    Ok(vec![first, second])
}

fn apply_one_attr(token: &mut Token, attr: &str, value: &str) {
    match attr {
        "pos" => token.pos = Some(value.to_string()),
        "lemma" => token.lemma = Some(value.to_string()),
        "text" => token.text = value.to_string(),
        _ => {}
    }
}

fn load_rules_file(path: &Path, out: &mut Vec<(AdjustRule, Query)>) -> Result<(), AdjustError> {
    let content = fs::read_to_string(path).map_err(|e| AdjustError::Io(format!("{}: {e}", path.display())))?;
    parse_rules_content(&content, &path.display().to_string(), out)
}

fn parse_rules_content(
    content: &str,
    source: &str,
    out: &mut Vec<(AdjustRule, Query)>,
) -> Result<(), AdjustError> {
    for (lineno, raw) in content.lines().enumerate() {
        let line_no = lineno + 1;
        let line = strip_comment(raw).trim().to_string();
        if line.is_empty() {
            continue;
        }
        // Skip header
        if line_no == 1 && line.starts_with("#matchcql") {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() != 4 {
            return Err(AdjustError::Syntax {
                source: source.into(),
                line: line_no,
                message: format!(
                    "expected 4 columns (matchcql, idx, op, replacecql), got {}",
                    cols.len()
                ),
            });
        }
        let rule = parse_rule(cols[0], cols[1], cols[2], cols[3], source, line_no)?;
        let query = Query::parse(&rule.matchcql).map_err(|e| AdjustError::Syntax {
            source: source.into(),
            line: line_no,
            message: e.message,
        })?;
        out.push((rule, query));
    }
    Ok(())
}

fn strip_comment(line: &str) -> &str {
    match line.find('#') {
        Some(0) => "", // full-line comment
        Some(_) => {
            // Whole-line comments only when # is first non-space.
            let trimmed = line.trim_start();
            if trimmed.starts_with('#') {
                ""
            } else {
                line
            }
        }
        None => line,
    }
}

fn parse_rule(
    matchcql: &str,
    idx: &str,
    op: &str,
    replacecql: &str,
    source: &str,
    line: usize,
) -> Result<AdjustRule, AdjustError> {
    if idx.is_empty() {
        return Err(AdjustError::Syntax {
            source: source.into(),
            line,
            message: "missing index".into(),
        });
    }
    let (matchidx, splitidx) = if let Some((a, b)) = idx.split_once('-') {
        if op != ":" && op != "::" {
            return Err(AdjustError::Syntax {
                source: source.into(),
                line,
                message: "double index only allowed for split ops".into(),
            });
        }
        (
            a.parse::<usize>().map_err(|_| AdjustError::Syntax {
                source: source.into(),
                line,
                message: format!("bad match index {a:?}"),
            })?,
            Some(b.parse::<usize>().map_err(|_| AdjustError::Syntax {
                source: source.into(),
                line,
                message: format!("bad split index {b:?}"),
            })?),
        )
    } else {
        (
            idx.parse::<usize>().map_err(|_| AdjustError::Syntax {
                source: source.into(),
                line,
                message: format!("bad index {idx:?}"),
            })?,
            None,
        )
    };

    let (operation, splitmode) = match op {
        "=" => (AdjustOp::Replace, None),
        "+" => (AdjustOp::Merge, None),
        ":" => (AdjustOp::Split, Some(SplitMode::Syl)),
        "::" => (AdjustOp::Split, Some(SplitMode::Char)),
        other => {
            return Err(AdjustError::UnsupportedOp {
                source: source.into(),
                line,
                op: other.to_string(),
            });
        }
    };

    Ok(AdjustRule {
        matchcql: matchcql.to_string(),
        matchidx,
        operation,
        splitidx,
        splitmode,
        replacecql: replacecql.to_string(),
        source: source.to_string(),
        line,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token::Token;

    fn tok(text: &str, pos: &str) -> Token {
        let mut t = Token::with_text(text.to_string(), 0, text.len(), crate::token::ChunkType::Text);
        t.pos = Some(pos.to_string());
        t
    }

    #[test]
    fn replace_changes_matched_pos() {
        let adj = AdjustTokens::from_tsv_content(
            "[pos=\"DET\"] [pos=\"SCONJ\"]\t2\t=\t[pos=\"ADP\"]\n",
            "test.tsv",
        )
        .unwrap();
        let mut tokens = vec![tok("de", "DET"), tok("nas", "SCONJ")];
        adj.adjust_replace_only(&mut tokens).unwrap();
        assert_eq!(tokens[1].pos.as_deref(), Some("ADP"));
    }

    #[test]
    fn malformed_rule_names_file_and_line() {
        let err = AdjustTokens::from_tsv_content("only\ttwo\tcols\n", "rules.tsv").unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("rules.tsv:1"), "{msg}");
    }

    #[test]
    fn merge_op_joins_two_tokens() {
        let adj = AdjustTokens::from_tsv_content(
            "[pos=\"NOUN\"] [pos=\"PART\"]\t1\t+\t[pos=\"NOUN\"]\n",
            "merge.tsv",
        )
        .unwrap();
        let mut tokens = vec![tok("བུམ་", "NOUN"), tok("པར་", "PART")];
        adj.adjust(&mut tokens).unwrap();
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].text, "བུམ་པར་");
        assert_eq!(tokens[0].pos.as_deref(), Some("NOUN"));
    }

    #[test]
    fn split_syl_op_divides_token() {
        let mut host = tok("བུམ་པར་", "NOUN");
        host.syls = vec!["བུམ".into(), "པར".into()];
        let adj = AdjustTokens::from_tsv_content(
            "[pos=\"NOUN\"]\t1-1\t:\t[pos=\"NOUN\"] [pos=\"PART\"]\n",
            "split.tsv",
        )
        .unwrap();
        let mut tokens = vec![host];
        adj.adjust(&mut tokens).unwrap();
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].pos.as_deref(), Some("NOUN"));
        assert_eq!(tokens[1].pos.as_deref(), Some("PART"));
    }
}
