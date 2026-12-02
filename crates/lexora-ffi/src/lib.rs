use lexora_core::{
    BackupManifest, ConceptDetail, Document, EngineStats, GraphEdgeSummary, GraphNodeSummary,
    GraphSnapshot, IngestionReport, LexoraEngine, LexoraError, LibraryItem, LibraryQuery,
    PackImportSummary, RelatedConcept, SearchHistoryEntry, SearchHit, SearchOptions, Source,
    TranslationCandidate, UserPreference,
};
use std::path::PathBuf;
use std::sync::Mutex;

uniffi::setup_scaffolding!();

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum FfiLexoraError {
    #[error("Database error: {msg}")]
    Database { msg: String },
    #[error("Not found: {msg}")]
    NotFound { msg: String },
    #[error("Ingestion error: {msg}")]
    Ingestion { msg: String },
    #[error("Backup integrity error: {msg}")]
    BackupIntegrity { msg: String },
    #[error("Internal error: {msg}")]
    Internal { msg: String },
}

impl From<LexoraError> for FfiLexoraError {
    fn from(err: LexoraError) -> Self {
        match err {
            LexoraError::Database(e) => Self::Database { msg: e.to_string() },
            LexoraError::NotFound(msg) => Self::NotFound { msg },
            LexoraError::Ingestion(msg) => Self::Ingestion { msg },
            LexoraError::BackupIntegrity(msg) => Self::BackupIntegrity { msg },
            other => Self::Internal {
                msg: other.to_string(),
            },
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiTranslationCandidate {
    pub language: String,
    pub text: String,
    pub domain: String,
    pub situation: Option<String>,
    pub register: Option<String>,
    pub confidence: f64,
    pub note: Option<String>,
    pub verification_status: String,
    pub is_user_preferred: bool,
}

impl From<TranslationCandidate> for FfiTranslationCandidate {
    fn from(v: TranslationCandidate) -> Self {
        Self {
            language: v.language,
            text: v.text,
            domain: v.domain,
            situation: v.situation,
            register: v.register,
            confidence: v.confidence,
            note: v.note,
            verification_status: v.verification_status.as_str().to_string(),
            is_user_preferred: v.is_user_preferred,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiRelatedConcept {
    pub edge_id: String,
    pub node_id: String,
    pub canonical_name: String,
    pub primary_domain: String,
    pub node_type: String,
    pub relation_type: String,
    pub direction: String,
    pub confidence: f64,
    pub verification_status: String,
    pub note: Option<String>,
}

impl From<RelatedConcept> for FfiRelatedConcept {
    fn from(v: RelatedConcept) -> Self {
        Self {
            edge_id: v.edge_id,
            node_id: v.node_id,
            canonical_name: v.canonical_name,
            primary_domain: v.primary_domain,
            node_type: v.node_type.as_str().to_string(),
            relation_type: v.relation_type.as_str().to_string(),
            direction: v.direction,
            confidence: v.confidence,
            verification_status: v.verification_status.as_str().to_string(),
            note: v.note,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiSearchHit {
    pub node_id: String,
    pub canonical_name: String,
    pub acronym: Option<String>,
    pub node_type: String,
    pub primary_domain: String,
    pub secondary_domains: Vec<String>,
    pub summary: String,
    pub matched_text: String,
    pub match_reason: String,
    pub detected_query_language: String,
    pub score: f64,
    pub verification_status: String,
    pub preferred_translation: Option<String>,
    pub top_translations: Vec<FfiTranslationCandidate>,
    pub related_preview: Vec<FfiRelatedConcept>,
    pub source_count: u32,
    pub polysemy_count: u32,
}

impl From<SearchHit> for FfiSearchHit {
    fn from(v: SearchHit) -> Self {
        Self {
            node_id: v.node_id,
            canonical_name: v.canonical_name,
            acronym: v.acronym,
            node_type: v.node_type.as_str().to_string(),
            primary_domain: v.primary_domain,
            secondary_domains: v.secondary_domains,
            summary: v.summary,
            matched_text: v.matched_text,
            match_reason: v.match_reason,
            detected_query_language: v.detected_query_language,
            score: v.score,
            verification_status: v.verification_status.as_str().to_string(),
            preferred_translation: v.preferred_translation,
            top_translations: v.top_translations.into_iter().map(Into::into).collect(),
            related_preview: v.related_preview.into_iter().map(Into::into).collect(),
            source_count: v.source_count,
            polysemy_count: v.polysemy_count,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiSource {
    pub id: String,
    pub source_type: String,
    pub title: String,
    pub document_id: Option<String>,
    pub location: Option<String>,
    pub excerpt: Option<String>,
    pub translation: Option<String>,
    pub situation: Option<String>,
    pub verification_status: String,
}

impl From<Source> for FfiSource {
    fn from(v: Source) -> Self {
        Self {
            id: v.id,
            source_type: v.source_type.as_str().to_string(),
            title: v.title,
            document_id: v.document_id,
            location: v.location,
            excerpt: v.excerpt,
            translation: v.translation,
            situation: v.situation,
            verification_status: v.verification_status.as_str().to_string(),
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiUserPreference {
    pub id: String,
    pub node_id: String,
    pub language: String,
    pub preferred_text: String,
    pub domain: String,
    pub situation: String,
    pub note: Option<String>,
    pub updated_at: String,
}

impl From<UserPreference> for FfiUserPreference {
    fn from(v: UserPreference) -> Self {
        Self {
            id: v.id,
            node_id: v.node_id,
            language: v.language,
            preferred_text: v.preferred_text,
            domain: v.domain,
            situation: v.situation,
            note: v.note,
            updated_at: v.updated_at,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiConceptDetail {
    pub node_id: String,
    pub canonical_name: String,
    pub node_type: String,
    pub description: String,
    pub primary_domain: String,
    pub secondary_domains: Vec<String>,
    pub verification_status: String,
    pub translations: Vec<FfiTranslationCandidate>,
    pub user_preferences: Vec<FfiUserPreference>,
    pub broader_concepts: Vec<FfiRelatedConcept>,
    pub narrower_concepts: Vec<FfiRelatedConcept>,
    pub related_concepts: Vec<FfiRelatedConcept>,
    pub total_relation_count: u32,
    pub relations_expanded: bool,
    pub sources: Vec<FfiSource>,
}

impl From<ConceptDetail> for FfiConceptDetail {
    fn from(v: ConceptDetail) -> Self {
        Self {
            node_id: v.node.id,
            canonical_name: v.node.canonical_name,
            node_type: v.node.node_type.as_str().to_string(),
            description: v.node.description,
            primary_domain: v.node.primary_domain,
            secondary_domains: v.node.secondary_domains,
            verification_status: v.node.verification_status.as_str().to_string(),
            translations: v.translations.into_iter().map(Into::into).collect(),
            user_preferences: v.user_preferences.into_iter().map(Into::into).collect(),
            broader_concepts: v.broader_concepts.into_iter().map(Into::into).collect(),
            narrower_concepts: v.narrower_concepts.into_iter().map(Into::into).collect(),
            related_concepts: v.related_concepts.into_iter().map(Into::into).collect(),
            total_relation_count: v.total_relation_count as u32,
            relations_expanded: v.relations_expanded,
            sources: v.sources.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiDocument {
    pub id: String,
    pub title: String,
    pub file_name: String,
    pub mime_type: String,
    pub page_count: u32,
    pub status: String,
    pub error_message: Option<String>,
    pub extracted_term_count: u32,
    pub created_at: String,
}

impl From<Document> for FfiDocument {
    fn from(v: Document) -> Self {
        Self {
            id: v.id,
            title: v.title,
            file_name: v.file_name,
            mime_type: v.mime_type,
            page_count: v.page_count,
            status: v.status,
            error_message: v.error_message,
            extracted_term_count: v.extracted_term_count,
            created_at: v.created_at,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiIngestionReport {
    pub document: FfiDocument,
    pub extracted_terms: u32,
    pub new_nodes_created: u32,
    pub existing_nodes_linked: u32,
    pub new_edges_created: u32,
    pub top_discovered_terms: Vec<String>,
    pub skipped_duplicate_document: bool,
}

impl From<IngestionReport> for FfiIngestionReport {
    fn from(v: IngestionReport) -> Self {
        Self {
            document: v.document.into(),
            extracted_terms: v.extracted_terms as u32,
            new_nodes_created: v.new_nodes_created as u32,
            existing_nodes_linked: v.existing_nodes_linked as u32,
            new_edges_created: v.new_edges_created as u32,
            top_discovered_terms: v.top_discovered_terms,
            skipped_duplicate_document: v.skipped_duplicate_document,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiLibraryItem {
    pub node_id: String,
    pub canonical_name: String,
    pub acronym: Option<String>,
    pub node_type: String,
    pub primary_domain: String,
    pub verification_status: String,
    pub preferred_translation: Option<String>,
    pub top_translation: Option<String>,
    pub source_count: u32,
    pub updated_at: String,
}

impl From<LibraryItem> for FfiLibraryItem {
    fn from(v: LibraryItem) -> Self {
        Self {
            node_id: v.node_id,
            canonical_name: v.canonical_name,
            acronym: v.acronym,
            node_type: v.node_type.as_str().to_string(),
            primary_domain: v.primary_domain,
            verification_status: v.verification_status.as_str().to_string(),
            preferred_translation: v.preferred_translation,
            top_translation: v.top_translation,
            source_count: v.source_count,
            updated_at: v.updated_at,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiSearchHistory {
    pub id: String,
    pub query: String,
    pub detected_language: String,
    pub result_count: u32,
    pub searched_at: String,
}

impl From<SearchHistoryEntry> for FfiSearchHistory {
    fn from(v: SearchHistoryEntry) -> Self {
        Self {
            id: v.id,
            query: v.query,
            detected_language: v.detected_language,
            result_count: v.result_count,
            searched_at: v.searched_at,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiBackupManifest {
    pub format_version: String,
    pub schema_version: i64,
    pub exported_at: String,
    pub sha256: String,
    pub node_count: u32,
    pub edge_count: u32,
    pub document_count: u32,
    pub preference_count: u32,
}

impl From<BackupManifest> for FfiBackupManifest {
    fn from(v: BackupManifest) -> Self {
        Self {
            format_version: v.format_version,
            schema_version: v.schema_version,
            exported_at: v.exported_at,
            sha256: v.sha256,
            node_count: v.counts.nodes as u32,
            edge_count: v.counts.edges as u32,
            document_count: v.counts.documents as u32,
            preference_count: v.counts.user_preferences as u32,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiEngineStats {
    pub nodes: u32,
    pub aliases: u32,
    pub edges: u32,
    pub documents: u32,
    pub sources: u32,
    pub user_preferences: u32,
    pub integrity_ok: bool,
}

impl From<EngineStats> for FfiEngineStats {
    fn from(v: EngineStats) -> Self {
        Self {
            nodes: v.nodes as u32,
            aliases: v.aliases as u32,
            edges: v.edges as u32,
            documents: v.documents as u32,
            sources: v.sources as u32,
            user_preferences: v.user_preferences as u32,
            integrity_ok: v.integrity_ok,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiDeleteDocumentResult {
    pub pruned_nodes: u32,
    pub pruned_edges: u32,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiPackImportSummary {
    pub pack_id: String,
    pub title: String,
    pub nodes_imported: u32,
    pub aliases_imported: u32,
    pub edges_imported: u32,
    pub contextual_terms_imported: u32,
    pub examples_imported: u32,
}

impl From<PackImportSummary> for FfiPackImportSummary {
    fn from(v: PackImportSummary) -> Self {
        Self {
            pack_id: v.pack_id,
            title: v.title,
            nodes_imported: v.nodes_imported as u32,
            aliases_imported: v.aliases_imported as u32,
            edges_imported: v.edges_imported as u32,
            contextual_terms_imported: v.contextual_terms_imported as u32,
            examples_imported: v.examples_imported as u32,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiGraphNode {
    pub node_id: String,
    pub canonical_name: String,
    pub acronym: Option<String>,
    pub node_type: String,
    pub primary_domain: String,
    pub verification_status: String,
    pub degree: u32,
}

impl From<GraphNodeSummary> for FfiGraphNode {
    fn from(v: GraphNodeSummary) -> Self {
        Self {
            node_id: v.node_id,
            canonical_name: v.canonical_name,
            acronym: v.acronym,
            node_type: v.node_type.as_str().to_string(),
            primary_domain: v.primary_domain,
            verification_status: v.verification_status.as_str().to_string(),
            degree: v.degree as u32,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiGraphEdge {
    pub edge_id: String,
    pub source_id: String,
    pub target_id: String,
    pub relation_type: String,
    pub confidence: f64,
    pub verification_status: String,
    pub note: Option<String>,
}

impl From<GraphEdgeSummary> for FfiGraphEdge {
    fn from(v: GraphEdgeSummary) -> Self {
        Self {
            edge_id: v.edge_id,
            source_id: v.source_id,
            target_id: v.target_id,
            relation_type: v.relation_type.as_str().to_string(),
            confidence: v.confidence,
            verification_status: v.verification_status.as_str().to_string(),
            note: v.note,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiGraphSnapshot {
    pub nodes: Vec<FfiGraphNode>,
    pub edges: Vec<FfiGraphEdge>,
}

impl From<GraphSnapshot> for FfiGraphSnapshot {
    fn from(v: GraphSnapshot) -> Self {
        Self {
            nodes: v.nodes.into_iter().map(Into::into).collect(),
            edges: v.edges.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiTraversalNode {
    pub hop: u32,
    pub concept: FfiRelatedConcept,
}

/// Thread-safe UniFFI facade exposed to SwiftUI (iOS/iPadOS/macOS) and Kotlin Compose (Android).
#[derive(uniffi::Object)]
pub struct LexoraCore {
    inner: Mutex<LexoraEngine>,
}

#[uniffi::export]
impl LexoraCore {
    #[uniffi::constructor]
    pub fn open(db_path: String) -> Result<Self, FfiLexoraError> {
        let engine = LexoraEngine::open(&PathBuf::from(db_path))?;
        Ok(Self {
            inner: Mutex::new(engine),
        })
    }

    pub fn load_default_packs(&self) -> Result<u32, FfiLexoraError> {
        let guard = self.lock()?;
        let summaries = guard.load_default_packs()?;
        let total: usize = summaries.iter().map(|s| s.nodes_imported).sum();
        Ok(total as u32)
    }

    pub fn import_pack_file(
        &self,
        file_path: String,
    ) -> Result<FfiPackImportSummary, FfiLexoraError> {
        let guard = self.lock()?;
        Ok(guard.import_pack_file(&PathBuf::from(file_path))?.into())
    }

    pub fn import_pack_json(&self, json: String) -> Result<FfiPackImportSummary, FfiLexoraError> {
        let guard = self.lock()?;
        Ok(guard.import_pack_json(&json)?.into())
    }

    pub fn search(
        &self,
        query: String,
        domain_filter: Option<String>,
        context_filter: Option<String>,
        limit: u32,
    ) -> Result<Vec<FfiSearchHit>, FfiLexoraError> {
        let guard = self.lock()?;
        let hits = guard.search(
            &query,
            &SearchOptions {
                domain_filter,
                context_filter,
                language_filter: None,
                limit: limit.max(1) as usize,
                record_history: true,
            },
        )?;
        Ok(hits.into_iter().map(Into::into).collect())
    }

    pub fn get_concept_detail(
        &self,
        node_id: String,
        expand_relations: bool,
    ) -> Result<FfiConceptDetail, FfiLexoraError> {
        let guard = self.lock()?;
        let detail = guard.get_concept_detail(&node_id, expand_relations)?;
        Ok(detail.into())
    }

    pub fn get_graph_snapshot(
        &self,
        domain: Option<String>,
        limit: u32,
    ) -> Result<FfiGraphSnapshot, FfiLexoraError> {
        let guard = self.lock()?;
        let snapshot = guard.get_graph_snapshot(domain.as_deref(), limit.max(1) as usize)?;
        Ok(snapshot.into())
    }

    pub fn traverse_graph(
        &self,
        start_node_id: String,
        max_depth: u32,
        max_nodes: u32,
    ) -> Result<Vec<FfiTraversalNode>, FfiLexoraError> {
        let guard = self.lock()?;
        let items = guard.traverse_graph(
            &start_node_id,
            max_depth.clamp(1, 3) as usize,
            max_nodes.clamp(1, 32) as usize,
        )?;
        Ok(items
            .into_iter()
            .map(|(hop, c)| FfiTraversalNode {
                hop: hop as u32,
                concept: c.into(),
            })
            .collect())
    }

    pub fn set_preferred_translation(
        &self,
        node_id: String,
        language: String,
        preferred_text: String,
        domain: Option<String>,
        situation: Option<String>,
        note: Option<String>,
    ) -> Result<FfiUserPreference, FfiLexoraError> {
        let guard = self.lock()?;
        let pref = guard.set_preferred_translation(
            &node_id,
            &language,
            &preferred_text,
            domain.as_deref(),
            situation.as_deref(),
            note.as_deref(),
        )?;
        Ok(pref.into())
    }

    pub fn ingest_file(
        &self,
        file_path: String,
        title: Option<String>,
    ) -> Result<FfiIngestionReport, FfiLexoraError> {
        let guard = self.lock()?;
        let report = guard.ingest_file(&PathBuf::from(file_path), title.as_deref())?;
        Ok(report.into())
    }

    pub fn list_documents(&self) -> Result<Vec<FfiDocument>, FfiLexoraError> {
        let guard = self.lock()?;
        Ok(guard.list_documents()?.into_iter().map(Into::into).collect())
    }

    pub fn delete_document(
        &self,
        document_id: String,
    ) -> Result<FfiDeleteDocumentResult, FfiLexoraError> {
        let mut guard = self.lock()?;
        let (pruned_nodes, pruned_edges) = guard.delete_document(&document_id)?;
        Ok(FfiDeleteDocumentResult {
            pruned_nodes: pruned_nodes as u32,
            pruned_edges: pruned_edges as u32,
        })
    }

    pub fn query_library(
        &self,
        domain: Option<String>,
        only_preferred: bool,
        only_document_extracted: bool,
        limit: u32,
    ) -> Result<Vec<FfiLibraryItem>, FfiLexoraError> {
        let guard = self.lock()?;
        let items = guard.query_library(&LibraryQuery {
            domain,
            only_preferred,
            only_document_extracted,
            limit: limit.max(1) as usize,
        })?;
        Ok(items.into_iter().map(Into::into).collect())
    }

    pub fn recent_searches(&self, limit: u32) -> Result<Vec<FfiSearchHistory>, FfiLexoraError> {
        let guard = self.lock()?;
        Ok(guard
            .recent_searches(limit.max(1) as usize)?
            .into_iter()
            .map(Into::into)
            .collect())
    }

    pub fn export_backup(&self, output_path: String) -> Result<FfiBackupManifest, FfiLexoraError> {
        let guard = self.lock()?;
        Ok(guard.export_backup(&PathBuf::from(output_path))?.into())
    }

    pub fn verify_backup(&self, input_path: String) -> Result<FfiBackupManifest, FfiLexoraError> {
        let guard = self.lock()?;
        Ok(guard.verify_backup(&PathBuf::from(input_path))?.into())
    }

    pub fn restore_backup(&self, input_path: String) -> Result<FfiBackupManifest, FfiLexoraError> {
        let mut guard = self.lock()?;
        Ok(guard.restore_backup(&PathBuf::from(input_path))?.into())
    }

    pub fn stats(&self) -> Result<FfiEngineStats, FfiLexoraError> {
        let guard = self.lock()?;
        Ok(guard.stats()?.into())
    }
}

impl LexoraCore {
    fn lock(&self) -> Result<std::sync::MutexGuard<'_, LexoraEngine>, FfiLexoraError> {
        self.inner.lock().map_err(|e| FfiLexoraError::Internal {
            msg: format!("engine mutex poisoned: {e}"),
        })
    }
}
