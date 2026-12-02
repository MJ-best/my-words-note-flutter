use crate::error::{LexoraError, Result};
use crate::model::*;
use crate::ontology::Ontology;
use crate::storage::Storage;
use std::collections::{BTreeMap, HashSet, VecDeque};

pub const DEFAULT_CORE_RELATIONS_LIMIT: usize = 6;

/// Builds a complete `ConceptDetail` view for a node with prioritized core relations
/// (default top 6 per PRD §7.3, or all relations when `expand_relations` is true).
pub fn build_concept_detail(
    storage: &Storage,
    ontology: &Ontology,
    node_id: &str,
    expand_relations: bool,
) -> Result<ConceptDetail> {
    let node = storage
        .get_node(node_id)?
        .ok_or_else(|| LexoraError::NotFound(format!("concept node {node_id}")))?;

    let aliases = storage.get_aliases_for_node(node_id)?;
    let contextual_terms = storage.get_contextual_terms_for_node(node_id)?;
    let user_preferences = storage.get_preferences_for_node(node_id)?;
    let sources = storage.get_sources_for_node(node_id)?;

    let mut aliases_by_language: BTreeMap<String, Vec<Alias>> = BTreeMap::new();
    for alias in &aliases {
        aliases_by_language
            .entry(alias.language.clone())
            .or_default()
            .push(alias.clone());
    }

    let translations = build_translation_candidates(
        &node,
        &aliases,
        &contextual_terms,
        &user_preferences,
        None,
        None,
    );

    let all_related = collect_direct_relations(storage, ontology, node_id)?;
    let total_relation_count = all_related.len();

    let mut broader_concepts = Vec::new();
    let mut narrower_concepts = Vec::new();
    for rel in &all_related {
        match (rel.relation_type, rel.direction.as_str()) {
            (RelationType::IsA | RelationType::PartOf, "outgoing") => {
                broader_concepts.push(rel.clone());
            }
            (RelationType::IsA | RelationType::PartOf, "incoming") => {
                narrower_concepts.push(rel.clone());
            }
            _ => {}
        }
    }

    let related_concepts = if expand_relations {
        all_related
    } else {
        all_related
            .into_iter()
            .take(DEFAULT_CORE_RELATIONS_LIMIT)
            .collect()
    };

    Ok(ConceptDetail {
        node,
        aliases_by_language,
        translations,
        user_preferences,
        broader_concepts,
        narrower_concepts,
        related_concepts,
        total_relation_count,
        relations_expanded: expand_relations,
        sources,
    })
}

/// Collects direct neighbors sorted by ontology priority, edge confidence, and verification status.
/// Deduplicates symmetric edges and skips self-loops.
pub fn collect_direct_relations(
    storage: &Storage,
    ontology: &Ontology,
    node_id: &str,
) -> Result<Vec<RelatedConcept>> {
    let edges = storage.get_edges_for_node(node_id)?;
    let mut seen_keys: HashSet<(String, String)> = HashSet::new();
    let mut scored: Vec<(f64, RelatedConcept)> = Vec::new();

    for edge in edges {
        let (neighbor_id, direction) = if edge.source_node_id == node_id {
            (
                edge.target_node_id.clone(),
                if edge.relation_type.is_symmetric() {
                    "symmetric".to_string()
                } else {
                    "outgoing".to_string()
                },
            )
        } else if edge.target_node_id == node_id {
            (
                edge.source_node_id.clone(),
                if edge.relation_type.is_symmetric() {
                    "symmetric".to_string()
                } else {
                    "incoming".to_string()
                },
            )
        } else {
            continue;
        };

        if neighbor_id == node_id {
            continue;
        }

        let dedup_key = (neighbor_id.clone(), edge.relation_type.as_str().to_string());
        if !seen_keys.insert(dedup_key) {
            continue;
        }

        let Some(neighbor) = storage.get_node(&neighbor_id)? else {
            continue;
        };

        let rel_prio = ontology.relation_priority(edge.relation_type) as f64 / 100.0;
        let ver_w = edge.verification_status.reliability_score();
        let priority_score = rel_prio * 0.45 + edge.confidence * 0.35 + ver_w * 0.20;

        scored.push((
            priority_score,
            RelatedConcept {
                edge_id: edge.id,
                node_id: neighbor.id,
                canonical_name: neighbor.canonical_name,
                primary_domain: neighbor.primary_domain,
                node_type: neighbor.node_type,
                relation_type: edge.relation_type,
                direction,
                confidence: edge.confidence,
                verification_status: edge.verification_status,
                note: edge.note,
            },
        ));
    }

    scored.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.1.canonical_name.cmp(&b.1.canonical_name))
    });

    Ok(scored.into_iter().map(|(_, r)| r).collect())
}

/// Cycle-safe, duplicate-safe multi-hop BFS traversal returning visited nodes with hop distance
/// and connecting path summary (PRD §7.3 FR-03).
pub fn traverse_neighborhood(
    storage: &Storage,
    ontology: &Ontology,
    start_node_id: &str,
    max_depth: usize,
    max_nodes: usize,
) -> Result<Vec<(usize, RelatedConcept)>> {
    let mut visited: HashSet<String> = HashSet::new();
    visited.insert(start_node_id.to_string());

    let mut queue: VecDeque<(String, usize)> = VecDeque::new();
    queue.push_back((start_node_id.to_string(), 0));

    let mut results: Vec<(usize, RelatedConcept)> = Vec::new();

    while let Some((current_id, depth)) = queue.pop_front() {
        if depth >= max_depth || results.len() >= max_nodes {
            continue;
        }
        let neighbors = collect_direct_relations(storage, ontology, &current_id)?;
        for neighbor in neighbors {
            if visited.insert(neighbor.node_id.clone()) {
                let next_depth = depth + 1;
                let next_id = neighbor.node_id.clone();
                results.push((next_depth, neighbor));
                if results.len() >= max_nodes {
                    break;
                }
                if next_depth < max_depth {
                    queue.push_back((next_id, next_depth));
                }
            }
        }
    }

    Ok(results)
}

/// Builds a compact, degree-prioritized snapshot of the local Knowledge Graph suitable for
/// minimalist visual exploration on iOS, macOS, and Android.
pub fn build_graph_snapshot(
    storage: &Storage,
    domain_filter: Option<&str>,
    limit: usize,
) -> Result<GraphSnapshot> {
    let all_nodes = storage.list_all_nodes()?;
    let all_aliases = storage.list_all_aliases()?;
    let all_edges = storage.list_all_edges()?;

    let mut acronym_by_node: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    for alias in all_aliases {
        if alias.alias_type == AliasType::Acronym {
            acronym_by_node
                .entry(alias.node_id)
                .or_insert(alias.text);
        }
    }

    let mut degree_by_node: std::collections::HashMap<String, usize> =
        std::collections::HashMap::new();
    for edge in &all_edges {
        *degree_by_node.entry(edge.source_node_id.clone()).or_insert(0) += 1;
        *degree_by_node.entry(edge.target_node_id.clone()).or_insert(0) += 1;
    }

    let mut filtered: Vec<GraphNodeSummary> = all_nodes
        .into_iter()
        .filter(|n| match domain_filter {
            Some(dom) if !dom.trim().is_empty() => n.primary_domain.eq_ignore_ascii_case(dom),
            _ => true,
        })
        .map(|n| {
            let deg = degree_by_node.get(&n.id).copied().unwrap_or(0);
            let acronym = acronym_by_node.get(&n.id).cloned();
            GraphNodeSummary {
                node_id: n.id,
                canonical_name: n.canonical_name,
                acronym,
                node_type: n.node_type,
                primary_domain: n.primary_domain,
                verification_status: n.verification_status,
                degree: deg,
            }
        })
        .collect();

    // Prioritize connected concepts first so the visual graph highlights ontology structure
    filtered.sort_by(|a, b| {
        b.degree
            .cmp(&a.degree)
            .then_with(|| a.primary_domain.cmp(&b.primary_domain))
            .then_with(|| a.canonical_name.cmp(&b.canonical_name))
    });
    filtered.truncate(limit.max(1));

    let included: HashSet<String> = filtered.iter().map(|n| n.node_id.clone()).collect();
    let edges: Vec<GraphEdgeSummary> = all_edges
        .into_iter()
        .filter(|e| included.contains(&e.source_node_id) && included.contains(&e.target_node_id))
        .map(|e| GraphEdgeSummary {
            edge_id: e.id,
            source_id: e.source_node_id,
            target_id: e.target_node_id,
            relation_type: e.relation_type,
            confidence: e.confidence,
            verification_status: e.verification_status,
            note: e.note,
        })
        .collect();

    Ok(GraphSnapshot {
        nodes: filtered,
        edges,
    })
}

/// Merges `user_preferences`, `contextual_terms`, and translation `aliases` into a ranked,
/// evidence-aware list of `TranslationCandidate`s without conflating user preference with
/// official/verified sources (FR-02, FR-06, FR-07).
pub fn build_translation_candidates(
    node: &Node,
    aliases: &[Alias],
    contextual_terms: &[ContextualTerm],
    preferences: &[UserPreference],
    domain_hint: Option<&str>,
    context_hint: Option<&str>,
) -> Vec<TranslationCandidate> {
    let mut out: Vec<TranslationCandidate> = Vec::new();
    let mut seen: HashSet<(String, String, String)> = HashSet::new();

    // 1. User preferences ALWAYS surface first, explicitly marked `UserPreferred`
    for pref in preferences {
        let key = (
            pref.language.clone(),
            pref.preferred_text.to_lowercase(),
            pref.situation.to_lowercase(),
        );
        if seen.insert(key) {
            out.push(TranslationCandidate {
                language: pref.language.clone(),
                text: pref.preferred_text.clone(),
                domain: if pref.domain.is_empty() {
                    node.primary_domain.clone()
                } else {
                    pref.domain.clone()
                },
                situation: if pref.situation.is_empty() {
                    None
                } else {
                    Some(pref.situation.clone())
                },
                register: None,
                confidence: 1.0,
                note: pref.note.clone(),
                verification_status: VerificationStatus::UserPreferred,
                is_user_preferred: true,
            });
        }
    }

    // 2. Context-specific candidates
    let mut ctx_sorted: Vec<&ContextualTerm> = contextual_terms.iter().collect();
    ctx_sorted.sort_by(|a, b| {
        let score_a = context_relevance(a, domain_hint, context_hint);
        let score_b = context_relevance(b, domain_hint, context_hint);
        score_b
            .partial_cmp(&score_a)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    for ct in ctx_sorted {
        let is_pref = preferences.iter().any(|p| {
            p.language == ct.language
                && p.preferred_text.eq_ignore_ascii_case(&ct.expression)
                && (p.situation.is_empty() || p.situation.eq_ignore_ascii_case(&ct.situation))
        });
        let key = (
            ct.language.clone(),
            ct.expression.to_lowercase(),
            ct.situation.to_lowercase(),
        );
        if seen.insert(key) {
            out.push(TranslationCandidate {
                language: ct.language.clone(),
                text: ct.expression.clone(),
                domain: ct.domain.clone(),
                situation: Some(ct.situation.clone()),
                register: ct.register.clone(),
                confidence: ct.confidence,
                note: ct.note.clone(),
                verification_status: ct.verification_status,
                is_user_preferred: is_pref,
            });
        }
    }

    // 3. Remaining translation/synonym aliases not already represented in contextual terms
    let existing_lang_text: HashSet<(String, String)> = out
        .iter()
        .map(|c| (c.language.clone(), c.text.to_lowercase()))
        .collect();

    for alias in aliases {
        if matches!(
            alias.alias_type,
            AliasType::Translation | AliasType::Synonym
        ) {
            let pair = (alias.language.clone(), alias.text.to_lowercase());
            if !existing_lang_text.contains(&pair) {
                let key = (alias.language.clone(), alias.text.to_lowercase(), String::new());
                if seen.insert(key) {
                    out.push(TranslationCandidate {
                        language: alias.language.clone(),
                        text: alias.text.clone(),
                        domain: node.primary_domain.clone(),
                        situation: None,
                        register: None,
                        confidence: alias.confidence,
                        note: alias.note.clone(),
                        verification_status: alias.verification_status,
                        is_user_preferred: false,
                    });
                }
            }
        }
    }

    out
}

fn context_relevance(
    ct: &ContextualTerm,
    domain_hint: Option<&str>,
    context_hint: Option<&str>,
) -> f64 {
    let mut s = ct.confidence;
    if let Some(d) = domain_hint {
        if ct.domain.eq_ignore_ascii_case(d) {
            s += 0.4;
        }
    }
    if let Some(c) = context_hint {
        if ct.situation.to_lowercase().contains(&c.to_lowercase()) {
            s += 0.5;
        }
    }
    s
}
