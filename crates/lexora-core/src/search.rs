use crate::error::Result;
use crate::graph::{build_translation_candidates, collect_direct_relations};
use crate::model::*;
use crate::normalize::{build_fts5_query, detect_language, normalize_compact, normalize_text};
use crate::ontology::Ontology;
use crate::storage::{now_iso, Storage};
use rusqlite::params;
use std::collections::HashMap;
use uuid::Uuid;

/// Ranking weights matching PRD §11.2:
/// S = w_e*E + w_a*A + w_d*D + w_c*C + w_u*U + w_r*R + w_f*F
#[derive(Debug, Clone, Copy)]
pub struct RankingWeights {
    pub exact: f64,
    pub alias: f64,
    pub domain: f64,
    pub context: f64,
    pub user_preference: f64,
    pub source_reliability: f64,
    pub fts: f64,
}

impl Default for RankingWeights {
    fn default() -> Self {
        Self {
            exact: 1.00,
            alias: 0.88,
            domain: 0.30,
            context: 0.25,
            user_preference: 0.20,
            source_reliability: 0.15,
            fts: 0.35,
        }
    }
}

#[derive(Default)]
struct CandidateSignals {
    exact_score: f64,
    alias_score: f64,
    fts_score: f64,
    matched_text: String,
    match_reason: String,
}

impl CandidateSignals {
    fn update_match(&mut self, exact: f64, alias: f64, fts: f64, text: String, reason: &str) {
        let prev_best = self.exact_score.max(self.alias_score).max(self.fts_score);
        let new_best = exact.max(alias).max(fts);
        self.exact_score = self.exact_score.max(exact);
        self.alias_score = self.alias_score.max(alias);
        self.fts_score = self.fts_score.max(fts);
        if new_best > prev_best || self.matched_text.is_empty() {
            self.matched_text = text;
            self.match_reason = reason.to_string();
        }
    }
}

/// Offline multi-stage Universal Lookup engine (PRD FR-01, FR-02, §11).
pub fn search(
    storage: &Storage,
    ontology: &Ontology,
    raw_query: &str,
    options: &SearchOptions,
) -> Result<Vec<SearchHit>> {
    let trimmed = raw_query.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    let norm = normalize_text(trimmed);
    let compact = normalize_compact(trimmed);
    let detected_lang = detect_language(trimmed);
    let weights = RankingWeights::default();

    let mut candidates: HashMap<String, CandidateSignals> = HashMap::new();

    // -----------------------------------------------------------------------
    // Stage 1: Exact canonical name match
    // -----------------------------------------------------------------------
    for node in storage.find_nodes_by_normalized_name(&norm)? {
        candidates.entry(node.id).or_default().update_match(
            1.0,
            0.0,
            0.0,
            node.canonical_name,
            "Exact Concept Match",
        );
    }

    // -----------------------------------------------------------------------
    // Stage 2: Exact alias & acronym match (both normalized and compact)
    // -----------------------------------------------------------------------
    for alias in storage.find_aliases_by_normalized(&norm)? {
        let (exact, alias_s, reason) = match alias.alias_type {
            AliasType::Acronym => (1.0, 0.95, "Acronym Match"),
            AliasType::Canonical => (1.0, 0.90, "Exact Canonical Alias"),
            AliasType::Translation => (0.0, 1.0, "Multilingual Translation Match"),
            _ => (0.0, 0.95, "Exact Alias Match"),
        };
        candidates.entry(alias.node_id).or_default().update_match(
            exact,
            alias_s,
            0.0,
            alias.text,
            reason,
        );
    }

    if !compact.is_empty() && compact != norm {
        for alias in storage.find_aliases_by_compact(&compact)? {
            let reason = if alias.alias_type == AliasType::Acronym {
                "Acronym Compact Match"
            } else {
                "Compact Alias Match"
            };
            candidates.entry(alias.node_id).or_default().update_match(
                0.92,
                0.92,
                0.0,
                alias.text,
                reason,
            );
        }
    }

    // -----------------------------------------------------------------------
    // Stage 2b: User preference text match (searching by your own preferred term!)
    // -----------------------------------------------------------------------
    {
        let mut stmt = storage.conn().prepare(
            "SELECT node_id, preferred_text FROM user_preferences
             WHERE lower(preferred_text) = lower(?1) OR lower(preferred_text) LIKE ?2",
        )?;
        let like_pat = format!("%{}%", trimmed.to_lowercase());
        let rows = stmt.query_map(params![trimmed, like_pat], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?;
        for row in rows {
            let (node_id, pref_text) = row?;
            let is_exact = normalize_text(&pref_text) == norm;
            candidates.entry(node_id).or_default().update_match(
                if is_exact { 0.95 } else { 0.0 },
                if is_exact { 1.0 } else { 0.65 },
                0.0,
                pref_text,
                "User Preferred Expression",
            );
        }
    }

    // -----------------------------------------------------------------------
    // Stage 3: Fast prefix & substring match across aliases & nodes
    // (Essential for instant autocomplete & CJK/Korean/Russian partial queries)
    // -----------------------------------------------------------------------
    {
        let prefix_pat = format!("{norm}%");
        let sub_pat = format!("%{norm}%");
        let mut stmt = storage.conn().prepare(
            "SELECT node_id, text, normalized_text, alias_type
             FROM aliases
             WHERE normalized_text LIKE ?1 OR normalized_text LIKE ?2
             LIMIT 60",
        )?;
        let rows = stmt.query_map(params![prefix_pat, sub_pat], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?;
        for row in rows {
            let (node_id, text, ntext, atype) = row?;
            if ntext == norm {
                continue;
            }
            let (score, reason) = if ntext.starts_with(&norm) {
                (
                    if atype == "ACRONYM" { 0.78 } else { 0.68 },
                    "Prefix Alias Match",
                )
            } else {
                (0.48, "Partial Alias Match")
            };
            candidates
                .entry(node_id)
                .or_default()
                .update_match(0.0, score, 0.0, text, reason);
        }
    }

    // -----------------------------------------------------------------------
    // Stage 4: SQLite FTS5 Full-Text Match (aliases_fts + nodes_fts + sources_fts)
    // -----------------------------------------------------------------------
    if let Some(fts_q) = build_fts5_query(trimmed) {
        // 4a. Aliases FTS5
        if let Ok(mut stmt) = storage.conn().prepare(
            "SELECT node_id, text, bm25(aliases_fts) AS rank
             FROM aliases_fts
             WHERE aliases_fts MATCH ?1
             ORDER BY rank ASC
             LIMIT 40",
        ) {
            if let Ok(rows) = stmt.query_map(params![fts_q], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, f64>(2)?,
                ))
            }) {
                for row in rows.flatten() {
                    let (node_id, text, bm25_val) = row;
                    let norm_bm25 = bm25_to_unit(bm25_val);
                    candidates.entry(node_id).or_default().update_match(
                        0.0,
                        0.0,
                        norm_bm25,
                        text,
                        "Full-Text Alias Match",
                    );
                }
            }
        }

        // 4b. Nodes FTS5 (canonical_name + description + domain)
        if let Ok(mut stmt) = storage.conn().prepare(
            "SELECT node_id, canonical_name, bm25(nodes_fts) AS rank
             FROM nodes_fts
             WHERE nodes_fts MATCH ?1
             ORDER BY rank ASC
             LIMIT 40",
        ) {
            if let Ok(rows) = stmt.query_map(params![fts_q], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, f64>(2)?,
                ))
            }) {
                for row in rows.flatten() {
                    let (node_id, cname, bm25_val) = row;
                    let norm_bm25 = bm25_to_unit(bm25_val) * 0.85;
                    candidates.entry(node_id).or_default().update_match(
                        0.0,
                        0.0,
                        norm_bm25,
                        cname,
                        "Definition / Concept Match",
                    );
                }
            }
        }

        // 4c. Document Excerpts FTS5 (surfaces concepts backed by matching meeting PDF excerpts)
        if let Ok(mut stmt) = storage.conn().prepare(
            "SELECT DISTINCT ke.target_id, s.title, bm25(sources_fts) AS rank
             FROM sources_fts
             JOIN sources s ON s.id = sources_fts.source_id
             JOIN knowledge_evidence ke ON ke.source_id = s.id AND ke.target_kind = 'node'
             WHERE sources_fts MATCH ?1
             ORDER BY rank ASC
             LIMIT 20",
        ) {
            if let Ok(rows) = stmt.query_map(params![fts_q], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, f64>(2)?,
                ))
            }) {
                for row in rows.flatten() {
                    let (node_id, title, bm25_val) = row;
                    let norm_bm25 = bm25_to_unit(bm25_val) * 0.70;
                    candidates.entry(node_id).or_default().update_match(
                        0.0,
                        0.0,
                        norm_bm25,
                        title,
                        "Document Context Match",
                    );
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // Stage 5: Context/Situation fallback substring match on contextual_terms
    // -----------------------------------------------------------------------
    {
        let sub_pat = format!("%{norm}%");
        let mut stmt = storage.conn().prepare(
            "SELECT DISTINCT ct.node_id, ct.expression
             FROM contextual_terms ct
             JOIN contexts c ON c.id = ct.context_id
             WHERE ct.normalized_expression LIKE ?1 OR lower(c.situation) LIKE ?2
             LIMIT 30",
        )?;
        let raw_like = format!("%{}%", trimmed.to_lowercase());
        let rows = stmt.query_map(params![sub_pat, raw_like], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?;
        for row in rows {
            let (node_id, expr) = row?;
            candidates.entry(node_id).or_default().update_match(
                0.0,
                0.52,
                0.0,
                expr,
                "Contextual Term Match",
            );
        }
    }

    // -----------------------------------------------------------------------
    // Stage 6: Score, Rank, Detect Polysemy, and Assemble Compact Cards (PRD §8.2)
    // -----------------------------------------------------------------------
    let exact_or_alias_hits: usize = candidates
        .values()
        .filter(|s| s.exact_score >= 0.9 || s.alias_score >= 0.9)
        .count();

    let mut hits: Vec<SearchHit> = Vec::with_capacity(candidates.len());

    for (node_id, sig) in candidates {
        let Some(node) = storage.get_node(&node_id)? else {
            continue;
        };

        // Optional language filter
        let aliases = storage.get_aliases_for_node(&node.id)?;
        if let Some(ref lang_filter) = options.language_filter {
            if !aliases.iter().any(|a| a.language.eq_ignore_ascii_case(lang_filter)) {
                continue;
            }
        }

        let contextual_terms = storage.get_contextual_terms_for_node(&node.id)?;
        let prefs = storage.get_preferences_for_node(&node.id)?;

        // Domain score
        let domain_score = match options.domain_filter.as_deref() {
            Some(df) => {
                if node.primary_domain.eq_ignore_ascii_case(df) {
                    1.0
                } else if node
                    .secondary_domains
                    .iter()
                    .any(|d| d.eq_ignore_ascii_case(df))
                {
                    0.6
                } else {
                    // When explicit domain filter is set, strongly penalize unrelated domains
                    -0.75
                }
            }
            None => 0.0,
        };

        // Context score
        let context_score = match options.context_filter.as_deref() {
            Some(cf) => {
                let cf_low = cf.to_lowercase();
                if contextual_terms
                    .iter()
                    .any(|ct| ct.situation.to_lowercase().contains(&cf_low))
                    || prefs
                        .iter()
                        .any(|p| p.situation.to_lowercase().contains(&cf_low))
                {
                    1.0
                } else {
                    0.0
                }
            }
            None => 0.0,
        };

        // User preference score
        let pref_score = if prefs.is_empty() { 0.0 } else { 1.0 };

        // Source reliability score
        let reliability = node.verification_status.reliability_score();

        let total_score = weights.exact * sig.exact_score
            + weights.alias * sig.alias_score
            + weights.domain * domain_score
            + weights.context * context_score
            + weights.user_preference * pref_score
            + weights.source_reliability * reliability
            + weights.fts * sig.fts_score;

        if options.domain_filter.is_some() && domain_score < 0.0 {
            continue;
        }

        let acronym = aliases
            .iter()
            .find(|a| a.alias_type == AliasType::Acronym)
            .map(|a| a.text.clone());

        let translations = build_translation_candidates(
            &node,
            &aliases,
            &contextual_terms,
            &prefs,
            options.domain_filter.as_deref(),
            options.context_filter.as_deref(),
        );

        let preferred_translation = prefs.first().map(|p| p.preferred_text.clone());
        let related_preview = collect_direct_relations(storage, ontology, &node.id)?
            .into_iter()
            .take(5)
            .collect();
        let source_count = storage.count_sources_for_node(&node.id)?;

        let summary = summarize_description(&node.description, 160);

        let top_translations = select_diverse_top_translations(translations, 10);

        hits.push(SearchHit {
            node_id: node.id,
            canonical_name: node.canonical_name,
            acronym,
            node_type: node.node_type,
            primary_domain: node.primary_domain,
            secondary_domains: node.secondary_domains,
            summary,
            matched_text: sig.matched_text,
            match_reason: sig.match_reason,
            detected_query_language: detected_lang.clone(),
            score: (total_score * 1000.0).round() / 1000.0,
            verification_status: node.verification_status,
            preferred_translation,
            top_translations,
            related_preview,
            source_count,
            polysemy_count: if exact_or_alias_hits > 1 {
                exact_or_alias_hits as u32
            } else {
                1
            },
        });
    }

    hits.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.canonical_name.cmp(&b.canonical_name))
    });

    hits.truncate(options.limit);

    if options.record_history && !hits.is_empty() {
        let entry = SearchHistoryEntry {
            id: Uuid::new_v4().to_string(),
            query: trimmed.to_string(),
            detected_language: detected_lang,
            domain_filter: options.domain_filter.clone(),
            result_count: hits.len() as u32,
            searched_at: now_iso(),
        };
        let _ = storage.record_search(&entry);
    }

    Ok(hits)
}

/// Picks up to `limit` translation candidates ensuring every available language
/// (`ko`, `en`, `ru`, `ja`, etc.) gets its top candidate included first before
/// filling remaining slots, so client-side language filtering never misses a language.
fn select_diverse_top_translations(
    translations: Vec<TranslationCandidate>,
    limit: usize,
) -> Vec<TranslationCandidate> {
    let mut selected: Vec<TranslationCandidate> = Vec::with_capacity(limit.min(translations.len()));
    let mut overflow: Vec<TranslationCandidate> = Vec::new();
    let mut seen_langs: std::collections::HashSet<String> = std::collections::HashSet::new();

    for cand in translations {
        if cand.is_user_preferred || seen_langs.insert(cand.language.to_lowercase()) {
            selected.push(cand);
        } else {
            overflow.push(cand);
        }
    }

    for cand in overflow {
        if selected.len() >= limit {
            break;
        }
        selected.push(cand);
    }

    selected.truncate(limit);
    selected
}

/// Converts SQLite FTS5 BM25 (lower/more negative = better) into `(0.0, 1.0]`.
fn bm25_to_unit(bm25: f64) -> f64 {
    let mag = (-bm25).max(0.0);
    // Smooth saturating transform: 0 -> 0.5, 5 -> 0.83, 20 -> 0.95
    (mag + 1.0) / (mag + 2.0)
}

fn summarize_description(desc: &str, max_chars: usize) -> String {
    let trimmed = desc.trim();
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_string();
    }
    let truncated: String = trimmed.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{truncated}…")
}
