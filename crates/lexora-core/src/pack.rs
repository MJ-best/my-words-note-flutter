use crate::error::Result;
use crate::model::*;
use crate::normalize::normalize_text;
use crate::ontology::Ontology;
use crate::storage::{now_iso, Storage};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use uuid::Uuid;

pub const PACK_TECH_NETWORKING_AI: &str =
    include_str!("../../../data/packs/tech_networking_ai.json");
pub const PACK_MEDICAL_INTERPRETING: &str =
    include_str!("../../../data/packs/medical_interpreting.json");
pub const PACK_LEGAL_INTERPRETING: &str =
    include_str!("../../../data/packs/legal_interpreting.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackAliasSpec {
    pub text: String,
    pub language: String,
    pub alias_type: String,
    #[serde(default = "default_conf")]
    pub confidence: f64,
    #[serde(default)]
    pub situation: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackContextualTermSpec {
    pub domain: String,
    pub situation: String,
    pub language: String,
    pub expression: String,
    #[serde(default)]
    pub register: Option<String>,
    #[serde(default = "default_conf")]
    pub confidence: f64,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackExampleSpec {
    pub language: String,
    pub text: String,
    #[serde(default)]
    pub translation: Option<String>,
    #[serde(default)]
    pub situation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackConceptSpec {
    pub key: String,
    pub canonical_name: String,
    pub node_type: String,
    pub primary_domain: String,
    #[serde(default)]
    pub secondary_domains: Vec<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub aliases: Vec<PackAliasSpec>,
    #[serde(default)]
    pub contextual_terms: Vec<PackContextualTermSpec>,
    #[serde(default)]
    pub examples: Vec<PackExampleSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackRelationSpec {
    pub source_key: String,
    pub relation_type: String,
    pub target_key: String,
    #[serde(default = "default_conf")]
    pub confidence: f64,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgePack {
    pub schema_version: String,
    pub pack_id: String,
    pub title: String,
    pub description: String,
    pub primary_domain: String,
    #[serde(default = "default_source_type")]
    pub source_type: String,
    #[serde(default = "default_verification")]
    pub verification_status: String,
    #[serde(default)]
    pub languages: Vec<String>,
    pub concepts: Vec<PackConceptSpec>,
    #[serde(default)]
    pub relations: Vec<PackRelationSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackImportSummary {
    pub pack_id: String,
    pub title: String,
    pub nodes_imported: usize,
    pub aliases_imported: usize,
    pub edges_imported: usize,
    pub contextual_terms_imported: usize,
    pub examples_imported: usize,
}

fn default_conf() -> f64 {
    0.9
}

fn default_source_type() -> String {
    "LocalKnowledgePack".to_string()
}

fn default_verification() -> String {
    "Verified".to_string()
}

pub fn load_pack_from_file(path: &Path) -> Result<KnowledgePack> {
    let raw = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&raw)?)
}

pub fn builtin_packs() -> Result<Vec<KnowledgePack>> {
    Ok(vec![
        serde_json::from_str(PACK_TECH_NETWORKING_AI)?,
        serde_json::from_str(PACK_MEDICAL_INTERPRETING)?,
        serde_json::from_str(PACK_LEGAL_INTERPRETING)?,
    ])
}

/// Idempotently imports a Knowledge Pack into SQLite using deterministic UUIDv5 IDs
/// keyed on `pack_id + concept.key`, so re-importing never duplicates nodes or edges.
pub fn import_pack(
    storage: &Storage,
    ontology: &Ontology,
    pack: &KnowledgePack,
) -> Result<PackImportSummary> {
    let now = now_iso();
    let source_type = SourceType::from_str_lossy(&pack.source_type);
    let verification = VerificationStatus::from_str_lossy(&pack.verification_status);

    // Pack-level provenance source
    let pack_source_id = deterministic_id(&format!("pack_source:{}", pack.pack_id));
    let pack_source = Source {
        id: pack_source_id.clone(),
        source_type,
        title: pack.title.clone(),
        document_id: None,
        location: Some(format!("pack:{}", pack.pack_id)),
        excerpt: Some(pack.description.clone()),
        translation: None,
        situation: None,
        verification_status: verification,
        created_at: now.clone(),
    };
    storage.insert_source(&pack_source)?;

    let mut key_to_node_id: HashMap<String, String> = HashMap::new();
    let mut nodes_imported = 0usize;
    let mut aliases_imported = 0usize;
    let mut contextual_terms_imported = 0usize;
    let mut examples_imported = 0usize;

    for concept in &pack.concepts {
        let full_key = format!("{}:{}", pack.pack_id, concept.key);
        let node_id = if let Some(existing) = storage.get_node_by_pack_key(&full_key)? {
            existing.id
        } else {
            deterministic_id(&format!("node:{full_key}"))
        };

        let node = Node {
            id: node_id.clone(),
            canonical_name: concept.canonical_name.clone(),
            normalized_name: normalize_text(&concept.canonical_name),
            node_type: NodeType::from_str_lossy(&concept.node_type),
            description: concept.description.clone(),
            primary_domain: concept.primary_domain.clone(),
            secondary_domains: concept.secondary_domains.clone(),
            verification_status: verification,
            metadata: serde_json::json!({ "pack_id": pack.pack_id }),
            pack_key: Some(full_key.clone()),
            created_at: now.clone(),
            updated_at: now.clone(),
        };
        storage.upsert_node(&node)?;
        nodes_imported += 1;
        key_to_node_id.insert(concept.key.clone(), node_id.clone());

        // Link pack-level provenance evidence
        storage.link_evidence(&KnowledgeEvidence {
            id: deterministic_id(&format!("ev:node:{node_id}:{pack_source_id}")),
            target_kind: "node".to_string(),
            target_id: node_id.clone(),
            source_id: pack_source_id.clone(),
            confidence: 0.98,
            created_at: now.clone(),
        })?;

        // Ensure canonical alias exists
        let canonical_lang = concept
            .aliases
            .iter()
            .find(|a| a.alias_type.eq_ignore_ascii_case("CANONICAL"))
            .map(|a| a.language.clone())
            .unwrap_or_else(|| crate::normalize::detect_language(&concept.canonical_name));
        let canonical_alias = Alias {
            id: deterministic_id(&format!("alias:{node_id}:canonical:{}", concept.canonical_name)),
            node_id: node_id.clone(),
            text: concept.canonical_name.clone(),
            normalized_text: normalize_text(&concept.canonical_name),
            language: canonical_lang,
            alias_type: AliasType::Canonical,
            confidence: 1.0,
            note: None,
            verification_status: verification,
            created_at: now.clone(),
        };
        storage.insert_alias(&canonical_alias)?;

        for a in &concept.aliases {
            let alias = Alias {
                id: deterministic_id(&format!(
                    "alias:{node_id}:{}:{}:{}",
                    a.language, a.alias_type, a.text
                )),
                node_id: node_id.clone(),
                text: a.text.clone(),
                normalized_text: normalize_text(&a.text),
                language: a.language.clone(),
                alias_type: AliasType::from_str_lossy(&a.alias_type),
                confidence: a.confidence,
                note: a.note.clone(),
                verification_status: verification,
                created_at: now.clone(),
            };
            storage.insert_alias(&alias)?;
            aliases_imported += 1;
        }

        for ct in &concept.contextual_terms {
            let ctx_id = storage.ensure_context(&ct.domain, &ct.situation, None)?;
            let term = ContextualTerm {
                id: deterministic_id(&format!(
                    "ct:{node_id}:{ctx_id}:{}:{}",
                    ct.language, ct.expression
                )),
                node_id: node_id.clone(),
                context_id: ctx_id,
                domain: ct.domain.clone(),
                situation: ct.situation.clone(),
                language: ct.language.clone(),
                expression: ct.expression.clone(),
                register: ct.register.clone(),
                confidence: ct.confidence,
                note: ct.note.clone(),
                verification_status: verification,
            };
            storage.upsert_contextual_term(&term)?;
            contextual_terms_imported += 1;
        }

        for (ex_idx, ex) in concept.examples.iter().enumerate() {
            let ex_source_id = deterministic_id(&format!("ex:{full_key}:{ex_idx}"));
            let ex_source = Source {
                id: ex_source_id.clone(),
                source_type,
                title: format!("{} — Example", pack.title),
                document_id: None,
                location: ex.situation.clone(),
                excerpt: Some(ex.text.clone()),
                translation: ex.translation.clone(),
                situation: ex.situation.clone(),
                verification_status: verification,
                created_at: now.clone(),
            };
            storage.insert_source(&ex_source)?;
            storage.link_evidence(&KnowledgeEvidence {
                id: deterministic_id(&format!("ev:node:{node_id}:{ex_source_id}")),
                target_kind: "node".to_string(),
                target_id: node_id.clone(),
                source_id: ex_source_id,
                confidence: 0.95,
                created_at: now.clone(),
            })?;
            examples_imported += 1;
        }
    }

    let mut edges_imported = 0usize;
    for rel in &pack.relations {
        let Some(src_id) = key_to_node_id.get(&rel.source_key) else {
            continue;
        };
        let Some(dst_id) = key_to_node_id.get(&rel.target_key) else {
            continue;
        };
        let Some(rel_type) = RelationType::try_from_str(&rel.relation_type) else {
            continue;
        };
        ontology.validate_relation(rel_type)?;

        let edge_id = deterministic_id(&format!(
            "edge:{}:{}:{}",
            src_id,
            rel_type.as_str(),
            dst_id
        ));
        let edge = Edge {
            id: edge_id.clone(),
            source_node_id: src_id.clone(),
            relation_type: rel_type,
            target_node_id: dst_id.clone(),
            confidence: rel.confidence,
            verification_status: verification,
            note: rel.note.clone(),
            metadata: serde_json::json!({ "pack_id": pack.pack_id }),
            created_at: now.clone(),
        };
        let persisted_id = storage.upsert_edge(&edge)?;
        storage.link_evidence(&KnowledgeEvidence {
            id: deterministic_id(&format!("ev:edge:{persisted_id}:{pack_source_id}")),
            target_kind: "edge".to_string(),
            target_id: persisted_id,
            source_id: pack_source_id.clone(),
            confidence: rel.confidence,
            created_at: now.clone(),
        })?;
        edges_imported += 1;
    }

    Ok(PackImportSummary {
        pack_id: pack.pack_id.clone(),
        title: pack.title.clone(),
        nodes_imported,
        aliases_imported,
        edges_imported,
        contextual_terms_imported,
        examples_imported,
    })
}

fn deterministic_id(seed: &str) -> String {
    Uuid::new_v5(&Uuid::NAMESPACE_URL, seed.as_bytes()).to_string()
}
