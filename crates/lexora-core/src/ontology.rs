use crate::error::{LexoraError, Result};
use crate::model::{NodeType, RelationType};
use crate::normalize::{looks_like_acronym, normalize_text};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;

pub const DEFAULT_ONTOLOGY_JSON: &str =
    include_str!("../../../data/ontology/default_ontology.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeTypeSpec {
    pub id: String,
    pub label_ko: String,
    pub label_en: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainSpec {
    pub id: String,
    pub label_ko: String,
    pub keywords: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationSpec {
    pub id: String,
    pub label_ko: String,
    pub label_en: String,
    pub symmetric: bool,
    pub inverse_label_ko: String,
    pub priority: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OntologySchema {
    pub schema_version: String,
    pub name: String,
    pub description: String,
    pub node_types: Vec<NodeTypeSpec>,
    pub domains: Vec<DomainSpec>,
    pub context_types: Vec<String>,
    pub relations: Vec<RelationSpec>,
}

/// Runtime Ontology Engine enforcing allowed relations, priorities,
/// and offline domain / node-type classification.
#[derive(Debug, Clone)]
pub struct Ontology {
    schema: OntologySchema,
    allowed_relations: HashMap<RelationType, RelationSpec>,
    known_domains: HashSet<String>,
}

impl Ontology {
    pub fn load_default() -> Result<Self> {
        Self::from_json(DEFAULT_ONTOLOGY_JSON)
    }

    pub fn from_file(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)?;
        Self::from_json(&raw)
    }

    pub fn from_json(json: &str) -> Result<Self> {
        let schema: OntologySchema = serde_json::from_str(json)?;
        let mut allowed_relations = HashMap::new();
        for spec in &schema.relations {
            let rel = RelationType::try_from_str(&spec.id).ok_or_else(|| {
                LexoraError::Ontology(format!("unknown relation type in ontology: {}", spec.id))
            })?;
            allowed_relations.insert(rel, spec.clone());
        }
        let known_domains = schema.domains.iter().map(|d| d.id.clone()).collect();
        Ok(Self {
            schema,
            allowed_relations,
            known_domains,
        })
    }

    pub fn schema(&self) -> &OntologySchema {
        &self.schema
    }

    pub fn validate_relation(&self, rel: RelationType) -> Result<&RelationSpec> {
        self.allowed_relations
            .get(&rel)
            .ok_or_else(|| LexoraError::Ontology(format!("disallowed relation: {}", rel.as_str())))
    }

    pub fn relation_priority(&self, rel: RelationType) -> u8 {
        self.allowed_relations
            .get(&rel)
            .map(|r| r.priority)
            .unwrap_or_else(|| rel.default_priority())
    }

    pub fn is_known_domain(&self, domain: &str) -> bool {
        self.known_domains.contains(domain)
    }

    /// Classifies the best-matching domain from term + surrounding context using
    /// ontology keyword lexicons (100% offline, deterministic).
    pub fn classify_domain(&self, text: &str, surrounding_context: &str) -> String {
        let combined = format!(
            "{} {}",
            normalize_text(text),
            normalize_text(surrounding_context)
        );
        let mut best_domain = "General".to_string();
        let mut best_score = 0usize;

        for spec in &self.schema.domains {
            if spec.id == "General" {
                continue;
            }
            let mut score = 0usize;
            for kw in &spec.keywords {
                let nkw = normalize_text(kw);
                if nkw.is_empty() {
                    continue;
                }
                if combined.contains(&nkw) {
                    // Multi-word domain keywords receive higher specificity weight
                    score += if nkw.contains(' ') { 3 } else { 1 };
                }
            }
            if score > best_score {
                best_score = score;
                best_domain = spec.id.clone();
            }
        }

        best_domain
    }

    /// Infers an ontology `NodeType` from term surface form and surrounding definition cues.
    pub fn classify_node_type(&self, term: &str, definition: &str) -> NodeType {
        let trimmed = term.trim();
        if looks_like_acronym(trimmed) {
            return NodeType::Acronym;
        }
        let lower_term = trimmed.to_ascii_lowercase();
        let lower_def = definition.to_ascii_lowercase();

        if lower_term.ends_with("union")
            || lower_term.ends_with("organization")
            || lower_term.ends_with("institute")
            || lower_term.ends_with("association")
            || lower_term.ends_with("committee")
            || trimmed.ends_with("연합")
            || trimmed.ends_with("기구")
            || trimmed.ends_with("협회")
        {
            return NodeType::Organization;
        }
        if lower_term.ends_with("switch")
            || lower_term.ends_with("router")
            || lower_term.ends_with("controller")
            || lower_term.ends_with("module")
            || lower_term.ends_with("engine")
            || lower_term.ends_with("chip")
            || trimmed.ends_with("스위치")
            || trimmed.ends_with("라우터")
        {
            return NodeType::Component;
        }
        if lower_term.ends_with("protocol")
            || lower_term.ends_with("architecture")
            || lower_term.ends_with("network")
            || lower_term.ends_with("model")
            || lower_term.ends_with("access")
            || lower_def.contains("protocol")
            || lower_def.contains("technology")
            || lower_def.contains("architecture")
            || definition.contains("기술")
            || definition.contains("아키텍처")
        {
            return NodeType::Technology;
        }
        if lower_term.ends_with("algorithm")
            || lower_term.ends_with("method")
            || lower_term.ends_with("hashing")
            || lower_term.ends_with("balancing")
            || lower_def.contains("algorithm")
            || lower_def.contains("technique")
            || definition.contains("기법")
            || definition.contains("방식")
        {
            return NodeType::Method;
        }
        if lower_term.ends_with("training")
            || lower_term.ends_with("deployment")
            || lower_term.ends_with("recalculation")
            || lower_term.ends_with("distribution")
            || lower_def.contains("process")
            || definition.contains("과정")
        {
            return NodeType::Process;
        }
        if trimmed.split_whitespace().count() >= 3 {
            return NodeType::Concept;
        }
        NodeType::Term
    }
}
