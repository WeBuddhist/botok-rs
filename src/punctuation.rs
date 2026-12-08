//! Tibetan punctuation normalization ported from Python botok's
//! `utils.lenient_normalization.normalize_punctuation`.
//!
//! Rules run in a fixed order, each over the output of the previous one.
//! Positions and counts follow Python: positions are character (not byte)
//! offsets into the input.

use fancy_regex::Regex;
use once_cell::sync::Lazy;

const LETTER: &str = "\u{0f40}-\u{0fbc}";
const VOWELS: &str = "\u{0f71}-\u{0f87}";
const VOWELS_NO_VISARGA: &str = "\u{0f71}-\u{0f7e}\u{0f80}-\u{0f87}";
const YIG_MGO: &str = "\u{0f01}-\u{0f08}\u{0f09}\u{0f0a}\u{0fd0}\u{0fd1}\u{0fd3}\u{0fd4}";
const OPENING: &str = "\u{0f04}\u{0f05}\u{0f0d} \u{0f0d}";

/// Options for [`normalize_punctuation_with_options`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PunctuationOptions {
    /// Write shads as gter tsheg `༔` (the ཀ/ག/ཤ convention then no longer applies).
    pub use_gter_shad: bool,
    /// Keep line breaks; when false, lines are joined.
    pub original_eol: bool,
}

impl Default for PunctuationOptions {
    fn default() -> Self {
        Self {
            use_gter_shad: false,
            original_eol: true,
        }
    }
}

/// Result of [`normalize_punctuation_with_options`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PunctuationNormalization {
    /// The normalized text.
    pub text: String,
    /// `positions[j]` is the character offset in the input that produced
    /// character `j` of `text`, plus a final sentinel equal to the input length.
    pub positions: Vec<usize>,
    /// Number of changes made by each rule that changed something, in rule order.
    pub counts: Vec<(&'static str, usize)>,
}

type Captures<'t> = fancy_regex::Captures<'t, str>;

type ReplaceFn = fn(&Captures, &str) -> String;

enum Replacement {
    Text(&'static str),
    Func(ReplaceFn),
}

struct Rule {
    name: &'static str,
    regex: Regex,
    replacement: Replacement,
}

fn rule(name: &'static str, pattern: &str, replacement: Replacement) -> Rule {
    Rule {
        name,
        regex: Regex::new(pattern).unwrap(),
        replacement,
    }
}

fn group<'t>(caps: &Captures<'t>, i: usize) -> &'t str {
    caps.get(i).map_or("", |m| m.as_str())
}

fn at_eol(caps: &Captures, s: &str) -> bool {
    let end = caps.get(0).unwrap().end();
    end == s.len() || s[end..].starts_with('\n')
}

fn in_class(c: Option<char>, lo: char, hi: char) -> bool {
    c.is_some_and(|c| (lo..=hi).contains(&c))
}

fn yig_mgo(caps: &Captures, _s: &str) -> String {
    if caps.get(1).is_some() { OPENING } else { "" }.to_string()
}

fn join_lines(caps: &Captures, s: &str) -> String {
    let m = caps.get(0).unwrap();
    let prev = s[..m.start()].chars().next_back();
    let next = s[m.end()..].chars().next();
    if let Some(ka_ga_sha) = caps.get(1) {
        let sep = if next.is_some() { " " } else { "" };
        return format!("{}{sep}", ka_ga_sha.as_str());
    }
    if in_class(prev, '\u{0f40}', '\u{0fbc}') && in_class(next, '\u{0f40}', '\u{0f6c}') {
        return "\u{0f0b}".to_string();
    }
    String::new()
}

fn gter_shad(caps: &Captures, s: &str) -> String {
    let m = caps.get(0).unwrap();
    if s.starts_with(OPENING) && m.start() < OPENING.len() {
        m.as_str().to_string()
    } else {
        "\u{0f14}".to_string()
    }
}

fn shad_cluster(caps: &Captures, s: &str) -> String {
    let (space, shads) = (group(caps, 2), group(caps, 3));
    let mut n = if shads == "\u{0f0d}" { 1 } else { 2 };
    let eol = at_eol(caps, s);
    if let Some(ka_ga_sha) = caps.get(1) {
        n = (n + usize::from(!space.is_empty())).min(2);
        let tail = if n == 2 { " \u{0f0d}" } else if eol { "" } else { " " };
        return format!("{}{tail}", ka_ga_sha.as_str());
    }
    let tail = if n == 1 && !eol { " " } else { "" };
    format!("{shads}{tail}")
}

fn nga_tsheg(caps: &Captures, _s: &str) -> String {
    format!("{}\u{0f0b}", group(caps, 1))
}

static START_RULES: Lazy<Vec<Rule>> = Lazy::new(|| {
    use Replacement::{Func, Text};
    vec![
        rule("tsheg_variants", "[\u{0f0c}\u{0fd2}]", Text("\u{0f0b}")),
        rule("shad_variants", "[\u{0f0f}\u{0f10}\u{0f11}\u{0f12}]", Text("\u{0f0d}")),
        rule("nyis_shad", "\u{0f0e}", Text("\u{0f0d}\u{0f0d}")),
        rule("line_breaks", r"\r\n?", Text("\n")),
        rule("spaces", "[ \t\u{00a0}\u{2000}-\u{200b}\u{3000}]+", Text(" ")),
        rule("space_around_newline", " *\n *", Text("\n")),
        rule("tsheg_runs", "\u{0f0b}{2,}", Text("\u{0f0b}")),
        rule(
            "space_after_tsheg",
            &format!("\u{0f0b} +(?=[{LETTER}\u{0f0d}])"),
            Text("\u{0f0b}"),
        ),
        rule(
            "space_before_tsheg",
            &format!("(?<=[{LETTER}]) +\u{0f0b}"),
            Text("\u{0f0b}"),
        ),
        rule(
            "yig_mgo",
            &format!(r"(\A\s*)?(?:[{YIG_MGO}][{YIG_MGO}{VOWELS}]*[ \x{{0f0b}}\x{{0f0d}}]*)+"),
            Func(yig_mgo),
        ),
    ]
});

static JOIN_RULE: Lazy<Rule> = Lazy::new(|| {
    rule(
        "join_lines",
        &format!("([ཀགཤ][{VOWELS_NO_VISARGA}]*)?\n+"),
        Replacement::Func(join_lines),
    )
});

static DOUBLE_SHAD_RULE: Lazy<Rule> = Lazy::new(|| {
    rule(
        "double_shad",
        "\u{0f0d}(?: *\u{0f0d})+",
        Replacement::Text("\u{0f0d} \u{0f0d}"),
    )
});

static GTER_RULE: Lazy<Rule> = Lazy::new(|| {
    rule(
        "gter_shad",
        r"(?<=[^\s\x{0f0d}]) *\x{0f0d}(?: \x{0f0d})?",
        Replacement::Func(gter_shad),
    )
});

static END_RULES: Lazy<Vec<Rule>> = Lazy::new(|| {
    use Replacement::{Func, Text};
    vec![
        rule(
            "tsheg_before_shad",
            &format!(
                "(?<!ང)(?<!ང[{VOWELS_NO_VISARGA}])\u{0f0b}+(?=\u{0f0d})|\u{0f0b}+(?=\u{0f14})"
            ),
            Text(""),
        ),
        rule(
            "shad_spacing",
            &format!(
                r"(?:([ཀགཤ][{VOWELS_NO_VISARGA}]*)|(?<=[^\s\x{{0f0d}}]))( *)(\x{{0f0d}}(?: \x{{0f0d}})?) *"
            ),
            Func(shad_cluster),
        ),
        rule(
            "nga_tsheg_shad",
            &format!("(ང[{VOWELS_NO_VISARGA}]*)(?=\u{0f0d})"),
            Func(nga_tsheg),
        ),
        rule("gter_tsheg", "\u{0f14}(?: *\u{0f14})* *", Text("\u{0f14} ")),
        rule("visarga_tsheg", "\u{0f7f}\u{0f0b}", Text("\u{0f7f}")),
        rule("trailing_space", r" +(?=\n|\z)", Text("")),
    ]
});

fn active_rules(options: PunctuationOptions) -> Vec<&'static Rule> {
    let mut rules: Vec<&Rule> = START_RULES.iter().collect();
    if !options.original_eol {
        rules.push(&JOIN_RULE);
    }
    rules.push(&DOUBLE_SHAD_RULE);
    if options.use_gter_shad {
        rules.push(&GTER_RULE);
    }
    rules.extend(END_RULES.iter());
    rules
}

fn replacement_for(rule: &Rule, caps: &Captures, s: &str) -> String {
    match rule.replacement {
        Replacement::Text(t) => t.to_string(),
        Replacement::Func(f) => f(caps, s),
    }
}

/// Apply one rule, returning the new text, positions, and change count,
/// or `None` if the rule changed nothing.
fn apply_rule(rule: &Rule, s: &str, pos: &[usize]) -> Option<(String, Vec<usize>, usize)> {
    let mut out = String::with_capacity(s.len());
    let mut new_pos = Vec::with_capacity(pos.len());
    let (mut last_byte, mut last_char, mut count) = (0, 0, 0);
    for caps in rule.regex.captures_iter(s) {
        let caps = caps.expect("punctuation rule exceeded the regex backtrack limit");
        let m = caps.get(0).unwrap();
        let replacement = replacement_for(rule, &caps, s);
        if replacement == m.as_str() {
            continue;
        }
        let start_char = last_char + s[last_byte..m.start()].chars().count();
        out.push_str(&s[last_byte..m.start()]);
        new_pos.extend_from_slice(&pos[last_char..start_char]);
        new_pos.extend(std::iter::repeat(pos[start_char]).take(replacement.chars().count()));
        out.push_str(&replacement);
        last_char = start_char + m.as_str().chars().count();
        last_byte = m.end();
        count += 1;
    }
    if count == 0 {
        return None;
    }
    out.push_str(&s[last_byte..]);
    new_pos.extend_from_slice(&pos[last_char..]);
    Some((out, new_pos, count))
}

/// Normalize Tibetan punctuation with the default options.
///
/// Keeps line breaks and writes shads as `།`.
pub fn normalize_punctuation(s: &str) -> String {
    normalize_punctuation_with_options(s, PunctuationOptions::default()).text
}

/// Normalize Tibetan punctuation, returning the text with offsets and rule counts.
///
/// Unifies tsheg and shad variants, collapses tsheg runs and stray spaces,
/// reduces yig mgo to a single standard opening `༄༅། །` at the start of the
/// text, writes double shads as `། །`, drops the tsheg before a shad (except
/// after ང, which gets one), and applies the ཀ/ག/ཤ shad convention.
pub fn normalize_punctuation_with_options(
    s: &str,
    options: PunctuationOptions,
) -> PunctuationNormalization {
    let mut text = s.to_string();
    let mut positions: Vec<usize> = (0..=s.chars().count()).collect();
    let mut counts = Vec::new();
    for rule in active_rules(options) {
        if let Some((t, p, n)) = apply_rule(rule, &text, &positions) {
            text = t;
            positions = p;
            counts.push((rule.name, n));
        }
    }
    PunctuationNormalization {
        text,
        positions,
        counts,
    }
}
