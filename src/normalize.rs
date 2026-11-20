//! Tibetan Unicode normalization ported from Python botok's
//! `utils.unicode_normalization.normalize_unicode`.
//!
//! This is path-affecting for WordTokenizer when used as a prep step: inputs
//! with discouraged/deprecated Tibetan codepoints tokenize differently after
//! normalization.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Cat {
    Other = 0,
    Base = 1,
    Subscript = 2,
    BottomVowel = 3,
    BottomMark = 4,
    TopVowel = 5,
    TopMark = 6,
    RightMark = 7,
}

fn charcat(c: char) -> Cat {
    let o = c as u32;
    if !(0x0F00..=0x0FBC).contains(&o) {
        return Cat::Other;
    }
    let i = (o - 0x0F00) as usize;
    // Mirrors Python Cats table in unicode_normalization.py
    match i {
        0 => Cat::Other,           // 0F00
        1 => Cat::Base,            // 0F01
        2..=0x17 => Cat::Other,    // 0F02-0F17
        0x18 | 0x19 => Cat::BottomVowel,
        0x1A..=0x1F => Cat::Other,
        0x20..=0x33 => Cat::Base,  // numbers
        0x34 => Cat::Other,
        0x35 => Cat::BottomMark,
        0x36 => Cat::Other,
        0x37 => Cat::BottomMark,
        0x38 => Cat::Other,
        0x39 => Cat::Subscript,
        0x3A..=0x3D => Cat::Other,
        0x3E => Cat::RightMark,
        0x3F => Cat::Other,
        0x40..=0x6C => Cat::Base,
        0x6D..=0x70 => Cat::Other,
        0x71 => Cat::BottomVowel,
        0x72 | 0x73 => Cat::TopVowel,
        0x74 | 0x75 => Cat::BottomVowel,
        0x76..=0x7D => Cat::TopVowel,
        0x7E => Cat::TopMark,
        0x7F => Cat::RightMark,
        0x80 | 0x81 => Cat::TopVowel,
        0x82 | 0x83 => Cat::TopMark,
        0x84 => Cat::BottomMark,
        0x85 => Cat::Other,
        0x86 | 0x87 => Cat::TopMark,
        0x88 | 0x89 => Cat::Base,
        0x8A => Cat::Base,
        0x8B => Cat::Other,
        0x8C => Cat::Base,
        0x8D..=0xBC => Cat::Subscript,
        _ => Cat::Other,
    }
}

fn unicode_reorder(txt: &str) -> String {
    let chars: Vec<char> = txt.chars().collect();
    let charcats: Vec<Cat> = chars.iter().copied().map(charcat).collect();
    let mut res = String::new();
    let mut i = 0;
    while i < charcats.len() {
        if charcats[i] != Cat::Base {
            res.push(chars[i]);
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < charcats.len() && charcats[j] as u8 > Cat::Base as u8 {
            j += 1;
        }
        let mut indices: Vec<usize> = (i..j).collect();
        indices.sort_by_key(|&e| (charcats[e] as u8, e));
        for n in indices {
            res.push(chars[n]);
        }
        i = j;
    }
    res
}

fn is_vowel(c: char) -> bool {
    matches!(c as u32, 0x0F71..=0x0F84)
}

fn is_suffix(c: char) -> bool {
    matches!(c as u32, 0x0F90..=0x0FBC)
}

fn normalize_invalid_start_string(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() < 2 {
        return s.to_string();
    }
    if is_vowel(chars[0]) && !is_vowel(chars[1]) && !is_suffix(chars[1]) {
        let mut out = String::new();
        out.push(chars[1]);
        out.push(chars[0]);
        out.extend(chars.iter().skip(2));
        return out;
    }
    if is_suffix(chars[0]) {
        return chars[1..].iter().collect();
    }
    s.to_string()
}

fn keep_small_rago_before(next: Option<char>) -> bool {
    match next {
        Some(c) => {
            let o = c as u32;
            (0x0F90..=0x0F97).contains(&o)
                || (0x0F9A..=0x0FAC).contains(&o)
                || o == 0x0FAE
                || o == 0x0FAF
                || (0x0FB4..=0x0FBC).contains(&o)
        }
        None => false,
    }
}

fn replace_small_rago(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\u{0f6a}' && !keep_small_rago_before(chars.get(i + 1).copied()) {
            out.push('ར');
        } else {
            out.push(chars[i]);
        }
        i += 1;
    }
    out
}

/// Normalize Tibetan Unicode the way Python botok does (`form="nfd"` default).
pub fn normalize_unicode(s: &str) -> String {
    normalize_unicode_with_form(s, true)
}

/// Normalize Tibetan Unicode.
///
/// When `nfd` is true, uses the NFD-style expansions Python uses by default.
pub fn normalize_unicode_with_form(s: &str, nfd: bool) -> String {
    let mut s = s.to_string();
    s = s.replace('\u{0f73}', "\u{0f71}\u{0f72}");
    s = s.replace('\u{0f75}', "\u{0f71}\u{0f74}");
    s = s.replace('\u{0f77}', "\u{0fb2}\u{0f71}\u{0f80}");
    s = s.replace('\u{0f79}', "\u{0fb3}\u{0f71}\u{0f80}");
    s = s.replace('\u{0f81}', "\u{0f71}\u{0f80}");

    if nfd {
        s = s.replace('\u{0f43}', "\u{0f42}\u{0fb7}");
        s = s.replace('\u{0f48}', "\u{0f47}\u{0fb7}");
        s = s.replace('\u{0f4d}', "\u{0f4c}\u{0fb7}");
        s = s.replace('\u{0f52}', "\u{0f51}\u{0fb7}");
        s = s.replace('\u{0f57}', "\u{0f56}\u{0fb7}");
        s = s.replace('\u{0f5c}', "\u{0f5b}\u{0fb7}");
        s = s.replace('\u{0f69}', "\u{0f40}\u{0fb5}");
        s = s.replace('\u{0f76}', "\u{0fb2}\u{0f80}");
        s = s.replace('\u{0f78}', "\u{0fb3}\u{0f80}");
        s = s.replace('\u{0f93}', "\u{0f92}\u{0fb7}");
        s = s.replace('\u{0f98}', "\u{0f97}\u{0fb7}");
        s = s.replace('\u{0f9d}', "\u{0f9c}\u{0fb7}");
        s = s.replace('\u{0fa2}', "\u{0fa1}\u{0fb7}");
        s = s.replace('\u{0fa7}', "\u{0fa6}\u{0fb7}");
        s = s.replace('\u{0fac}', "\u{0fab}\u{0fb7}");
        s = s.replace('\u{0fb9}', "\u{0f90}\u{0fb5}");
    } else {
        s = s.replace("\u{0f42}\u{0fb7}", "\u{0f43}");
        s = s.replace("\u{0f4c}\u{0fb7}", "\u{0f4d}");
        s = s.replace("\u{0f51}\u{0fb7}", "\u{0f52}");
        s = s.replace("\u{0f56}\u{0fb7}", "\u{0f57}");
        s = s.replace("\u{0f5b}\u{0fb7}", "\u{0f5c}");
        s = s.replace("\u{0f40}\u{0fb5}", "\u{0f69}");
        s = s.replace("\u{0fb2}\u{0f80}", "\u{0f76}");
        s = s.replace("\u{0fb3}\u{0f80}", "\u{0f78}");
        s = s.replace("\u{0f92}\u{0fb7}", "\u{0f93}");
        s = s.replace("\u{0f9c}\u{0fb7}", "\u{0f9d}");
        s = s.replace("\u{0fa1}\u{0fb7}", "\u{0fa2}");
        s = s.replace("\u{0fa6}\u{0fb7}", "\u{0fa7}");
        s = s.replace("\u{0fab}\u{0fb7}", "\u{0fac}");
        s = s.replace("\u{0f90}\u{0fb5}", "\u{0fb9}");
    }

    s = s.replace('\u{0f00}', "\u{0f68}\u{0f7c}\u{0f7e}");
    s = s.replace("ཅ༹", "ཙ");
    s = s.replace("ཆ༹", "ཚ");
    s = s.replace("ཇ༹", "ཛ");

    s = unicode_reorder(&s);
    s = replace_small_rago(&s);
    normalize_invalid_start_string(&s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_discouraged_vowels() {
        assert_eq!(normalize_unicode("ཀ\u{0f73}"), "ཀ\u{0f71}\u{0f72}");
    }

    #[test]
    fn matches_python_reorder_cases() {
        assert_eq!(normalize_unicode("\u{0F7B}\u{0F56}"), "\u{0F56}\u{0F7B}");
        assert_eq!(
            normalize_unicode("\u{0f40}\u{0f77}"),
            "\u{0f40}\u{0fb2}\u{0f71}\u{0f80}"
        );
    }
}
