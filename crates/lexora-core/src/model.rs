use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Ontology-defined node types (PRD §9.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NodeType {
    Concept,
    Technology,
    Term,
    Acronym,
    Entity,
    Organization,
    Product,
    Event,
    Phrase,
    Process,
    Method,
    Component,
}

impl NodeType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Concept => "CONCEPT",
            Self::Technology => "TECHNOLOGY",
            Self::Term => "TERM",
            Self::Acronym => "ACRONYM",
            Self::Entity => "ENTITY",
            Self::Organization => "ORGANIZATION",
            Self::Product => "PRODUCT",
            Self::Event => "EVENT",
            Self::Phrase => "PHRASE",
            Self::Process => "PROCESS",
            Self::Method => "METHOD",
            Self::Component => "COMPONENT",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s.trim().to_ascii_uppercase().as_str() {
            "CONCEPT" => Self::Concept,
            "TECHNOLOGY" => Self::Technology,
            "TERM" => Self::Term,
            "ACRONYM" => Self::Acronym,
            "ENTITY" => Self::Entity,
            "ORGANIZATION" => Self::Organization,
            "PRODUCT" => Self::Product,
            "EVENT" => Self::Event,
            "PHRASE" => Self::Phrase,
            "PROCESS" => Self::Process,
            "METHOD" => Self::Method,
            "COMPONENT" => Self::Component,
            _ => Self::Concept,
        }
    }
}

/// Alias categories linking lexical expressions to a canonical concept Node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AliasType {
    Canonical,
    Acronym,
    Synonym,
    Translation,
    Abbreviation,
    Variant,
}

impl AliasType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Canonical => "CANONICAL",
            Self::Acronym => "ACRONYM",
            Self::Synonym => "SYNONYM",
            Self::Translation => "TRANSLATION",
            Self::Abbreviation => "ABBREVIATION",
            Self::Variant => "VARIANT",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s.trim().to_ascii_uppercase().as_str() {
            "CANONICAL" => Self::Canonical,
            "ACRONYM" => Self::Acronym,
            "SYNONYM" => Self::Synonym,
            "TRANSLATION" => Self::Translation,
            "ABBREVIATION" => Self::Abbreviation,
            "VARIANT" => Self::Variant,
            _ => Self::Variant,
        }
    }
}

/// Ontology-defined relation types (PRD §7.3 FR-03).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RelationType {
    IsA,
    PartOf,
    RelatedTo,
    DependsOn,
    UsedFor,
    AbbreviationOf,
    TranslatedAs,
    ContrastsWith,
    AppliesIn,
    Causes,
}

impl RelationType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::IsA => "IS_A",
            Self::PartOf => "PART_OF",
            Self::RelatedTo => "RELATED_TO",
            Self::DependsOn => "DEPENDS_ON",
            Self::UsedFor => "USED_FOR",
            Self::AbbreviationOf => "ABBREVIATION_OF",
            Self::TranslatedAs => "TRANSLATED_AS",
            Self::ContrastsWith => "CONTRASTS_WITH",
            Self::AppliesIn => "APPLIES_IN",
            Self::Causes => "CAUSES",
        }
    }

    pub fn try_from_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "IS_A" => Some(Self::IsA),
            "PART_OF" => Some(Self::PartOf),
            "RELATED_TO" => Some(Self::RelatedTo),
            "DEPENDS_ON" => Some(Self::DependsOn),
            "USED_FOR" => Some(Self::UsedFor),
            "ABBREVIATION_OF" => Some(Self::AbbreviationOf),
            "TRANSLATED_AS" => Some(Self::TranslatedAs),
            "CONTRASTS_WITH" => Some(Self::ContrastsWith),
            "APPLIES_IN" => Some(Self::AppliesIn),
            "CAUSES" => Some(Self::Causes),
            _ => None,
        }
    }

    pub fn is_symmetric(&self) -> bool {
        matches!(
            self,
            Self::RelatedTo | Self::TranslatedAs | Self::ContrastsWith
        )
    }

    pub fn default_priority(&self) -> u8 {
        match self {
            Self::AbbreviationOf => 100,
            Self::IsA => 90,
            Self::PartOf => 85,
            Self::ContrastsWith => 82,
            Self::UsedFor => 78,
            Self::DependsOn => 75,
            Self::Causes => 72,
            Self::TranslatedAs => 70,
            Self::RelatedTo => 60,
            Self::AppliesIn => 50,
        }
    }
}

/// Source provenance categories (PRD §7.7 FR-07).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SourceType {
    OfficialDocument,
    UserDocument,
    Dictionary,
    Glossary,
    AcademicPublication,
    AiGenerated,
    UserPreference,
    LocalKnowledgePack,
}

impl SourceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::OfficialDocument => "OfficialDocument",
            Self::UserDocument => "UserDocument",
            Self::Dictionary => "Dictionary",
            Self::Glossary => "Glossary",
            Self::AcademicPublication => "AcademicPublication",
            Self::AiGenerated => "AiGenerated",
            Self::UserPreference => "UserPreference",
            Self::LocalKnowledgePack => "LocalKnowledgePack",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s.trim() {
            "OfficialDocument" => Self::OfficialDocument,
            "UserDocument" => Self::UserDocument,
            "Dictionary" => Self::Dictionary,
            "Glossary" => Self::Glossary,
            "AcademicPublication" => Self::AcademicPublication,
            "AiGenerated" => Self::AiGenerated,
            "UserPreference" => Self::UserPreference,
            "LocalKnowledgePack" => Self::LocalKnowledgePack,
            _ => Self::UserDocument,
        }
    }
}

/// Information trustworthiness tier (PRD §7.7 FR-07).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VerificationStatus {
    Verified,
    SourceDerived,
    Inferred,
    UserPreferred,
    Unverified,
}

impl VerificationStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Verified => "Verified",
            Self::SourceDerived => "SourceDerived",
            Self::Inferred => "Inferred",
            Self::UserPreferred => "UserPreferred",
            Self::Unverified => "Unverified",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s.trim() {
            "Verified" => Self::Verified,
            "SourceDerived" => Self::SourceDerived,
            "Inferred" => Self::Inferred,
            "UserPreferred" => Self::UserPreferred,
            "Unverified" => Self::Unverified,
            _ => Self::Unverified,
        }
    }

    pub fn reliability_score(&self) -> f64 {
        match self {
            Self::Verified => 1.0,
            Self::UserPreferred => 0.95,
            Self::SourceDerived => 0.80,
            Self::Inferred => 0.55,
            Self::Unverified => 0.35,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub canonical_name: String,
    pub normalized_name: String,
    pub node_type: NodeType,
    pub description: String,
    pub primary_domain: String,
    pub secondary_domains: Vec<String>,
    pub verification_status: VerificationStatus,
    pub metadata: serde_json::Value,
    pub pack_key: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alias {
    pub id: String,
    pub node_id: String,
    pub text: String,
    pub normalized_text: String,
    pub language: String,
    pub alias_type: AliasType,
    pub confidence: f64,
    pub note: Option<String>,
    pub verification_status: VerificationStatus,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    pub id: String,
    pub source_node_id: String,
    pub relation_type: RelationType,
    pub target_node_id: String,
    pub confidence: f64,
    pub verification_status: VerificationStatus,
    pub note: Option<String>,
    pub metadata: serde_json::Value,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Context {
    pub id: String,
    pub domain: String,
    pub situation: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextualTerm {
    pub id: String,
    pub node_id: String,
    pub context_id: String,
    pub domain: String,
    pub situation: String,
    pub language: String,
    pub expression: String,
    pub register: Option<String>,
    pub confidence: f64,
    pub note: Option<String>,
    pub verification_status: VerificationStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: String,
    pub title: String,
    pub file_name: String,
    pub file_hash: String,
    pub mime_type: String,
    pub page_count: u32,
    pub status: String,
    pub error_message: Option<String>,
    pub extracted_term_count: u32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestionJob {
    pub id: String,
    pub document_id: String,
    pub status: String,
    pub current_page: u32,
    pub total_pages: u32,
    pub processed_chunks: u32,
    pub error_message: Option<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Source {
    pub id: String,
    pub source_type: SourceType,
    pub title: String,
    pub document_id: Option<String>,
    pub location: Option<String>,
    pub excerpt: Option<String>,
    pub translation: Option<String>,
    pub situation: Option<String>,
    pub verification_status: VerificationStatus,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeEvidence {
    pub id: String,
    pub target_kind: String, // "node" | "edge"
    pub target_id: String,
    pub source_id: String,
    pub confidence: f64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPreference {
    pub id: String,
    pub node_id: String,
    pub language: String,
    pub preferred_text: String,
    pub domain: String,
    pub situation: String,
    pub note: Option<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHistoryEntry {
    pub id: String,
    pub query: String,
    pub detected_language: String,
    pub domain_filter: Option<String>,
    pub result_count: u32,
    pub searched_at: String,
}

// ---------------------------------------------------------------------------
// Read Models / View DTOs (Lookup Card, Concept Detail, Library, Reports)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchOptions {
    pub domain_filter: Option<String>,
    pub context_filter: Option<String>,
    pub language_filter: Option<String>,
    pub limit: usize,
    pub record_history: bool,
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            domain_filter: None,
            context_filter: None,
            language_filter: None,
            limit: 20,
            record_history: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationCandidate {
    pub language: String,
    pub text: String,
    pub domain: String,
    pub situation: Option<String>,
    pub register: Option<String>,
    pub confidence: f64,
    pub note: Option<String>,
    pub verification_status: VerificationStatus,
    pub is_user_preferred: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelatedConcept {
    pub edge_id: String,
    pub node_id: String,
    pub canonical_name: String,
    pub primary_domain: String,
    pub node_type: NodeType,
    pub relation_type: RelationType,
    pub direction: String, // "outgoing" | "incoming" | "symmetric"
    pub confidence: f64,
    pub verification_status: VerificationStatus,
    pub note: Option<String>,
}

/// Compact search result card matching PRD §8.2 information density.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub node_id: String,
    pub canonical_name: String,
    pub acronym: Option<String>,
    pub node_type: NodeType,
    pub primary_domain: String,
    pub secondary_domains: Vec<String>,
    pub summary: String,
    pub matched_text: String,
    pub match_reason: String,
    pub detected_query_language: String,
    pub score: f64,
    pub verification_status: VerificationStatus,
    pub preferred_translation: Option<String>,
    pub top_translations: Vec<TranslationCandidate>,
    pub related_preview: Vec<RelatedConcept>,
    pub source_count: u32,
    pub polysemy_count: u32,
}

/// Complete Concept Detail view (PRD §6.1 & §7.3).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConceptDetail {
    pub node: Node,
    pub aliases_by_language: BTreeMap<String, Vec<Alias>>,
    pub translations: Vec<TranslationCandidate>,
    pub user_preferences: Vec<UserPreference>,
    pub broader_concepts: Vec<RelatedConcept>,
    pub narrower_concepts: Vec<RelatedConcept>,
    pub related_concepts: Vec<RelatedConcept>,
    pub total_relation_count: usize,
    pub relations_expanded: bool,
    pub sources: Vec<Source>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryQuery {
    pub domain: Option<String>,
    pub only_preferred: bool,
    pub only_document_extracted: bool,
    pub limit: usize,
}

impl Default for LibraryQuery {
    fn default() -> Self {
        Self {
            domain: None,
            only_preferred: false,
            only_document_extracted: false,
            limit: 50,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryItem {
    pub node_id: String,
    pub canonical_name: String,
    pub acronym: Option<String>,
    pub node_type: NodeType,
    pub primary_domain: String,
    pub verification_status: VerificationStatus,
    pub preferred_translation: Option<String>,
    pub top_translation: Option<String>,
    pub source_count: u32,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestionReport {
    pub document: Document,
    pub extracted_terms: usize,
    pub new_nodes_created: usize,
    pub existing_nodes_linked: usize,
    pub new_edges_created: usize,
    pub sources_recorded: usize,
    pub top_discovered_terms: Vec<String>,
    pub skipped_duplicate_document: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineStats {
    pub nodes: usize,
    pub aliases: usize,
    pub edges: usize,
    pub contextual_terms: usize,
    pub documents: usize,
    pub sources: usize,
    pub user_preferences: usize,
    pub search_history: usize,
    pub domains: BTreeMap<String, usize>,
    pub integrity_ok: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNodeSummary {
    pub node_id: String,
    pub canonical_name: String,
    pub acronym: Option<String>,
    pub node_type: NodeType,
    pub primary_domain: String,
    pub verification_status: VerificationStatus,
    pub degree: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphEdgeSummary {
    pub edge_id: String,
    pub source_id: String,
    pub target_id: String,
    pub relation_type: RelationType,
    pub confidence: f64,
    pub verification_status: VerificationStatus,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphSnapshot {
    pub nodes: Vec<GraphNodeSummary>,
    pub edges: Vec<GraphEdgeSummary>,
}

