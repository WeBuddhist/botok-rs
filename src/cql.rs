//! CQL subset for AdjustTokens (ADR 0001).
//!
//! Supports the token patterns used by dialect-pack rule TSVs:
//! `[pos="X"]`, `["text"]`, `["text" & pos="X"]`, `[]`, and sequences of those.
//! Interval operators (`{}`, `?`, `+`, `*`) are rejected with a clear error.

use crate::token::Token;
use once_cell::sync::OnceCell;
use regex::Regex;

const DEFAULT_FIELD: &str = "text_cleaned";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CqlError {
    pub message: String,
}

impl std::fmt::Display for CqlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for CqlError {}

#[derive(Debug, Clone)]
struct AttrExpr {
    attribute: String,
    negate: bool,
    values: Vec<String>,
    /// `values` as regexes, compiled once at the first match instead of for every token.
    patterns: OnceCell<Vec<Option<Regex>>>,
}

#[derive(Debug, Clone)]
pub struct TokenExpr {
    attrs: Vec<AttrExpr>,
}

#[derive(Debug, Clone)]
pub struct Query {
    pub tokens: Vec<TokenExpr>,
}

// Query is used inside AdjustTokens Debug.

impl Query {
    pub fn parse(s: &str) -> Result<Self, CqlError> {
        let mut tokens = Vec::new();
        let chars: Vec<char> = s.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if chars[i].is_whitespace() {
                i += 1;
                continue;
            }
            let (tok, next) = TokenExpr::parse(&chars, i)?;
            tokens.push(tok);
            i = next;
            // Reject interval operators after a token expression.
            if i < chars.len() && matches!(chars[i], '{' | '?' | '+' | '*') {
                return Err(CqlError {
                    message: format!(
                        "CQL interval operator {:?} not supported in AdjustTokens subset at index {i}",
                        chars[i]
                    ),
                });
            }
        }
        Ok(Query { tokens })
    }

    pub fn span(&self) -> usize {
        self.tokens.len().saturating_sub(1)
    }

    /// True if `tokens` (exact window) matches this query.
    pub fn matches_window(&self, tokens: &[Token]) -> bool {
        if tokens.len() != self.tokens.len() {
            return false;
        }
        self.tokens
            .iter()
            .zip(tokens.iter())
            .all(|(expr, tok)| expr.matches(tok))
    }
}

impl TokenExpr {
    fn parse(chars: &[char], mut i: usize) -> Result<(Self, usize), CqlError> {
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i >= chars.len() {
            return Err(CqlError {
                message: "unexpected end of CQL".into(),
            });
        }

        let mut attrs = Vec::new();
        if chars[i] == '"' {
            let (attr, next) = AttrExpr::parse(chars, i)?;
            attrs.push(attr);
            return Ok((TokenExpr { attrs }, next));
        }
        if chars[i] != '[' {
            return Err(CqlError {
                message: format!("expected '[' or '\"' at index {i}"),
            });
        }
        i += 1;
        loop {
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
            if i >= chars.len() {
                return Err(CqlError {
                    message: "unclosed '[' in CQL".into(),
                });
            }
            if chars[i] == ']' {
                i += 1;
                break;
            }
            if chars[i] == '&' {
                i += 1;
                let (attr, next) = AttrExpr::parse(chars, i)?;
                attrs.push(attr);
                i = next;
                continue;
            }
            if attrs.is_empty() {
                let (attr, next) = AttrExpr::parse(chars, i)?;
                attrs.push(attr);
                i = next;
                continue;
            }
            return Err(CqlError {
                message: format!("unexpected {:?} in token expression at {i}", chars[i]),
            });
        }
        Ok((TokenExpr { attrs }, i))
    }

    fn matches(&self, token: &Token) -> bool {
        if self.attrs.is_empty() {
            return true; // []
        }
        self.attrs.iter().all(|a| a.matches(token))
    }
}

impl AttrExpr {
    fn parse(chars: &[char], mut i: usize) -> Result<(Self, usize), CqlError> {
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i >= chars.len() {
            return Err(CqlError {
                message: "expected attribute expression".into(),
            });
        }

        let (attribute, operator_start) = if chars[i] == '"' {
            (DEFAULT_FIELD.to_string(), i)
        } else {
            let start = i;
            while i < chars.len() && !matches!(chars[i], ' ' | '!' | '=' | '>' | '<') {
                i += 1;
            }
            if start == i {
                return Err(CqlError {
                    message: "expected attribute name".into(),
                });
            }
            let attribute: String = chars[start..i].iter().collect();
            while i < chars.len() && chars[i] == ' ' {
                i += 1;
            }
            (attribute, i)
        };

        let mut negate = false;
        if chars.get(operator_start) == Some(&'!') {
            // only valid as "!="
            if chars.get(operator_start + 1) != Some(&'=') {
                return Err(CqlError {
                    message: "expected '!=' operator".into(),
                });
            }
            negate = true;
            i = operator_start + 2;
        } else if chars.get(operator_start) == Some(&'=') {
            i = operator_start + 1;
        } else if attribute.as_str() == DEFAULT_FIELD && chars.get(operator_start) == Some(&'"') {
            // bare quoted string: text_cleaned="..."
            i = operator_start;
        } else {
            return Err(CqlError {
                message: format!("expected '=' or '!=' at {operator_start}"),
            });
        }

        while i < chars.len() && chars[i] == ' ' {
            i += 1;
        }
        if chars.get(i) != Some(&'"') {
            return Err(CqlError {
                message: format!("expected quoted value at {i}"),
            });
        }
        i += 1;
        let mut value = String::new();
        while i < chars.len() {
            if chars[i] == '"' && chars.get(i.wrapping_sub(1)) != Some(&'\\') {
                break;
            }
            value.push(chars[i]);
            i += 1;
        }
        if i >= chars.len() || chars[i] != '"' {
            return Err(CqlError {
                message: "unterminated CQL string".into(),
            });
        }
        i += 1;
        let values: Vec<String> = value.split('|').map(|s| s.to_string()).collect();
        Ok((
            AttrExpr {
                attribute,
                negate,
                values,
                patterns: OnceCell::new(),
            },
            i,
        ))
    }

    fn matches(&self, token: &Token) -> bool {
        let field = token_attr(token, &self.attribute);
        // Python compiles ^pat$ as regex; for literal rule values this is exact match.
        let patterns = self.patterns.get_or_init(|| {
            self.values
                .iter()
                .map(|pat| Regex::new(&format!("^{pat}$")).ok())
                .collect()
        });
        let matched = patterns
            .iter()
            .any(|re| re.as_ref().is_some_and(|re| re.is_match(&field)));
        if self.negate {
            !matched
        } else {
            matched
        }
    }
}

fn token_attr(token: &Token, name: &str) -> String {
    match name {
        "text" => token.text.clone(),
        "text_cleaned" => {
            let cleaned = token.text_cleaned();
            if cleaned.is_empty() {
                token.text.clone()
            } else {
                cleaned
            }
        }
        "pos" => token.pos.clone().unwrap_or_default(),
        "lemma" => token.lemma.clone().unwrap_or_default(),
        _ => String::new(),
    }
}

/// Parse replacement CQL into per-token attribute maps (Python `parse_cql_query`).
pub fn parse_replace_cql(query: &str) -> Result<Vec<std::collections::HashMap<String, String>>, CqlError> {
    let q = Query::parse(query)?;
    let mut out = Vec::new();
    for tok in q.tokens {
        let mut map = std::collections::HashMap::new();
        for attr in tok.attrs {
            let value = attr.values.first().cloned().unwrap_or_default();
            map.insert(attr.attribute, value);
        }
        out.push(map);
    }
    Ok(out)
}

pub fn apply_replace_attrs(token: &mut Token, changes: &str) -> Result<(), CqlError> {
    let parsed = parse_replace_cql(changes)?;
    if parsed.len() != 1 {
        return Err(CqlError {
            message: format!(
                "replace CQL must describe exactly one token, got {}",
                parsed.len()
            ),
        });
    }
    for (attr, value) in &parsed[0] {
        match attr.as_str() {
            "pos" => token.pos = Some(value.clone()),
            "lemma" => token.lemma = Some(value.clone()),
            "text" => token.text = value.clone(),
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tok(text: &str, pos: &str) -> Token {
        let mut t = Token::with_text(text.to_string(), 0, text.len(), crate::token::ChunkType::Text);
        t.pos = Some(pos.to_string());
        t
    }

    #[test]
    fn parses_and_matches_pos_sequence() {
        let q = Query::parse(r#"[pos="DET"] [pos="SCONJ"]"#).unwrap();
        assert!(q.matches_window(&[tok("a", "DET"), tok("b", "SCONJ")]));
        assert!(!q.matches_window(&[tok("a", "NOUN"), tok("b", "SCONJ")]));
    }

    #[test]
    fn matches_bare_text_and_empty_slot() {
        let q = Query::parse(r#"["སུ་"] [] [pos="ADP"]"#).unwrap();
        assert!(q.matches_window(&[
            tok("སུ་", "X"),
            tok("anything", "Y"),
            tok("la", "ADP")
        ]));
    }

    #[test]
    fn apply_pos_replace() {
        let mut t = tok("x", "SCONJ");
        apply_replace_attrs(&mut t, r#"[pos="ADP"]"#).unwrap();
        assert_eq!(t.pos.as_deref(), Some("ADP"));
    }
}
