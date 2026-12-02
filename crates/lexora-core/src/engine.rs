use crate::backup::{
    export_backup_json, export_sqlite_snapshot, restore_backup_json, verify_backup_json,
    BackupManifest,
};
use crate::error::Result;
use crate::graph::{build_concept_detail, build_graph_snapshot, traverse_neighborhood};
use crate::ingest::{ingest_document_file, KnowledgeEnricher, NoopEnricher};
use crate::model::*;
use crate::ontology::Ontology;
use crate::pack::{builtin_packs, import_pack, load_pack_from_file, KnowledgePack, PackImportSummary};
use crate::preference::{clear_preferred_translation, set_preferred_translation};
use crate::search::search as run_search;
use crate::storage::Storage;
use std::path::Path;

/// High-level facade for the LEXORA Local-first Interpreter Knowledge Engine.
pub struct LexoraEngine {
    storage: Storage,
    ontology: Ontology,
    enricher: Box<dyn KnowledgeEnricher>,
}

impl LexoraEngine {
    pub fn open(db_path: &Path) -> Result<Self> {
        let storage = Storage::open(db_path)?;
        let ontology = Ontology::load_default()?;
        Ok(Self {
            storage,
            ontology,
            enricher: Box::new(NoopEnricher),
        })
    }

    pub fn open_in_memory() -> Result<Self> {
        let storage = Storage::open_in_memory()?;
        let ontology = Ontology::load_default()?;
        Ok(Self {
            storage,
            ontology,
            enricher: Box::new(NoopEnricher),
        })
    }

    /// Attaches an optional custom enricher (e.g., future opt-in local SLM or API enricher).
    pub fn with_enricher(mut self, enricher: Box<dyn KnowledgeEnricher>) -> Self {
        self.enricher = enricher;
        self
    }

    pub fn ontology(&self) -> &Ontology {
        &self.ontology
    }

    pub fn storage(&self) -> &Storage {
        &self.storage
    }

    // -----------------------------------------------------------------------
    // Knowledge Packs
    // -----------------------------------------------------------------------

    /// Idempotently loads all built-in Knowledge Packs (IT/Networking/AI, Medical, Legal).
    pub fn load_default_packs(&self) -> Result<Vec<PackImportSummary>> {
        let packs = builtin_packs()?;
        let mut summaries = Vec::with_capacity(packs.len());
        for pack in &packs {
            summaries.push(import_pack(&self.storage, &self.ontology, pack)?);
        }
        Ok(summaries)
    }

    pub fn import_pack(&self, pack: &KnowledgePack) -> Result<PackImportSummary> {
        import_pack(&self.storage, &self.ontology, pack)
    }

    pub fn import_pack_file(&self, path: &Path) -> Result<PackImportSummary> {
        let pack = load_pack_from_file(path)?;
        self.import_pack(&pack)
    }

    pub fn import_pack_json(&self, json: &str) -> Result<PackImportSummary> {
        let pack: KnowledgePack = serde_json::from_str(json)?;
        self.import_pack(&pack)
    }

    // -----------------------------------------------------------------------
    // Universal Lookup & Graph Exploration (FR-01, FR-02, FR-03)
    // -----------------------------------------------------------------------

    pub fn search(&self, query: &str, options: &SearchOptions) -> Result<Vec<SearchHit>> {
        run_search(&self.storage, &self.ontology, query, options)
    }

    pub fn get_concept_detail(
        &self,
        node_id: &str,
        expand_relations: bool,
    ) -> Result<ConceptDetail> {
        build_concept_detail(&self.storage, &self.ontology, node_id, expand_relations)
    }

    /// Resolves either an exact node ID or the top search hit for a name/acronym, then opens Concept Detail.
    pub fn resolve_and_get_concept(
        &self,
        id_or_query: &str,
        expand_relations: bool,
    ) -> Result<ConceptDetail> {
        if self.storage.get_node(id_or_query)?.is_some() {
            return self.get_concept_detail(id_or_query, expand_relations);
        }
        let hits = self.search(
            id_or_query,
            &SearchOptions {
                limit: 1,
                record_history: false,
                ..Default::default()
            },
        )?;
        let top = hits.into_iter().next().ok_or_else(|| {
            crate::error::LexoraError::NotFound(format!("no concept matching '{id_or_query}'"))
        })?;
        self.get_concept_detail(&top.node_id, expand_relations)
    }

    pub fn traverse_graph(
        &self,
        start_node_id: &str,
        max_depth: usize,
        max_nodes: usize,
    ) -> Result<Vec<(usize, RelatedConcept)>> {
        traverse_neighborhood(
            &self.storage,
            &self.ontology,
            start_node_id,
            max_depth,
            max_nodes,
        )
    }

    pub fn get_graph_snapshot(
        &self,
        domain_filter: Option<&str>,
        limit: usize,
    ) -> Result<GraphSnapshot> {
        build_graph_snapshot(&self.storage, domain_filter, limit)
    }

    pub fn recent_searches(&self, limit: usize) -> Result<Vec<SearchHistoryEntry>> {
        self.storage.recent_searches(limit)
    }

    // -----------------------------------------------------------------------
    // Interpreter Preferences (FR-06)
    // -----------------------------------------------------------------------

    pub fn set_preferred_translation(
        &self,
        node_id: &str,
        language: &str,
        preferred_text: &str,
        domain: Option<&str>,
        situation: Option<&str>,
        note: Option<&str>,
    ) -> Result<UserPreference> {
        set_preferred_translation(
            &self.storage,
            node_id,
            language,
            preferred_text,
            domain,
            situation,
            note,
        )
    }

    pub fn clear_preferred_translation(
        &self,
        node_id: &str,
        language: &str,
        domain: Option<&str>,
        situation: Option<&str>,
    ) -> Result<usize> {
        clear_preferred_translation(&self.storage, node_id, language, domain, situation)
    }

    // -----------------------------------------------------------------------
    // Offline Document Ingestion (FR-04, FR-05)
    // -----------------------------------------------------------------------

    pub fn ingest_file(&self, path: &Path, title: Option<&str>) -> Result<IngestionReport> {
        ingest_document_file(&self.storage, &self.ontology, &*self.enricher, path, title)
    }

    pub fn list_documents(&self) -> Result<Vec<Document>> {
        self.storage.list_documents()
    }

    pub fn get_document_concepts(&self, document_id: &str) -> Result<Vec<Node>> {
        self.storage.list_nodes_for_document(document_id)
    }

    pub fn delete_document(&mut self, document_id: &str) -> Result<(usize, usize)> {
        self.storage.delete_document_and_prune(document_id)
    }

    // -----------------------------------------------------------------------
    // Library, Diagnostics & Portable Backup/Restore (iCloud Drive / Google Drive)
    // -----------------------------------------------------------------------

    pub fn query_library(&self, query: &LibraryQuery) -> Result<Vec<LibraryItem>> {
        self.storage.query_library(query)
    }

    pub fn stats(&self) -> Result<EngineStats> {
        self.storage.stats()
    }

    pub fn check_integrity(&self) -> Result<bool> {
        self.storage.check_integrity()
    }

    pub fn rebuild_search_index(&self) -> Result<()> {
        self.storage.rebuild_fts_indexes()
    }

    pub fn export_backup(&self, output_path: &Path) -> Result<BackupManifest> {
        export_backup_json(&self.storage, output_path)
    }

    pub fn verify_backup(&self, input_path: &Path) -> Result<BackupManifest> {
        verify_backup_json(input_path)
    }

    pub fn restore_backup(&mut self, input_path: &Path) -> Result<BackupManifest> {
        restore_backup_json(&mut self.storage, input_path)
    }

    pub fn export_sqlite_snapshot(&self, output_path: &Path) -> Result<()> {
        export_sqlite_snapshot(&self.storage, output_path)
    }
}
