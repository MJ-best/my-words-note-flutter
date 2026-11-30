use crate::error::Result;
use crate::ingest::pdf::ExtractedPage;
use crate::model::{AliasType, NodeType, RelationType};
use crate::normalize::{acronym_matches_expansion, detect_language, looks_like_acronym, normalize_text};
use crate::ontology::Ontology;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub struct AliasCandidate {
    pub text: String,
    pub language: String,
    pub alias_type: AliasType,
    pub confidence: f64,
}

#[derive(Debug, Clone)]
pub struct ExtractedTermCandidate {
    pub canonical_name: String,
    pub language: String,
    pub node_type: NodeType,
    pub domain: String,
    pub description: String,
    pub aliases: Vec<AliasCandidate>,
    pub page_number: u32,
    pub excerpt: String,
    pub confidence: f64,
    pub matched_existing_node_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ExtractedRelationCandidate {
    pub source_term: String,
    pub relation_type: RelationType,
    pub target_term: String,
    pub confidence: f64,
    pub page_number: u32,
    pub excerpt: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ExtractionOutput {
    pub terms: Vec<ExtractedTermCandidate>,
    pub relations: Vec<ExtractedRelationCandidate>,
}

/// Optional enrichment extension point reserved for future opt-in local SLM or API enrichment.
/// By default LEXORA runs with `NoopEnricher` (100% offline deterministic local extraction).
pub trait KnowledgeEnricher: Send + Sync {
    fn enrich(&self, _pages: &[ExtractedPage], _output: &mut ExtractionOutput) -> Result<()> {
        Ok(())
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct NoopEnricher;
impl KnowledgeEnricher for NoopEnricher {}

/// Known existing lexicon entries passed into the offline extractor so documents
/// automatically link mentions of existing graph concepts (FR-05-04).
#[derive(Debug, Clone)]
pub struct KnownLexiconEntry {
    pub node_id: String,
    pub canonical_name: String,
    pub primary_domain: String,
    pub node_type: NodeType,
    pub match_surface: String,
    pub normalized_surface: String,
}

/// 100% offline local terminology, acronym, definition, and relation extractor.
pub fn extract_from_pages(
    pages: &[ExtractedPage],
    ontology: &Ontology,
    known_lexicon: &[KnownLexiconEntry],
) -> ExtractionOutput {
    let full_doc_text: String = pages
        .iter()
        .map(|p| p.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let doc_domain = ontology.classify_domain("", &full_doc_text);

    let mut term_map: HashMap<String, ExtractedTermCandidate> = HashMap::new();
    let mut relations: Vec<ExtractedRelationCandidate> = Vec::new();
    let mut seen_rel: HashSet<(String, String, String)> = HashSet::new();

    // Regexes compiled once
    let re_full_then_acr = regex_full_then_acronym();
    let re_acr_then_full = regex_acronym_then_full();
    let re_bilingual_paren = regex_bilingual_paren();
    let re_en_def = regex_en_definition();
    let re_ko_def = regex_ko_definition();
    let re_cap_phrase = regex_capitalized_phrase();

    // Frequency table for multi-word capitalized technical phrases across document
    let mut phrase_counts: HashMap<String, (String, u32, String)> = HashMap::new();

    // Pre-group lexicon entries by normalized surface (skip very short ambiguous words < 2 chars)
    let mut lexicon_by_norm: HashMap<String, Vec<&KnownLexiconEntry>> = HashMap::new();
    for entry in known_lexicon {
        if entry.normalized_surface.chars().count() >= 2 {
            lexicon_by_norm
                .entry(entry.normalized_surface.clone())
                .or_default()
                .push(entry);
        }
    }

    for page in pages {
        let sentences = split_sentences(&page.text);
        for sentence in sentences {
            let trimmed = sentence.trim();
            if trimmed.len() < 8 {
                continue;
            }
            let sent_domain = {
                let d = ontology.classify_domain(trimmed, &full_doc_text);
                if d == "General" {
                    doc_domain.clone()
                } else {
                    d
                }
            };

            let mut sentence_terms: Vec<String> = Vec::new();

            // ---------------------------------------------------------------
            // Pattern 1: "Full Term Name (ACRONYM)"
            // ---------------------------------------------------------------
            for cap in re_full_then_acr.captures_iter(trimmed) {
                let raw_span = clean_term_prefix(cap.get(1).map(|m| m.as_str()).unwrap_or(""));
                let acr = cap.get(2).map(|m| m.as_str()).unwrap_or("").trim();
                if raw_span.len() < 4 || !looks_like_acronym(acr) {
                    continue;
                }
                if let Some(full_raw) = trim_expansion_to_acronym(&raw_span, acr) {
                    let dom = pick_domain(ontology, &full_raw, trimmed, &sent_domain);
                    let ntype = ontology.classify_node_type(&full_raw, trimmed);
                    let desc = extract_sentence_gloss(&full_raw, acr, trimmed);
                    register_term(
                        &mut term_map,
                        ExtractedTermCandidate {
                            canonical_name: full_raw.clone(),
                            language: detect_language(&full_raw),
                            node_type: ntype,
                            domain: dom,
                            description: desc,
                            aliases: vec![
                                AliasCandidate {
                                    text: full_raw.clone(),
                                    language: detect_language(&full_raw),
                                    alias_type: AliasType::Canonical,
                                    confidence: 0.92,
                                },
                                AliasCandidate {
                                    text: acr.to_string(),
                                    language: "en".to_string(),
                                    alias_type: AliasType::Acronym,
                                    confidence: 0.94,
                                },
                            ],
                            page_number: page.page_number,
                            excerpt: trimmed.to_string(),
                            confidence: 0.92,
                            matched_existing_node_id: None,
                        },
                    );
                    sentence_terms.push(full_raw);
                }
            }

            // ---------------------------------------------------------------
            // Pattern 2: "ACRONYM (Full Term Name)"
            // ---------------------------------------------------------------
            for cap in re_acr_then_full.captures_iter(trimmed) {
                let acr = cap.get(1).map(|m| m.as_str()).unwrap_or("").trim();
                let raw_span = clean_term_prefix(cap.get(2).map(|m| m.as_str()).unwrap_or(""));
                if raw_span.len() < 4 || !looks_like_acronym(acr) {
                    continue;
                }
                if let Some(full_raw) = trim_expansion_to_acronym(&raw_span, acr) {
                    let dom = pick_domain(ontology, &full_raw, trimmed, &sent_domain);
                    let ntype = ontology.classify_node_type(&full_raw, trimmed);
                    let desc = extract_sentence_gloss(&full_raw, acr, trimmed);
                    register_term(
                        &mut term_map,
                        ExtractedTermCandidate {
                            canonical_name: full_raw.clone(),
                            language: detect_language(&full_raw),
                            node_type: ntype,
                            domain: dom,
                            description: desc,
                            aliases: vec![
                                AliasCandidate {
                                    text: full_raw.clone(),
                                    language: detect_language(&full_raw),
                                    alias_type: AliasType::Canonical,
                                    confidence: 0.92,
                                },
                                AliasCandidate {
                                    text: acr.to_string(),
                                    language: "en".to_string(),
                                    alias_type: AliasType::Acronym,
                                    confidence: 0.94,
                                },
                            ],
                            page_number: page.page_number,
                            excerpt: trimmed.to_string(),
                            confidence: 0.92,
                            matched_existing_node_id: None,
                        },
                    );
                    sentence_terms.push(full_raw);
                }
            }

            // ---------------------------------------------------------------
            // Pattern 3: Bilingual parenthetical "한국어 용어(English Term / ACR)"
            // ---------------------------------------------------------------
            for cap in re_bilingual_paren.captures_iter(trimmed) {
                let ko_raw = cap.get(1).map(|m| m.as_str()).unwrap_or("").trim();
                let en_raw = cap.get(2).map(|m| m.as_str()).unwrap_or("").trim();
                if ko_raw.chars().count() < 2 || en_raw.len() < 2 {
                    continue;
                }
                let ko_clean = strip_korean_particles(ko_raw);
                if ko_clean.chars().count() < 2 {
                    continue;
                }
                let is_acr = looks_like_acronym(en_raw);
                let dom = pick_domain(ontology, en_raw, trimmed, &sent_domain);
                let ntype = if is_acr {
                    NodeType::Technology
                } else {
                    ontology.classify_node_type(en_raw, trimmed)
                };
                register_term(
                    &mut term_map,
                    ExtractedTermCandidate {
                        canonical_name: en_raw.to_string(),
                        language: "en".to_string(),
                        node_type: ntype,
                        domain: dom,
                        description: trimmed.to_string(),
                        aliases: vec![
                            AliasCandidate {
                                text: en_raw.to_string(),
                                language: "en".to_string(),
                                alias_type: if is_acr {
                                    AliasType::Acronym
                                } else {
                                    AliasType::Canonical
                                },
                                confidence: 0.90,
                            },
                            AliasCandidate {
                                text: ko_clean.clone(),
                                language: "ko".to_string(),
                                alias_type: AliasType::Translation,
                                confidence: 0.88,
                            },
                        ],
                        page_number: page.page_number,
                        excerpt: trimmed.to_string(),
                        confidence: 0.88,
                        matched_existing_node_id: None,
                    },
                );
                sentence_terms.push(en_raw.to_string());
            }

            // ---------------------------------------------------------------
            // Pattern 4: Inline English definition "<Subject> is a/an <Definition>"
            // ---------------------------------------------------------------
            if let Some(cap) = re_en_def.captures(trimmed) {
                let raw_subj = clean_term_prefix(cap.get(1).map(|m| m.as_str()).unwrap_or(""));
                let subj = strip_trailing_paren(&raw_subj);
                let def_body = cap.get(2).map(|m| m.as_str()).unwrap_or("").trim();
                if is_valid_term_candidate(&subj) && def_body.len() >= 12 {
                    let dom = pick_domain(ontology, &subj, trimmed, &sent_domain);
                    let ntype = ontology.classify_node_type(&subj, def_body);
                    let alias_type = if looks_like_acronym(&subj) {
                        AliasType::Acronym
                    } else {
                        AliasType::Canonical
                    };
                    register_term(
                        &mut term_map,
                        ExtractedTermCandidate {
                            canonical_name: subj.clone(),
                            language: detect_language(&subj),
                            node_type: ntype,
                            domain: dom,
                            description: trimmed.to_string(),
                            aliases: vec![AliasCandidate {
                                text: subj.clone(),
                                language: detect_language(&subj),
                                alias_type,
                                confidence: 0.86,
                            }],
                            page_number: page.page_number,
                            excerpt: trimmed.to_string(),
                            confidence: 0.86,
                            matched_existing_node_id: None,
                        },
                    );
                    sentence_terms.push(subj);
                }
            }

            // ---------------------------------------------------------------
            // Pattern 5: Inline Korean definition "<주제>은/는/이란 <정의>"
            // ---------------------------------------------------------------
            if let Some(cap) = re_ko_def.captures(trimmed) {
                let subj = cap.get(1).map(|m| m.as_str()).unwrap_or("").trim();
                let def_body = cap.get(2).map(|m| m.as_str()).unwrap_or("").trim();
                if is_valid_term_candidate(subj) && def_body.chars().count() >= 6 {
                    let dom = pick_domain(ontology, subj, trimmed, &sent_domain);
                    let ntype = ontology.classify_node_type(subj, def_body);
                    let lang = detect_language(subj);
                    register_term(
                        &mut term_map,
                        ExtractedTermCandidate {
                            canonical_name: subj.to_string(),
                            language: lang.clone(),
                            node_type: ntype,
                            domain: dom,
                            description: trimmed.to_string(),
                            aliases: vec![AliasCandidate {
                                text: subj.to_string(),
                                language: lang,
                                alias_type: if looks_like_acronym(subj) {
                                    AliasType::Acronym
                                } else {
                                    AliasType::Canonical
                                },
                                confidence: 0.85,
                            }],
                            page_number: page.page_number,
                            excerpt: trimmed.to_string(),
                            confidence: 0.85,
                            matched_existing_node_id: None,
                        },
                    );
                    sentence_terms.push(subj.to_string());
                }
            }

            // ---------------------------------------------------------------
            // Pattern 6: Match existing knowledge base concepts in sentence (FR-05-04)
            // ---------------------------------------------------------------
            let norm_sent = format!(" {} ", normalize_text(trimmed));
            for (norm_surface, entries) in &lexicon_by_norm {
                if !sentence_contains_term(&norm_sent, norm_surface, trimmed) {
                    continue;
                }
                // Pick best domain-consistent existing node (avoid linking wrong polysemous sense!)
                let best_entry = entries
                    .iter()
                    .find(|e| e.primary_domain.eq_ignore_ascii_case(&sent_domain))
                    .or_else(|| {
                        if entries.len() == 1 {
                            Some(&entries[0])
                        } else {
                            None
                        }
                    });
                if let Some(entry) = best_entry {
                    register_term(
                        &mut term_map,
                        ExtractedTermCandidate {
                            canonical_name: entry.canonical_name.clone(),
                            language: detect_language(&entry.canonical_name),
                            node_type: entry.node_type,
                            domain: entry.primary_domain.clone(),
                            description: String::new(),
                            aliases: Vec::new(),
                            page_number: page.page_number,
                            excerpt: trimmed.to_string(),
                            confidence: 0.90,
                            matched_existing_node_id: Some(entry.node_id.clone()),
                        },
                    );
                    sentence_terms.push(entry.canonical_name.clone());
                }
            }

            // ---------------------------------------------------------------
            // Pattern 7: Collect capitalized multi-word technical phrases
            // ---------------------------------------------------------------
            for m in re_cap_phrase.find_iter(trimmed) {
                let phrase = clean_term_prefix(m.as_str());
                if !is_valid_technical_phrase(&phrase) {
                    continue;
                }
                let key = normalize_text(&phrase);
                phrase_counts
                    .entry(key)
                    .and_modify(|e| e.1 += 1)
                    .or_insert((phrase, 1, trimmed.to_string()));
            }

            // ---------------------------------------------------------------
            // Pattern 8: Sentence co-occurrence & cue-typed relation candidates
            // ---------------------------------------------------------------
            let unique_sent_terms = dedup_preserve_order(sentence_terms);
            if unique_sent_terms.len() >= 2 {
                let (rel_type, conf, note) = infer_relation_from_sentence(trimmed);
                for pair in unique_sent_terms.windows(2) {
                    let a = &pair[0];
                    let b = &pair[1];
                    if normalize_text(a) == normalize_text(b) {
                        continue;
                    }
                    let dedup = (
                        normalize_text(a),
                        rel_type.as_str().to_string(),
                        normalize_text(b),
                    );
                    if seen_rel.insert(dedup) {
                        relations.push(ExtractedRelationCandidate {
                            source_term: a.clone(),
                            relation_type: rel_type,
                            target_term: b.clone(),
                            confidence: conf,
                            page_number: page.page_number,
                            excerpt: trimmed.to_string(),
                            note: note.clone(),
                        });
                    }
                }
            }
        }
    }

    // Promote salient capitalized multi-word technical phrases appearing >= 2 times
    for (norm_key, (phrase, count, excerpt)) in phrase_counts {
        if count >= 2 && !term_map.contains_key(&norm_key) {
            let dom = pick_domain(ontology, &phrase, &excerpt, &doc_domain);
            let ntype = ontology.classify_node_type(&phrase, &excerpt);
            register_term(
                &mut term_map,
                ExtractedTermCandidate {
                    canonical_name: phrase.clone(),
                    language: "en".to_string(),
                    node_type: ntype,
                    domain: dom,
                    description: excerpt.clone(),
                    aliases: vec![AliasCandidate {
                        text: phrase,
                        language: "en".to_string(),
                        alias_type: AliasType::Canonical,
                        confidence: 0.78,
                    }],
                    page_number: 1,
                    excerpt,
                    confidence: (0.70 + (count.min(5) as f64) * 0.04).min(0.88),
                    matched_existing_node_id: None,
                },
            );
        }
    }

    let mut terms: Vec<ExtractedTermCandidate> = term_map.into_values().collect();
    terms.sort_by(|a, b| {
        b.confidence
            .partial_cmp(&a.confidence)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.canonical_name.cmp(&b.canonical_name))
    });

    ExtractionOutput { terms, relations }
}

fn register_term(
    map: &mut HashMap<String, ExtractedTermCandidate>,
    incoming: ExtractedTermCandidate,
) {
    let key = normalize_text(&incoming.canonical_name);
    if key.is_empty() {
        return;
    }
    if let Some(existing) = map.get_mut(&key) {
        existing.confidence = existing.confidence.max(incoming.confidence);
        if existing.description.is_empty() && !incoming.description.is_empty() {
            existing.description = incoming.description;
        }
        if existing.matched_existing_node_id.is_none() {
            existing.matched_existing_node_id = incoming.matched_existing_node_id;
        }
        for alias in incoming.aliases {
            let dup = existing
                .aliases
                .iter()
                .any(|a| normalize_text(&a.text) == normalize_text(&alias.text) && a.language == alias.language);
            if !dup {
                existing.aliases.push(alias);
            }
        }
    } else {
        map.insert(key, incoming);
    }
}

fn pick_domain(ontology: &Ontology, term: &str, sentence: &str, fallback: &str) -> String {
    let d = ontology.classify_domain(term, sentence);
    if d == "General" {
        fallback.to_string()
    } else {
        d
    }
}

fn extract_sentence_gloss(full_name: &str, acronym: &str, sentence: &str) -> String {
    if sentence.len() <= 240 {
        sentence.to_string()
    } else {
        format!("{full_name} ({acronym}) — {}", &sentence[..sentence.floor_char_boundary(200)])
    }
}

fn sentence_contains_term(norm_sent_padded: &str, norm_surface: &str, raw_sent: &str) -> bool {
    let is_ascii = norm_surface.is_ascii();
    if is_ascii {
        // Require word boundary padding for ASCII terms to prevent "ip" matching "skip"
        let padded = format!(" {norm_surface} ");
        if norm_surface.len() <= 3 {
            // For short ASCII acronyms (e.g., "LB", "ITU", "BGP"), require exact uppercase token in raw text
            raw_sent
                .split(|c: char| !c.is_alphanumeric())
                .any(|tok| tok.eq_ignore_ascii_case(norm_surface) && tok.chars().any(|c| c.is_ascii_uppercase()))
        } else {
            norm_sent_padded.contains(&padded)
        }
    } else {
        // Non-ASCII (Korean/Japanese/Russian): direct substring match after normalization
        norm_surface.chars().count() >= 2 && norm_sent_padded.contains(norm_surface)
    }
}

fn infer_relation_from_sentence(sentence: &str) -> (RelationType, f64, Option<String>) {
    let low = sentence.to_ascii_lowercase();
    if low.contains("depends on") || low.contains("relies on") || low.contains("requires ") || sentence.contains("의존") {
        (RelationType::DependsOn, 0.65, Some("문서 문맥 기반 의존 관계 추론".into()))
    } else if low.contains("used for") || low.contains("enables ") || low.contains("designed for") || sentence.contains("사용된다") || sentence.contains("위한") {
        (RelationType::UsedFor, 0.65, Some("문서 문맥 기반 사용 목적 추론".into()))
    } else if low.contains("part of") || low.contains("component of") || low.contains("consists of") || sentence.contains("구성 요소") {
        (RelationType::PartOf, 0.65, Some("문서 문맥 기반 구성 관계 추론".into()))
    } else if low.contains("causes ") || low.contains("triggers ") || low.contains("leads to") || sentence.contains("유발") {
        (RelationType::Causes, 0.64, Some("문서 문맥 기반 인과 관계 추론".into()))
    } else if low.contains("unlike ") || low.contains("whereas ") || low.contains("compared to") || low.contains("versus ") || sentence.contains("반면") || sentence.contains("구분") {
        (RelationType::ContrastsWith, 0.64, Some("문서 문맥 기반 대조 관계 추론".into()))
    } else {
        (RelationType::RelatedTo, 0.58, Some("동일 문장 동시 등장 기반 추론".into()))
    }
}

fn split_sentences(text: &str) -> Vec<String> {
    let mut sentences = Vec::new();
    let mut buf = String::new();

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            flush_sentence_buffer(&mut buf, &mut sentences);
            continue;
        }

        // Flush previous short heading line (no sentence punctuation) before a new capitalized line
        let buf_trimmed = buf.trim();
        if !buf_trimmed.is_empty()
            && buf_trimmed.len() <= 72
            && !buf_trimmed.ends_with(',')
            && !buf_trimmed.ends_with('-')
            && !matches!(buf_trimmed.chars().last(), Some('.' | '!' | '?' | '。' | '！' | '？'))
            && line.chars().next().is_some_and(|c| c.is_uppercase())
            && buf_trimmed.split_whitespace().count() <= 8
        {
            flush_sentence_buffer(&mut buf, &mut sentences);
        }

        let chars: Vec<char> = line.chars().collect();
        for (i, &ch) in chars.iter().enumerate() {
            buf.push(ch);
            let is_end_punct = matches!(ch, '.' | '!' | '?' | '。' | '！' | '？')
                && (i + 1 == chars.len() || chars[i + 1].is_whitespace());
            if is_end_punct {
                flush_sentence_buffer(&mut buf, &mut sentences);
            }
        }
        if !buf.is_empty() && !buf.ends_with(' ') {
            buf.push(' ');
        }
    }

    flush_sentence_buffer(&mut buf, &mut sentences);
    sentences
}

fn flush_sentence_buffer(buf: &mut String, out: &mut Vec<String>) {
    let trimmed = buf.trim().to_string();
    if !trimmed.is_empty() {
        out.push(trimmed);
    }
    buf.clear();
}

/// Trims a potentially greedy capitalized span preceding `(ACR)` down to the minimal
/// right-anchored suffix whose initials match `acr`.
/// Example: `"Lossless Ethernet Design Priority Flow Control"` + `"PFC"` -> `"Priority Flow Control"`.
fn trim_expansion_to_acronym(raw_span: &str, acr: &str) -> Option<String> {
    let words: Vec<&str> = raw_span.split_whitespace().collect();
    if words.len() < 2 {
        return None;
    }

    // Try suffixes from shortest to longest so we prefer the tightest valid expansion
    for len in 2..=words.len() {
        let start = words.len() - len;
        let candidate = words[start..].join(" ");
        // Do not start an expansion on a stopword like "of" or "and"
        let first_low = words[start].to_ascii_lowercase();
        if matches!(
            first_low.as_str(),
            "of" | "for" | "and" | "in" | "to" | "over" | "on" | "the" | "a" | "an"
        ) {
            continue;
        }
        if acronym_matches_expansion(acr, &candidate) {
            return Some(candidate);
        }
    }
    None
}

fn strip_trailing_paren(s: &str) -> String {
    let trimmed = s.trim();
    if let Some(open) = trimmed.rfind('(') {
        if trimmed.ends_with(')') && open > 2 {
            return trimmed[..open].trim().to_string();
        }
    }
    trimmed.to_string()
}

fn clean_term_prefix(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    for prefix in [
        "The ", "the ", "A ", "a ", "An ", "an ", "In ", "For ", "With ", "Using ", "By ",
        "Such as ", "Including ", "Via ",
    ] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest.trim().to_string();
        }
    }
    s.trim_matches(|c: char| matches!(c, ',' | ';' | ':' | '"' | '\'' | '(' | ')'))
        .trim()
        .to_string()
}

fn strip_korean_particles(s: &str) -> String {
    let mut out = s.trim().to_string();
    // Strip common leading conjunctions/fillers
    for lead in ["또한 ", "즉 ", "및 ", "또는 "] {
        if let Some(rest) = out.strip_prefix(lead) {
            out = rest.trim().to_string();
        }
    }
    out
}

fn is_valid_term_candidate(s: &str) -> bool {
    let t = s.trim();
    let char_count = t.chars().count();
    let word_count = t.split_whitespace().count();
    if char_count < 2 || char_count > 64 || word_count > 6 {
        return false;
    }
    let low = t.to_ascii_lowercase();
    !matches!(
        low.as_str(),
        "it" | "this" | "that" | "these" | "those" | "there" | "here" | "which" | "what"
            | "they" | "we" | "you" | "however" | "therefore" | "moreover" | "summary"
            | "overview" | "introduction" | "conclusion" | "section" | "figure" | "table"
            | "이것" | "그것" | "여기" | "따라서" | "또한" | "개요"
    )
}

fn is_valid_technical_phrase(s: &str) -> bool {
    if !is_valid_term_candidate(s) {
        return false;
    }
    let words: Vec<&str> = s.split_whitespace().collect();
    if words.len() < 2 || words.len() > 4 {
        return false;
    }
    // Reject month/date or generic heading phrases
    let low = s.to_ascii_lowercase();
    !matches!(
        low.as_str(),
        "table of contents" | "executive summary" | "next steps" | "key takeaways"
            | "best practices" | "use case" | "use cases"
    )
}

fn dedup_preserve_order(items: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for item in items {
        let key = normalize_text(&item);
        if seen.insert(key) {
            out.push(item);
        }
    }
    out
}

fn regex_full_then_acronym() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"([A-Z][A-Za-z0-9\-]+(?:\s+(?:of|for|and|in|to|over|on|the|[A-Z][A-Za-z0-9\-]+)){1,5})\s*\(([A-Z][A-Za-z0-9]{1,9})\)")
            .expect("valid full-then-acronym regex")
    })
}

fn regex_acronym_then_full() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\b([A-Z][A-Za-z0-9]{1,9})\s*\(([A-Z][A-Za-z0-9\-]+(?:\s+(?:of|for|and|in|to|over|on|the|[A-Z][A-Za-z0-9\-]+)){1,5})\)")
            .expect("valid acronym-then-full regex")
    })
}

fn regex_bilingual_paren() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"([가-힣][가-힣\s·\-]{1,24}?)\s*\(([A-Za-z][A-Za-z0-9\-\s]{1,42})\)")
            .expect("valid bilingual paren regex")
    })
}

fn regex_en_definition() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^([A-Z][A-Za-z0-9\-\s]{1,45}?)\s+(?:is\s+(?:a|an|the)|refers\s+to|stands\s+for|means)\s+(.{12,240})$")
            .expect("valid en definition regex")
    })
}

fn regex_ko_definition() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^([A-Za-z0-9가-힣\-\s]{2,32}?)(?:이란|란|은|는)\s+(.{6,200}(?:이다|입니다|의미한다|뜻한다|기술이다|방식이다|프로토콜이다|개념이다)\.?)$")
            .expect("valid ko definition regex")
    })
}

fn regex_capitalized_phrase() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\b[A-Z][a-zA-Z0-9\-]{2,}(?:\s+[A-Z][a-zA-Z0-9\-]{2,}){1,3}\b")
            .expect("valid capitalized phrase regex")
    })
}
