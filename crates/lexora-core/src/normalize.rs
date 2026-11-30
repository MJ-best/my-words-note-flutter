use unicode_normalization::UnicodeNormalization;

/// Normalizes text for case-insensitive, punctuation-tolerant matching across
/// English, Korean, Japanese, Russian, Chinese, and mixed technical terms.
pub fn normalize_text(input: &str) -> String {
    let nfkc: String = input.nfkc().collect();
    let mut out = String::with_capacity(nfkc.len());
    let mut last_space = true;

    for ch in nfkc.chars() {
        if ch.is_alphanumeric() {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
            last_space = false;
        } else if ch == '-' || ch == '_' || ch == '/' || ch == '.' || ch.is_whitespace() {
            if !last_space {
                out.push(' ');
                last_space = true;
            }
        }
    }

    out.trim().to_string()
}

/// Compact normalization removing spaces and hyphens (e.g., "Leaf-Spine" -> "leafspine",
/// "E.C.M.P." -> "ecmp") for tolerant acronym/compound lookup.
pub fn normalize_compact(input: &str) -> String {
    normalize_text(input).replace(' ', "")
}

/// Detects the primary script / language code of a search query or term offline.
pub fn detect_language(input: &str) -> String {
    let mut hangul = 0usize;
    let mut kana = 0usize;
    let mut han = 0usize;
    let mut cyrillic = 0usize;
    let mut arabic = 0usize;
    let mut latin = 0usize;

    for ch in input.chars() {
        let cp = ch as u32;
        if (0xAC00..=0xD7A3).contains(&cp) || (0x1100..=0x11FF).contains(&cp) || (0x3130..=0x318F).contains(&cp) {
            hangul += 1;
        } else if (0x3040..=0x30FF).contains(&cp) || (0x31F0..=0x31FF).contains(&cp) {
            kana += 1;
        } else if (0x4E00..=0x9FFF).contains(&cp) || (0x3400..=0x4DBF).contains(&cp) {
            han += 1;
        } else if (0x0400..=0x04FF).contains(&cp) {
            cyrillic += 1;
        } else if (0x0600..=0x06FF).contains(&cp) {
            arabic += 1;
        } else if ch.is_ascii_alphabetic() {
            latin += 1;
        }
    }

    if hangul > 0 {
        "ko".to_string()
    } else if kana > 0 {
        "ja".to_string()
    } else if cyrillic > 0 {
        "ru".to_string()
    } else if arabic > 0 {
        "ar".to_string()
    } else if han > 0 && latin == 0 {
        // Distinguish Kanji-only terms gracefully; Japanese/Chinese pack lookup searches both
        "ja".to_string()
    } else {
        "en".to_string()
    }
}

/// Returns true if a string looks like an acronym (e.g., "ECMP", "RDMA", "QoS", "RoCEv2").
pub fn looks_like_acronym(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.len() < 2 || trimmed.len() > 10 {
        return false;
    }
    if trimmed.chars().any(|c| c.is_whitespace()) {
        return false;
    }
    let upper = trimmed.chars().filter(|c| c.is_ascii_uppercase()).count();
    let alpha = trimmed.chars().filter(|c| c.is_ascii_alphabetic()).count();
    upper >= 2 && alpha >= 2 && (upper * 100 / trimmed.len()) >= 60
}

/// Checks whether an acronym corresponds to the leading letters of a multi-word expansion.
/// Example: acronym_matches_expansion("ECMP", "Equal-Cost Multi-Path") == true.
pub fn acronym_matches_expansion(acronym: &str, expansion: &str) -> bool {
    let acr: Vec<char> = acronym
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    if acr.len() < 2 {
        return false;
    }

    let words: Vec<String> = expansion
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_ascii_lowercase())
        .collect();
    if words.len() < 2 {
        return false;
    }

    // Collect initials of content words (skipping small stop words like "of", "for", "and", "the", "in")
    let initials_all: Vec<char> = words.iter().filter_map(|w| w.chars().next()).collect();
    let initials_content: Vec<char> = words
        .iter()
        .filter(|w| !matches!(w.as_str(), "of" | "for" | "and" | "the" | "in" | "to" | "on" | "by" | "with" | "a" | "an"))
        .filter_map(|w| w.chars().next())
        .collect();

    initials_all == acr || initials_content == acr || is_subsequence(&acr, &initials_all)
}

fn is_subsequence(needle: &[char], haystack: &[char]) -> bool {
    if needle.is_empty() || needle.len() > haystack.len() {
        return false;
    }
    let mut i = 0;
    for &c in haystack {
        if c == needle[i] {
            i += 1;
            if i == needle.len() {
                return true;
            }
        }
    }
    false
}

/// Normalized Levenshtein similarity in `[0.0, 1.0]` used conservatively in Entity Resolution.
pub fn normalized_similarity(a: &str, b: &str) -> f64 {
    let na = normalize_text(a);
    let nb = normalize_text(b);
    if na == nb {
        return 1.0;
    }
    let ca: Vec<char> = na.chars().collect();
    let cb: Vec<char> = nb.chars().collect();
    let max_len = ca.len().max(cb.len());
    if max_len == 0 {
        return 1.0;
    }
    let dist = levenshtein(&ca, &cb);
    1.0 - (dist as f64 / max_len as f64)
}

fn levenshtein(a: &[char], b: &[char]) -> usize {
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr = vec![0usize; b.len() + 1];

    for (i, &ca) in a.iter().enumerate() {
        curr[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()]
}

/// Escapes a user query into a safe FTS5 MATCH query expression.
pub fn build_fts5_query(raw: &str) -> Option<String> {
    let norm = normalize_text(raw);
    let tokens: Vec<String> = norm
        .split_whitespace()
        .filter(|t| !t.is_empty())
        .map(|t| format!("\"{}\"*", t.replace('"', "")))
        .collect();
    if tokens.is_empty() {
        None
    } else {
        Some(tokens.join(" OR "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_and_acronym() {
        assert_eq!(normalize_text("Equal-Cost Multi-Path"), "equal cost multi path");
        assert_eq!(normalize_compact("Leaf-Spine"), "leafspine");
        assert!(looks_like_acronym("ECMP"));
        assert!(looks_like_acronym("RDMA"));
        assert!(!looks_like_acronym("Routing"));
        assert!(acronym_matches_expansion("ECMP", "Equal-Cost Multi-Path"));
        assert!(acronym_matches_expansion("RDMA", "Remote Direct Memory Access"));
        assert!(acronym_matches_expansion("ITU", "International Telecommunication Union"));
    }

    #[test]
    fn test_detect_language() {
        assert_eq!(detect_language("동일 비용 다중 경로"), "ko");
        assert_eq!(detect_language("ECMP"), "en");
        assert_eq!(detect_language("痛み止め"), "ja");
        assert_eq!(detect_language("подсудимый"), "ru");
    }
}
