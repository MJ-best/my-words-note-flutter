use crate::error::Result;
use crate::ingest::extractor::{
    extract_from_pages, ExtractedTermCandidate, KnownLexiconEntry, KnowledgeEnricher,
};
use crate::ingest::pdf::{extract_file, ExtractedDocument};
use crate::model::*;
use crate::normalize::{acronym_matches_expansion, normalize_text, normalized_similarity};
use crate::ontology::Ontology;
use crate::storage::{now_iso, Storage};
use std::collections::HashMap;
use std::path::Path;
use uuid::Uuid;

/// Decision made by the conservative Entity Resolution policy (PRD §10.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolutionDecision {
    /// Safe match to an existing node: link evidence and enrich aliases without duplicating.
    MergeIntoExisting(String),
    /// Cross-domain homonym / polysemy detected: keep separate node and add Inferred CONTRASTS_WITH link.
    CreatePolysemousSeparate { contrast_with_node_id: String },
    /// High lexical similarity but distinct concept: keep separate node and add Inferred RELATED_TO link.
    CreateSeparateWithRelated { related_node_id: String },
    /// Brand-new concept: create fresh `SourceDerived` node.
    CreateNew,
}

/// Runs the complete offline document ingestion pipeline (FR-04, FR-05):
/// 1. Extract pages offline (PDF / TXT / MD)
/// 2. Check SHA-256 duplicate prevention
/// 3. Record `documents` + resumable `ingestion_jobs` checkpointing
/// 4. Run offline extractor (+ optional `KnowledgeEnricher`)
/// 5. Apply conservative Entity Resolution & Graph Integration
/// 6. Link `Source` & `KnowledgeEvidence`
pub fn ingest_document_file(
    storage: &Storage,
    ontology: &Ontology,
    enricher: &dyn KnowledgeEnricher,
    path: &Path,
    title_override: Option<&str>,
) -> Result<IngestionReport> {
    let extracted_doc = extract_file(path)?;
    ingest_extracted_document(storage, ontology, enricher, extracted_doc, title_override)
}

pub fn ingest_extracted_document(
    storage: &Storage,
    ontology: &Ontology,
    enricher: &dyn KnowledgeEnricher,
    extracted_doc: ExtractedDocument,
    title_override: Option<&str>,
) -> Result<IngestionReport> {
    // Deduplicate identical file content
    if let Some(existing) = storage.get_document_by_hash(&extracted_doc.file_hash)? {
        if existing.status == "completed" {
            let linked_nodes = storage.list_nodes_for_document(&existing.id)?;
            return Ok(IngestionReport {
                document: existing,
                extracted_terms: linked_nodes.len(),
                new_nodes_created: 0,
                existing_nodes_linked: linked_nodes.len(),
                new_edges_created: 0,
                sources_recorded: 0,
                top_discovered_terms: linked_nodes
                    .into_iter()
                    .take(10)
                    .map(|n| n.canonical_name)
                    .collect(),
                skipped_duplicate_document: true,
            });
        }
    }

    let now = now_iso();
    let doc_id = Uuid::new_v4().to_string();
    let title = title_override
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            Path::new(&extracted_doc.file_name)
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| extracted_doc.file_name.clone())
        });

    let total_pages = extracted_doc.pages.len() as u32;
    let mut doc = Document {
        id: doc_id.clone(),
        title: title.clone(),
        file_name: extracted_doc.file_name.clone(),
        file_hash: extracted_doc.file_hash.clone(),
        mime_type: extracted_doc.mime_type.clone(),
        page_count: total_pages,
        status: "running".to_string(),
        error_message: None,
        extracted_term_count: 0,
        created_at: now.clone(),
        updated_at: now.clone(),
    };
    storage.insert_document(&doc)?;

    let mut job = IngestionJob {
        id: Uuid::new_v4().to_string(),
        document_id: doc_id.clone(),
        status: "running".to_string(),
        current_page: 0,
        total_pages,
        processed_chunks: 0,
        error_message: None,
        updated_at: now.clone(),
    };
    storage.upsert_ingestion_job(&job)?;

    // Build lexicon snapshot from existing graph for FR-05-04 auto-linking
    let known_lexicon = build_known_lexicon(storage)?;
    let mut output = extract_from_pages(&extracted_doc.pages, ontology, &known_lexicon);

    if let Err(err) = enricher.enrich(&extracted_doc.pages, &mut output) {
        doc.status = "failed".to_string();
        doc.error_message = Some(err.to_string());
        doc.updated_at = now_iso();
        storage.insert_document(&doc)?;
        job.status = "failed".to_string();
        job.error_message = Some(err.to_string());
        job.updated_at = now_iso();
        storage.upsert_ingestion_job(&job)?;
        return Err(err);
    }

    let mut term_to_node_id: HashMap<String, String> = HashMap::new();
    let mut new_nodes_created = 0usize;
    let mut existing_nodes_linked = 0usize;
    let mut new_edges_created = 0usize;
    let mut sources_recorded = 0usize;
    let mut discovered_names = Vec::new();

    for candidate in &output.terms {
        let decision = resolve_candidate(storage, candidate)?;
        let node_id = match decision {
            ResolutionDecision::MergeIntoExisting(existing_id) => {
                existing_nodes_linked += 1;
                storage.update_node_description_if_empty(&existing_id, &candidate.description)?;
                for a in &candidate.aliases {
                    storage.insert_alias(&Alias {
                        id: Uuid::new_v4().to_string(),
                        node_id: existing_id.clone(),
                        text: a.text.clone(),
                        normalized_text: normalize_text(&a.text),
                        language: a.language.clone(),
                        alias_type: a.alias_type,
                        confidence: a.confidence,
                        note: None,
                        verification_status: VerificationStatus::SourceDerived,
                        created_at: now_iso(),
                    })?;
                }
                existing_id
            }
            ResolutionDecision::CreatePolysemousSeparate {
                contrast_with_node_id,
            } => {
                let disambiguated_name =
                    format!("{} ({})", candidate.canonical_name, candidate.domain);
                let created_id = insert_source_derived_node(storage, candidate, &disambiguated_name)?;
                new_nodes_created += 1;

                // Link with Inferred CONTRASTS_WITH so interpreter sees polysemy warning
                ontology.validate_relation(RelationType::ContrastsWith)?;
                let edge = Edge {
                    id: Uuid::new_v4().to_string(),
                    source_node_id: created_id.clone(),
                    relation_type: RelationType::ContrastsWith,
                    target_node_id: contrast_with_node_id,
                    confidence: 0.65,
                    verification_status: VerificationStatus::Inferred,
                    note: Some(format!(
                        "서로 다른 도메인({})에서 동일 표기 발견 — 자동 병합하지 않고 분리됨",
                        candidate.domain
                    )),
                    metadata: serde_json::json!({ "auto_disambiguated": true }),
                    created_at: now_iso(),
                };
                storage.upsert_edge(&edge)?;
                new_edges_created += 1;
                created_id
            }
            ResolutionDecision::CreateSeparateWithRelated { related_node_id } => {
                let created_id =
                    insert_source_derived_node(storage, candidate, &candidate.canonical_name)?;
                new_nodes_created += 1;

                ontology.validate_relation(RelationType::RelatedTo)?;
                let edge = Edge {
                    id: Uuid::new_v4().to_string(),
                    source_node_id: created_id.clone(),
                    relation_type: RelationType::RelatedTo,
                    target_node_id: related_node_id,
                    confidence: 0.55,
                    verification_status: VerificationStatus::Inferred,
                    note: Some("유사 표기 개념 — 보수적 병합 정책에 따라 별도 노드로 연결됨".into()),
                    metadata: serde_json::json!({ "auto_related_similar": true }),
                    created_at: now_iso(),
                };
                storage.upsert_edge(&edge)?;
                new_edges_created += 1;
                created_id
            }
            ResolutionDecision::CreateNew => {
                let created_id =
                    insert_source_derived_node(storage, candidate, &candidate.canonical_name)?;
                new_nodes_created += 1;
                created_id
            }
        };

        // Record document Source & KnowledgeEvidence for this concept
        let source_id = Uuid::new_v4().to_string();
        let src = Source {
            id: source_id.clone(),
            source_type: SourceType::UserDocument,
            title: title.clone(),
            document_id: Some(doc_id.clone()),
            location: Some(format!("Page {}", candidate.page_number)),
            excerpt: Some(candidate.excerpt.clone()),
            translation: None,
            situation: Some("Document Extraction".to_string()),
            verification_status: VerificationStatus::SourceDerived,
            created_at: now_iso(),
        };
        storage.insert_source(&src)?;
        sources_recorded += 1;

        storage.link_evidence(&KnowledgeEvidence {
            id: Uuid::new_v4().to_string(),
            target_kind: "node".to_string(),
            target_id: node_id.clone(),
            source_id,
            confidence: candidate.confidence,
            created_at: now_iso(),
        })?;

        term_to_node_id.insert(normalize_text(&candidate.canonical_name), node_id.clone());
        for a in &candidate.aliases {
            term_to_node_id.insert(normalize_text(&a.text), node_id.clone());
        }
        discovered_names.push(candidate.canonical_name.clone());

        job.current_page = job.current_page.max(candidate.page_number);
        job.processed_chunks += 1;
    }

    // Integrate inferred relation candidates with provenance
    for rel in &output.relations {
        let Some(src_id) = term_to_node_id.get(&normalize_text(&rel.source_term)) else {
            continue;
        };
        let Some(dst_id) = term_to_node_id.get(&normalize_text(&rel.target_term)) else {
            continue;
        };
        if src_id == dst_id {
            continue;
        }
        ontology.validate_relation(rel.relation_type)?;

        let edge = Edge {
            id: Uuid::new_v4().to_string(),
            source_node_id: src_id.clone(),
            relation_type: rel.relation_type,
            target_node_id: dst_id.clone(),
            confidence: rel.confidence.min(0.65), // Inferred relations capped per conservative policy
            verification_status: VerificationStatus::Inferred,
            note: rel.note.clone(),
            metadata: serde_json::json!({ "document_id": doc_id }),
            created_at: now_iso(),
        };
        let persisted_edge_id = storage.upsert_edge(&edge)?;

        let edge_source_id = Uuid::new_v4().to_string();
        storage.insert_source(&Source {
            id: edge_source_id.clone(),
            source_type: SourceType::UserDocument,
            title: title.clone(),
            document_id: Some(doc_id.clone()),
            location: Some(format!("Page {}", rel.page_number)),
            excerpt: Some(rel.excerpt.clone()),
            translation: None,
            situation: Some("Relation Inference".to_string()),
            verification_status: VerificationStatus::Inferred,
            created_at: now_iso(),
        })?;
        storage.link_evidence(&KnowledgeEvidence {
            id: Uuid::new_v4().to_string(),
            target_kind: "edge".to_string(),
            target_id: persisted_edge_id,
            source_id: edge_source_id,
            confidence: rel.confidence.min(0.65),
            created_at: now_iso(),
        })?;
        new_edges_created += 1;
    }

    doc.status = "completed".to_string();
    doc.extracted_term_count = output.terms.len() as u32;
    doc.updated_at = now_iso();
    storage.insert_document(&doc)?;

    job.status = "completed".to_string();
    job.current_page = total_pages;
    job.updated_at = now_iso();
    storage.upsert_ingestion_job(&job)?;

    Ok(IngestionReport {
        document: doc,
        extracted_terms: output.terms.len(),
        new_nodes_created,
        existing_nodes_linked,
        new_edges_created,
        sources_recorded,
        top_discovered_terms: discovered_names.into_iter().take(12).collect(),
        skipped_duplicate_document: false,
    })
}

/// Conservative Entity Resolution policy (PRD §10.3):
/// Prioritizes precision over recall to keep bad concept merges < 1%.
pub fn resolve_candidate(
    storage: &Storage,
    candidate: &ExtractedTermCandidate,
) -> Result<ResolutionDecision> {
    if let Some(ref existing_id) = candidate.matched_existing_node_id {
        if storage.get_node(existing_id)?.is_some() {
            return Ok(ResolutionDecision::MergeIntoExisting(existing_id.clone()));
        }
    }

    let norm_name = normalize_text(&candidate.canonical_name);

    // 1. Exact canonical name match
    let exact_nodes = storage.find_nodes_by_normalized_name(&norm_name)?;
    if let Some(decision) = evaluate_node_matches(&exact_nodes, candidate) {
        return Ok(decision);
    }

    // 2. Exact alias or acronym match (e.g., "RDMA" or "ECMP")
    let mut alias_node_ids = Vec::new();
    for alias in storage.find_aliases_by_normalized(&norm_name)? {
        alias_node_ids.push(alias.node_id);
    }
    for cand_alias in &candidate.aliases {
        let na = normalize_text(&cand_alias.text);
        if na == norm_name {
            continue;
        }
        for alias in storage.find_aliases_by_normalized(&na)? {
            alias_node_ids.push(alias.node_id);
        }
    }
    alias_node_ids.sort();
    alias_node_ids.dedup();

    if !alias_node_ids.is_empty() {
        let mut matched_nodes = Vec::new();
        for nid in alias_node_ids {
            if let Some(n) = storage.get_node(&nid)? {
                matched_nodes.push(n);
            }
        }
        if let Some(decision) = evaluate_node_matches(&matched_nodes, candidate) {
            return Ok(decision);
        }
    }

    // 3. High lexical similarity check (NEVER auto-merge — create separate + Inferred RELATED_TO)
    for existing in storage.list_all_nodes()? {
        if existing.primary_domain.eq_ignore_ascii_case(&candidate.domain) {
            let sim = normalized_similarity(&existing.canonical_name, &candidate.canonical_name);
            if sim >= 0.85 && sim < 1.0 {
                return Ok(ResolutionDecision::CreateSeparateWithRelated {
                    related_node_id: existing.id,
                });
            }
        }
    }

    Ok(ResolutionDecision::CreateNew)
}

fn evaluate_node_matches(
    matched_nodes: &[Node],
    candidate: &ExtractedTermCandidate,
) -> Option<ResolutionDecision> {
    if matched_nodes.is_empty() {
        return None;
    }

    // Prefer exact domain match or acronym expansion match
    for node in matched_nodes {
        let domain_compatible = node.primary_domain.eq_ignore_ascii_case(&candidate.domain)
            || node
                .secondary_domains
                .iter()
                .any(|d| d.eq_ignore_ascii_case(&candidate.domain))
            || (candidate.domain == "General" && matched_nodes.len() == 1);

        let acronym_compatible = candidate.aliases.iter().any(|a| {
            a.alias_type == AliasType::Acronym
                && acronym_matches_expansion(&a.text, &node.canonical_name)
        });

        let type_compatible = node.node_type == candidate.node_type
            || matches!(
                (node.node_type, candidate.node_type),
                (NodeType::Technology, NodeType::Acronym | NodeType::Concept | NodeType::Term)
                    | (NodeType::Concept, NodeType::Term | NodeType::Technology | NodeType::Acronym)
                    | (NodeType::Term, NodeType::Concept | NodeType::Acronym)
                    | (NodeType::Organization, NodeType::Acronym)
            );

        if (domain_compatible && type_compatible) || acronym_compatible {
            return Some(ResolutionDecision::MergeIntoExisting(node.id.clone()));
        }
    }

    // Matched lexically, but domain/type conflicts -> DO NOT merge! Separate polysemous sense!
    Some(ResolutionDecision::CreatePolysemousSeparate {
        contrast_with_node_id: matched_nodes[0].id.clone(),
    })
}

fn insert_source_derived_node(
    storage: &Storage,
    candidate: &ExtractedTermCandidate,
    canonical_name: &str,
) -> Result<String> {
    let now = now_iso();
    let node_id = Uuid::new_v4().to_string();
    let node = Node {
        id: node_id.clone(),
        canonical_name: canonical_name.to_string(),
        normalized_name: normalize_text(canonical_name),
        node_type: candidate.node_type,
        description: candidate.description.clone(),
        primary_domain: candidate.domain.clone(),
        secondary_domains: Vec::new(),
        verification_status: VerificationStatus::SourceDerived,
        metadata: serde_json::json!({ "extracted_offline": true }),
        pack_key: None,
        created_at: now.clone(),
        updated_at: now.clone(),
    };
    storage.upsert_node(&node)?;

    // Always insert canonical alias
    storage.insert_alias(&Alias {
        id: Uuid::new_v4().to_string(),
        node_id: node_id.clone(),
        text: canonical_name.to_string(),
        normalized_text: normalize_text(canonical_name),
        language: candidate.language.clone(),
        alias_type: AliasType::Canonical,
        confidence: candidate.confidence,
        note: None,
        verification_status: VerificationStatus::SourceDerived,
        created_at: now.clone(),
    })?;

    // Also keep raw surface form if disambiguated name had domain suffix appended
    if canonical_name != candidate.canonical_name {
        storage.insert_alias(&Alias {
            id: Uuid::new_v4().to_string(),
            node_id: node_id.clone(),
            text: candidate.canonical_name.clone(),
            normalized_text: normalize_text(&candidate.canonical_name),
            language: candidate.language.clone(),
            alias_type: AliasType::Synonym,
            confidence: candidate.confidence,
            note: None,
            verification_status: VerificationStatus::SourceDerived,
            created_at: now.clone(),
        })?;
    }

    for a in &candidate.aliases {
        storage.insert_alias(&Alias {
            id: Uuid::new_v4().to_string(),
            node_id: node_id.clone(),
            text: a.text.clone(),
            normalized_text: normalize_text(&a.text),
            language: a.language.clone(),
            alias_type: a.alias_type,
            confidence: a.confidence,
            note: None,
            verification_status: VerificationStatus::SourceDerived,
            created_at: now.clone(),
        })?;
    }

    Ok(node_id)
}

fn build_known_lexicon(storage: &Storage) -> Result<Vec<KnownLexiconEntry>> {
    let nodes = storage.list_all_nodes()?;
    let node_map: HashMap<String, Node> = nodes.into_iter().map(|n| (n.id.clone(), n)).collect();
    let aliases = storage.list_all_aliases()?;

    let mut entries = Vec::with_capacity(aliases.len());
    for alias in aliases {
        if let Some(node) = node_map.get(&alias.node_id) {
            entries.push(KnownLexiconEntry {
                node_id: node.id.clone(),
                canonical_name: node.canonical_name.clone(),
                primary_domain: node.primary_domain.clone(),
                node_type: node.node_type,
                match_surface: alias.text,
                normalized_surface: alias.normalized_text,
            });
        }
    }
    Ok(entries)
}
