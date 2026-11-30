use crate::error::{LexoraError, Result};
use crate::model::*;
use crate::normalize::{normalize_compact, normalize_text};
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use uuid::Uuid;

pub const CURRENT_SCHEMA_VERSION: i64 = 1;
const SCHEMA_SQL: &str = include_str!("schema.sql");

pub struct Storage {
    conn: Connection,
}

impl Storage {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(path)?;
        let mut storage = Self { conn };
        storage.configure_and_migrate()?;
        Ok(storage)
    }

    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let mut storage = Self { conn };
        storage.configure_and_migrate()?;
        Ok(storage)
    }

    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    pub fn conn_mut(&mut self) -> &mut Connection {
        &mut self.conn
    }

    fn configure_and_migrate(&mut self) -> Result<()> {
        self.conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA busy_timeout = 5000;",
        )?;

        self.conn.execute_batch(SCHEMA_SQL)?;

        let existing: Option<i64> = self
            .conn
            .query_row(
                "SELECT MAX(version) FROM schema_migrations",
                [],
                |row| row.get(0),
            )
            .optional()?
            .flatten();

        if existing.unwrap_or(0) < CURRENT_SCHEMA_VERSION {
            let now = now_iso();
            self.conn.execute(
                "INSERT OR REPLACE INTO schema_migrations(version, applied_at) VALUES (?1, ?2)",
                params![CURRENT_SCHEMA_VERSION, now],
            )?;
        }
        Ok(())
    }

    pub fn check_integrity(&self) -> Result<bool> {
        let status: String = self
            .conn
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
        Ok(status.eq_ignore_ascii_case("ok"))
    }

    pub fn rebuild_fts_indexes(&self) -> Result<()> {
        self.conn.execute_batch(
            "DELETE FROM nodes_fts;
             INSERT INTO nodes_fts(node_id, canonical_name, description, primary_domain)
             SELECT id, canonical_name, description, primary_domain FROM nodes;

             DELETE FROM aliases_fts;
             INSERT INTO aliases_fts(alias_id, node_id, text, normalized_text, language)
             SELECT id, node_id, text, normalized_text, language FROM aliases;

             DELETE FROM sources_fts;
             INSERT INTO sources_fts(source_id, document_id, title, excerpt)
             SELECT id, COALESCE(document_id, ''), title, excerpt
             FROM sources WHERE excerpt IS NOT NULL;",
        )?;
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Nodes
    // -----------------------------------------------------------------------

    pub fn upsert_node(&self, node: &Node) -> Result<()> {
        let secondary = serde_json::to_string(&node.secondary_domains)?;
        let metadata = serde_json::to_string(&node.metadata)?;
        self.conn.execute(
            "INSERT INTO nodes(
                id, canonical_name, normalized_name, node_type, description,
                primary_domain, secondary_domains_json, verification_status,
                metadata_json, pack_key, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
             ON CONFLICT(id) DO UPDATE SET
                canonical_name = excluded.canonical_name,
                normalized_name = excluded.normalized_name,
                node_type = excluded.node_type,
                description = CASE WHEN length(excluded.description) > 0 THEN excluded.description ELSE nodes.description END,
                primary_domain = excluded.primary_domain,
                secondary_domains_json = excluded.secondary_domains_json,
                verification_status = excluded.verification_status,
                metadata_json = excluded.metadata_json,
                pack_key = COALESCE(excluded.pack_key, nodes.pack_key),
                updated_at = excluded.updated_at",
            params![
                node.id,
                node.canonical_name,
                node.normalized_name,
                node.node_type.as_str(),
                node.description,
                node.primary_domain,
                secondary,
                node.verification_status.as_str(),
                metadata,
                node.pack_key,
                node.created_at,
                node.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn get_node(&self, id: &str) -> Result<Option<Node>> {
        self.conn
            .query_row(
                "SELECT id, canonical_name, normalized_name, node_type, description,
                        primary_domain, secondary_domains_json, verification_status,
                        metadata_json, pack_key, created_at, updated_at
                 FROM nodes WHERE id = ?1",
                params![id],
                row_to_node,
            )
            .optional()
            .map_err(LexoraError::from)
    }

    pub fn get_node_by_pack_key(&self, pack_key: &str) -> Result<Option<Node>> {
        self.conn
            .query_row(
                "SELECT id, canonical_name, normalized_name, node_type, description,
                        primary_domain, secondary_domains_json, verification_status,
                        metadata_json, pack_key, created_at, updated_at
                 FROM nodes WHERE pack_key = ?1",
                params![pack_key],
                row_to_node,
            )
            .optional()
            .map_err(LexoraError::from)
    }

    pub fn find_nodes_by_normalized_name(&self, normalized: &str) -> Result<Vec<Node>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, canonical_name, normalized_name, node_type, description,
                    primary_domain, secondary_domains_json, verification_status,
                    metadata_json, pack_key, created_at, updated_at
             FROM nodes WHERE normalized_name = ?1",
        )?;
        let rows = stmt.query_map(params![normalized], row_to_node)?;
        collect_rows(rows)
    }

    pub fn list_all_nodes(&self) -> Result<Vec<Node>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, canonical_name, normalized_name, node_type, description,
                    primary_domain, secondary_domains_json, verification_status,
                    metadata_json, pack_key, created_at, updated_at
             FROM nodes ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], row_to_node)?;
        collect_rows(rows)
    }

    pub fn update_node_description_if_empty(&self, node_id: &str, description: &str) -> Result<()> {
        if description.trim().is_empty() {
            return Ok(());
        }
        self.conn.execute(
            "UPDATE nodes SET description = ?1, updated_at = ?2
             WHERE id = ?3 AND (description = '' OR length(description) < 12)",
            params![description, now_iso(), node_id],
        )?;
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Aliases
    // -----------------------------------------------------------------------

    pub fn insert_alias(&self, alias: &Alias) -> Result<String> {
        let compact = normalize_compact(&alias.text);
        self.conn.execute(
            "INSERT INTO aliases(
                id, node_id, text, normalized_text, compact_text, language,
                alias_type, confidence, note, verification_status, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(node_id, normalized_text, language, alias_type) DO UPDATE SET
                confidence = MAX(aliases.confidence, excluded.confidence),
                note = COALESCE(aliases.note, excluded.note)",
            params![
                alias.id,
                alias.node_id,
                alias.text,
                alias.normalized_text,
                compact,
                alias.language,
                alias.alias_type.as_str(),
                alias.confidence,
                alias.note,
                alias.verification_status.as_str(),
                alias.created_at,
            ],
        )?;
        Ok(alias.id.clone())
    }

    pub fn get_aliases_for_node(&self, node_id: &str) -> Result<Vec<Alias>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, node_id, text, normalized_text, language, alias_type,
                    confidence, note, verification_status, created_at
             FROM aliases WHERE node_id = ?1
             ORDER BY confidence DESC, alias_type ASC, text ASC",
        )?;
        let rows = stmt.query_map(params![node_id], row_to_alias)?;
        collect_rows(rows)
    }

    pub fn find_aliases_by_normalized(&self, normalized: &str) -> Result<Vec<Alias>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, node_id, text, normalized_text, language, alias_type,
                    confidence, note, verification_status, created_at
             FROM aliases WHERE normalized_text = ?1",
        )?;
        let rows = stmt.query_map(params![normalized], row_to_alias)?;
        collect_rows(rows)
    }

    pub fn find_aliases_by_compact(&self, compact: &str) -> Result<Vec<Alias>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, node_id, text, normalized_text, language, alias_type,
                    confidence, note, verification_status, created_at
             FROM aliases WHERE compact_text = ?1",
        )?;
        let rows = stmt.query_map(params![compact], row_to_alias)?;
        collect_rows(rows)
    }

    pub fn list_all_aliases(&self) -> Result<Vec<Alias>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, node_id, text, normalized_text, language, alias_type,
                    confidence, note, verification_status, created_at
             FROM aliases",
        )?;
        let rows = stmt.query_map([], row_to_alias)?;
        collect_rows(rows)
    }

    // -----------------------------------------------------------------------
    // Edges
    // -----------------------------------------------------------------------

    pub fn upsert_edge(&self, edge: &Edge) -> Result<String> {
        let metadata = serde_json::to_string(&edge.metadata)?;
        self.conn.execute(
            "INSERT INTO edges(
                id, source_node_id, relation_type, target_node_id,
                confidence, verification_status, note, metadata_json, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(source_node_id, relation_type, target_node_id) DO UPDATE SET
                confidence = MAX(edges.confidence, excluded.confidence),
                note = COALESCE(edges.note, excluded.note),
                verification_status = CASE
                    WHEN edges.verification_status = 'Verified' THEN 'Verified'
                    ELSE excluded.verification_status
                END",
            params![
                edge.id,
                edge.source_node_id,
                edge.relation_type.as_str(),
                edge.target_node_id,
                edge.confidence,
                edge.verification_status.as_str(),
                edge.note,
                metadata,
                edge.created_at,
            ],
        )?;

        let existing_id: String = self.conn.query_row(
            "SELECT id FROM edges WHERE source_node_id = ?1 AND relation_type = ?2 AND target_node_id = ?3",
            params![edge.source_node_id, edge.relation_type.as_str(), edge.target_node_id],
            |r| r.get(0),
        )?;
        Ok(existing_id)
    }

    pub fn get_edges_for_node(&self, node_id: &str) -> Result<Vec<Edge>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source_node_id, relation_type, target_node_id,
                    confidence, verification_status, note, metadata_json, created_at
             FROM edges WHERE source_node_id = ?1 OR target_node_id = ?1",
        )?;
        let rows = stmt.query_map(params![node_id], row_to_edge)?;
        collect_rows(rows)
    }

    pub fn list_all_edges(&self) -> Result<Vec<Edge>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source_node_id, relation_type, target_node_id,
                    confidence, verification_status, note, metadata_json, created_at
             FROM edges",
        )?;
        let rows = stmt.query_map([], row_to_edge)?;
        collect_rows(rows)
    }

    // -----------------------------------------------------------------------
    // Contexts & Contextual Terms
    // -----------------------------------------------------------------------

    pub fn ensure_context(
        &self,
        domain: &str,
        situation: &str,
        description: Option<&str>,
    ) -> Result<String> {
        if let Some(existing) = self
            .conn
            .query_row(
                "SELECT id FROM contexts WHERE domain = ?1 AND situation = ?2",
                params![domain, situation],
                |r| r.get::<_, String>(0),
            )
            .optional()?
        {
            return Ok(existing);
        }
        let id = Uuid::new_v4().to_string();
        self.conn.execute(
            "INSERT INTO contexts(id, domain, situation, description) VALUES (?1, ?2, ?3, ?4)",
            params![id, domain, situation, description],
        )?;
        Ok(id)
    }

    pub fn upsert_contextual_term(&self, term: &ContextualTerm) -> Result<()> {
        let norm_expr = normalize_text(&term.expression);
        self.conn.execute(
            "INSERT INTO contextual_terms(
                id, node_id, context_id, language, expression, normalized_expression,
                register, confidence, note, verification_status
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(node_id, context_id, language, normalized_expression) DO UPDATE SET
                confidence = MAX(contextual_terms.confidence, excluded.confidence),
                register = COALESCE(excluded.register, contextual_terms.register),
                note = COALESCE(excluded.note, contextual_terms.note)",
            params![
                term.id,
                term.node_id,
                term.context_id,
                term.language,
                term.expression,
                norm_expr,
                term.register,
                term.confidence,
                term.note,
                term.verification_status.as_str(),
            ],
        )?;
        Ok(())
    }

    pub fn get_contextual_terms_for_node(&self, node_id: &str) -> Result<Vec<ContextualTerm>> {
        let mut stmt = self.conn.prepare(
            "SELECT ct.id, ct.node_id, ct.context_id, c.domain, c.situation,
                    ct.language, ct.expression, ct.register, ct.confidence, ct.note, ct.verification_status
             FROM contextual_terms ct
             JOIN contexts c ON c.id = ct.context_id
             WHERE ct.node_id = ?1
             ORDER BY ct.confidence DESC",
        )?;
        let rows = stmt.query_map(params![node_id], row_to_contextual_term)?;
        collect_rows(rows)
    }

    pub fn list_all_contexts(&self) -> Result<Vec<Context>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, domain, situation, description FROM contexts")?;
        let rows = stmt.query_map([], |r| {
            Ok(Context {
                id: r.get(0)?,
                domain: r.get(1)?,
                situation: r.get(2)?,
                description: r.get(3)?,
            })
        })?;
        collect_rows(rows)
    }

    pub fn list_all_contextual_terms(&self) -> Result<Vec<ContextualTerm>> {
        let mut stmt = self.conn.prepare(
            "SELECT ct.id, ct.node_id, ct.context_id, c.domain, c.situation,
                    ct.language, ct.expression, ct.register, ct.confidence, ct.note, ct.verification_status
             FROM contextual_terms ct
             JOIN contexts c ON c.id = ct.context_id",
        )?;
        let rows = stmt.query_map([], row_to_contextual_term)?;
        collect_rows(rows)
    }

    // -----------------------------------------------------------------------
    // Documents, Sources, Evidence & Ingestion Jobs
    // -----------------------------------------------------------------------

    pub fn insert_document(&self, doc: &Document) -> Result<()> {
        self.conn.execute(
            "INSERT INTO documents(
                id, title, file_name, file_hash, mime_type, page_count,
                status, error_message, extracted_term_count, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(id) DO UPDATE SET
                title = excluded.title,
                page_count = excluded.page_count,
                status = excluded.status,
                error_message = excluded.error_message,
                extracted_term_count = excluded.extracted_term_count,
                updated_at = excluded.updated_at",
            params![
                doc.id,
                doc.title,
                doc.file_name,
                doc.file_hash,
                doc.mime_type,
                doc.page_count,
                doc.status,
                doc.error_message,
                doc.extracted_term_count,
                doc.created_at,
                doc.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn get_document_by_hash(&self, file_hash: &str) -> Result<Option<Document>> {
        self.conn
            .query_row(
                "SELECT id, title, file_name, file_hash, mime_type, page_count,
                        status, error_message, extracted_term_count, created_at, updated_at
                 FROM documents WHERE file_hash = ?1",
                params![file_hash],
                row_to_document,
            )
            .optional()
            .map_err(LexoraError::from)
    }

    pub fn get_document(&self, id: &str) -> Result<Option<Document>> {
        self.conn
            .query_row(
                "SELECT id, title, file_name, file_hash, mime_type, page_count,
                        status, error_message, extracted_term_count, created_at, updated_at
                 FROM documents WHERE id = ?1",
                params![id],
                row_to_document,
            )
            .optional()
            .map_err(LexoraError::from)
    }

    pub fn list_documents(&self) -> Result<Vec<Document>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, file_name, file_hash, mime_type, page_count,
                    status, error_message, extracted_term_count, created_at, updated_at
             FROM documents ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], row_to_document)?;
        collect_rows(rows)
    }

    pub fn upsert_ingestion_job(&self, job: &IngestionJob) -> Result<()> {
        self.conn.execute(
            "INSERT INTO ingestion_jobs(
                id, document_id, status, current_page, total_pages,
                processed_chunks, error_message, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
                status = excluded.status,
                current_page = excluded.current_page,
                total_pages = excluded.total_pages,
                processed_chunks = excluded.processed_chunks,
                error_message = excluded.error_message,
                updated_at = excluded.updated_at",
            params![
                job.id,
                job.document_id,
                job.status,
                job.current_page,
                job.total_pages,
                job.processed_chunks,
                job.error_message,
                job.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn get_ingestion_job_for_document(&self, doc_id: &str) -> Result<Option<IngestionJob>> {
        self.conn
            .query_row(
                "SELECT id, document_id, status, current_page, total_pages,
                        processed_chunks, error_message, updated_at
                 FROM ingestion_jobs WHERE document_id = ?1 ORDER BY updated_at DESC LIMIT 1",
                params![doc_id],
                |r| {
                    Ok(IngestionJob {
                        id: r.get(0)?,
                        document_id: r.get(1)?,
                        status: r.get(2)?,
                        current_page: r.get(3)?,
                        total_pages: r.get(4)?,
                        processed_chunks: r.get(5)?,
                        error_message: r.get(6)?,
                        updated_at: r.get(7)?,
                    })
                },
            )
            .optional()
            .map_err(LexoraError::from)
    }

    pub fn insert_source(&self, source: &Source) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO sources(
                id, source_type, title, document_id, location, excerpt,
                translation, situation, verification_status, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                source.id,
                source.source_type.as_str(),
                source.title,
                source.document_id,
                source.location,
                source.excerpt,
                source.translation,
                source.situation,
                source.verification_status.as_str(),
                source.created_at,
            ],
        )?;
        Ok(())
    }

    pub fn link_evidence(&self, evidence: &KnowledgeEvidence) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO knowledge_evidence(
                id, target_kind, target_id, source_id, confidence, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                evidence.id,
                evidence.target_kind,
                evidence.target_id,
                evidence.source_id,
                evidence.confidence,
                evidence.created_at,
            ],
        )?;
        Ok(())
    }

    pub fn get_sources_for_node(&self, node_id: &str) -> Result<Vec<Source>> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT s.id, s.source_type, s.title, s.document_id, s.location,
                    s.excerpt, s.translation, s.situation, s.verification_status, s.created_at
             FROM sources s
             JOIN knowledge_evidence ke ON ke.source_id = s.id
             WHERE ke.target_kind = 'node' AND ke.target_id = ?1
             ORDER BY s.created_at DESC",
        )?;
        let rows = stmt.query_map(params![node_id], row_to_source)?;
        collect_rows(rows)
    }

    pub fn count_sources_for_node(&self, node_id: &str) -> Result<u32> {
        let count: u32 = self.conn.query_row(
            "SELECT COUNT(DISTINCT source_id) FROM knowledge_evidence
             WHERE target_kind = 'node' AND target_id = ?1",
            params![node_id],
            |r| r.get(0),
        )?;
        Ok(count)
    }

    pub fn list_nodes_for_document(&self, document_id: &str) -> Result<Vec<Node>> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT n.id, n.canonical_name, n.normalized_name, n.node_type, n.description,
                    n.primary_domain, n.secondary_domains_json, n.verification_status,
                    n.metadata_json, n.pack_key, n.created_at, n.updated_at
             FROM nodes n
             JOIN knowledge_evidence ke ON ke.target_kind = 'node' AND ke.target_id = n.id
             JOIN sources s ON s.id = ke.source_id
             WHERE s.document_id = ?1
             ORDER BY n.canonical_name ASC",
        )?;
        let rows = stmt.query_map(params![document_id], row_to_node)?;
        collect_rows(rows)
    }

    pub fn list_all_sources(&self) -> Result<Vec<Source>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source_type, title, document_id, location, excerpt,
                    translation, situation, verification_status, created_at
             FROM sources",
        )?;
        let rows = stmt.query_map([], row_to_source)?;
        collect_rows(rows)
    }

    pub fn list_all_evidence(&self) -> Result<Vec<KnowledgeEvidence>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, target_kind, target_id, source_id, confidence, created_at
             FROM knowledge_evidence",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(KnowledgeEvidence {
                id: r.get(0)?,
                target_kind: r.get(1)?,
                target_id: r.get(2)?,
                source_id: r.get(3)?,
                confidence: r.get(4)?,
                created_at: r.get(5)?,
            })
        })?;
        collect_rows(rows)
    }

    /// Safely deletes a document, removes its sources & evidence, and prunes
    /// ONLY unverified/document-exclusive nodes and edges with zero remaining evidence (FR-05-08).
    pub fn delete_document_and_prune(&mut self, document_id: &str) -> Result<(usize, usize)> {
        let tx = self.conn.transaction()?;

        let exists: Option<String> = tx
            .query_row(
                "SELECT id FROM documents WHERE id = ?1",
                params![document_id],
                |r| r.get(0),
            )
            .optional()?;
        if exists.is_none() {
            return Err(LexoraError::NotFound(format!("document {document_id}")));
        }

        // Collect candidate node & edge IDs supported by this document before deleting sources
        let affected_nodes: Vec<String> = {
            let mut stmt = tx.prepare(
                "SELECT DISTINCT ke.target_id
                 FROM knowledge_evidence ke
                 JOIN sources s ON s.id = ke.source_id
                 WHERE ke.target_kind = 'node' AND s.document_id = ?1",
            )?;
            let rows = stmt.query_map(params![document_id], |r| r.get(0))?;
            collect_rows(rows)?
        };

        let affected_edges: Vec<String> = {
            let mut stmt = tx.prepare(
                "SELECT DISTINCT ke.target_id
                 FROM knowledge_evidence ke
                 JOIN sources s ON s.id = ke.source_id
                 WHERE ke.target_kind = 'edge' AND s.document_id = ?1",
            )?;
            let rows = stmt.query_map(params![document_id], |r| r.get(0))?;
            collect_rows(rows)?
        };

        // Deleting document cascades to sources, knowledge_evidence, and ingestion_jobs
        tx.execute("DELETE FROM documents WHERE id = ?1", params![document_id])?;

        let mut pruned_edges = 0usize;
        for edge_id in affected_edges {
            let remaining: i64 = tx.query_row(
                "SELECT COUNT(*) FROM knowledge_evidence WHERE target_kind = 'edge' AND target_id = ?1",
                params![edge_id],
                |r| r.get(0),
            )?;
            if remaining == 0 {
                let deleted = tx.execute(
                    "DELETE FROM edges WHERE id = ?1 AND verification_status != 'Verified'",
                    params![edge_id],
                )?;
                pruned_edges += deleted;
            }
        }

        let mut pruned_nodes = 0usize;
        for node_id in affected_nodes {
            let remaining_evidence: i64 = tx.query_row(
                "SELECT COUNT(*) FROM knowledge_evidence WHERE target_kind = 'node' AND target_id = ?1",
                params![node_id],
                |r| r.get(0),
            )?;
            let remaining_prefs: i64 = tx.query_row(
                "SELECT COUNT(*) FROM user_preferences WHERE node_id = ?1",
                params![node_id],
                |r| r.get(0),
            )?;
            if remaining_evidence == 0 && remaining_prefs == 0 {
                let deleted = tx.execute(
                    "DELETE FROM nodes WHERE id = ?1 AND verification_status != 'Verified'",
                    params![node_id],
                )?;
                pruned_nodes += deleted;
            }
        }

        tx.commit()?;
        Ok((pruned_nodes, pruned_edges))
    }

    // -----------------------------------------------------------------------
    // User Preferences (FR-06)
    // -----------------------------------------------------------------------

    pub fn upsert_user_preference(&self, pref: &UserPreference) -> Result<()> {
        self.conn.execute(
            "INSERT INTO user_preferences(
                id, node_id, language, preferred_text, domain, situation, note, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(node_id, language, domain, situation) DO UPDATE SET
                preferred_text = excluded.preferred_text,
                note = excluded.note,
                updated_at = excluded.updated_at",
            params![
                pref.id,
                pref.node_id,
                pref.language,
                pref.preferred_text,
                pref.domain,
                pref.situation,
                pref.note,
                pref.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn get_preferences_for_node(&self, node_id: &str) -> Result<Vec<UserPreference>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, node_id, language, preferred_text, domain, situation, note, updated_at
             FROM user_preferences WHERE node_id = ?1
             ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map(params![node_id], row_to_preference)?;
        collect_rows(rows)
    }

    pub fn delete_user_preference(&self, node_id: &str, language: &str, domain: &str, situation: &str) -> Result<usize> {
        let count = self.conn.execute(
            "DELETE FROM user_preferences WHERE node_id = ?1 AND language = ?2 AND domain = ?3 AND situation = ?4",
            params![node_id, language, domain, situation],
        )?;
        Ok(count)
    }

    pub fn list_all_preferences(&self) -> Result<Vec<UserPreference>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, node_id, language, preferred_text, domain, situation, note, updated_at
             FROM user_preferences ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], row_to_preference)?;
        collect_rows(rows)
    }

    // -----------------------------------------------------------------------
    // Search History (FR-01-08)
    // -----------------------------------------------------------------------

    pub fn record_search(&self, entry: &SearchHistoryEntry) -> Result<()> {
        self.conn.execute(
            "INSERT INTO search_history(id, query, detected_language, domain_filter, result_count, searched_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                entry.id,
                entry.query,
                entry.detected_language,
                entry.domain_filter,
                entry.result_count,
                entry.searched_at,
            ],
        )?;
        Ok(())
    }

    pub fn recent_searches(&self, limit: usize) -> Result<Vec<SearchHistoryEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, query, detected_language, domain_filter, result_count, searched_at
             FROM search_history
             ORDER BY searched_at DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |r| {
            Ok(SearchHistoryEntry {
                id: r.get(0)?,
                query: r.get(1)?,
                detected_language: r.get(2)?,
                domain_filter: r.get(3)?,
                result_count: r.get(4)?,
                searched_at: r.get(5)?,
            })
        })?;
        collect_rows(rows)
    }

    pub fn list_all_search_history(&self) -> Result<Vec<SearchHistoryEntry>> {
        self.recent_searches(500)
    }

    // -----------------------------------------------------------------------
    // Library & Stats Queries
    // -----------------------------------------------------------------------

    pub fn query_library(&self, query: &LibraryQuery) -> Result<Vec<LibraryItem>> {
        let nodes = self.list_all_nodes()?;
        let prefs = self.list_all_preferences()?;
        let mut pref_map: HashMap<String, String> = HashMap::new();
        for p in prefs {
            pref_map.entry(p.node_id).or_insert(p.preferred_text);
        }

        let doc_node_ids: std::collections::HashSet<String> = if query.only_document_extracted {
            let mut stmt = self.conn.prepare(
                "SELECT DISTINCT ke.target_id
                 FROM knowledge_evidence ke
                 JOIN sources s ON s.id = ke.source_id
                 WHERE ke.target_kind = 'node' AND s.document_id IS NOT NULL",
            )?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
            collect_rows(rows)?.into_iter().collect()
        } else {
            Default::default()
        };

        let mut items = Vec::new();
        for node in nodes {
            if let Some(ref dom) = query.domain {
                if !node.primary_domain.eq_ignore_ascii_case(dom)
                    && !node
                        .secondary_domains
                        .iter()
                        .any(|d| d.eq_ignore_ascii_case(dom))
                {
                    continue;
                }
            }
            let pref = pref_map.get(&node.id).cloned();
            if query.only_preferred && pref.is_none() {
                continue;
            }
            if query.only_document_extracted && !doc_node_ids.contains(&node.id) {
                continue;
            }

            let aliases = self.get_aliases_for_node(&node.id)?;
            let acronym = aliases
                .iter()
                .find(|a| a.alias_type == AliasType::Acronym)
                .map(|a| a.text.clone());
            let top_translation = aliases
                .iter()
                .find(|a| a.alias_type == AliasType::Translation)
                .map(|a| a.text.clone());
            let source_count = self.count_sources_for_node(&node.id)?;

            items.push(LibraryItem {
                node_id: node.id,
                canonical_name: node.canonical_name,
                acronym,
                node_type: node.node_type,
                primary_domain: node.primary_domain,
                verification_status: node.verification_status,
                preferred_translation: pref,
                top_translation,
                source_count,
                updated_at: node.updated_at,
            });
            if items.len() >= query.limit {
                break;
            }
        }
        Ok(items)
    }

    pub fn stats(&self) -> Result<EngineStats> {
        let count = |table: &str| -> Result<usize> {
            let c: i64 = self
                .conn
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))?;
            Ok(c as usize)
        };

        let mut domains = BTreeMap::new();
        let mut stmt = self
            .conn
            .prepare("SELECT primary_domain, COUNT(*) FROM nodes GROUP BY primary_domain")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
        for row in rows {
            let (d, c) = row?;
            domains.insert(d, c as usize);
        }

        Ok(EngineStats {
            nodes: count("nodes")?,
            aliases: count("aliases")?,
            edges: count("edges")?,
            contextual_terms: count("contextual_terms")?,
            documents: count("documents")?,
            sources: count("sources")?,
            user_preferences: count("user_preferences")?,
            search_history: count("search_history")?,
            domains,
            integrity_ok: self.check_integrity()?,
        })
    }
}

pub fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

fn collect_rows<T>(
    rows: rusqlite::MappedRows<'_, impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<T>>,
) -> Result<Vec<T>> {
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn row_to_node(r: &rusqlite::Row<'_>) -> rusqlite::Result<Node> {
    let node_type_str: String = r.get(3)?;
    let secondary_json: String = r.get(6)?;
    let ver_str: String = r.get(7)?;
    let meta_json: String = r.get(8)?;

    Ok(Node {
        id: r.get(0)?,
        canonical_name: r.get(1)?,
        normalized_name: r.get(2)?,
        node_type: NodeType::from_str_lossy(&node_type_str),
        description: r.get(4)?,
        primary_domain: r.get(5)?,
        secondary_domains: serde_json::from_str(&secondary_json).unwrap_or_default(),
        verification_status: VerificationStatus::from_str_lossy(&ver_str),
        metadata: serde_json::from_str(&meta_json).unwrap_or(serde_json::Value::Object(Default::default())),
        pack_key: r.get(9)?,
        created_at: r.get(10)?,
        updated_at: r.get(11)?,
    })
}

fn row_to_alias(r: &rusqlite::Row<'_>) -> rusqlite::Result<Alias> {
    let at_str: String = r.get(5)?;
    let ver_str: String = r.get(8)?;
    Ok(Alias {
        id: r.get(0)?,
        node_id: r.get(1)?,
        text: r.get(2)?,
        normalized_text: r.get(3)?,
        language: r.get(4)?,
        alias_type: AliasType::from_str_lossy(&at_str),
        confidence: r.get(6)?,
        note: r.get(7)?,
        verification_status: VerificationStatus::from_str_lossy(&ver_str),
        created_at: r.get(9)?,
    })
}

fn row_to_edge(r: &rusqlite::Row<'_>) -> rusqlite::Result<Edge> {
    let rel_str: String = r.get(2)?;
    let ver_str: String = r.get(5)?;
    let meta_json: String = r.get(7)?;
    Ok(Edge {
        id: r.get(0)?,
        source_node_id: r.get(1)?,
        relation_type: RelationType::try_from_str(&rel_str).unwrap_or(RelationType::RelatedTo),
        target_node_id: r.get(3)?,
        confidence: r.get(4)?,
        verification_status: VerificationStatus::from_str_lossy(&ver_str),
        note: r.get(6)?,
        metadata: serde_json::from_str(&meta_json).unwrap_or(serde_json::Value::Object(Default::default())),
        created_at: r.get(8)?,
    })
}

fn row_to_contextual_term(r: &rusqlite::Row<'_>) -> rusqlite::Result<ContextualTerm> {
    let ver_str: String = r.get(10)?;
    Ok(ContextualTerm {
        id: r.get(0)?,
        node_id: r.get(1)?,
        context_id: r.get(2)?,
        domain: r.get(3)?,
        situation: r.get(4)?,
        language: r.get(5)?,
        expression: r.get(6)?,
        register: r.get(7)?,
        confidence: r.get(8)?,
        note: r.get(9)?,
        verification_status: VerificationStatus::from_str_lossy(&ver_str),
    })
}

fn row_to_document(r: &rusqlite::Row<'_>) -> rusqlite::Result<Document> {
    Ok(Document {
        id: r.get(0)?,
        title: r.get(1)?,
        file_name: r.get(2)?,
        file_hash: r.get(3)?,
        mime_type: r.get(4)?,
        page_count: r.get(5)?,
        status: r.get(6)?,
        error_message: r.get(7)?,
        extracted_term_count: r.get(8)?,
        created_at: r.get(9)?,
        updated_at: r.get(10)?,
    })
}

fn row_to_source(r: &rusqlite::Row<'_>) -> rusqlite::Result<Source> {
    let st_str: String = r.get(1)?;
    let ver_str: String = r.get(8)?;
    Ok(Source {
        id: r.get(0)?,
        source_type: SourceType::from_str_lossy(&st_str),
        title: r.get(2)?,
        document_id: r.get(3)?,
        location: r.get(4)?,
        excerpt: r.get(5)?,
        translation: r.get(6)?,
        situation: r.get(7)?,
        verification_status: VerificationStatus::from_str_lossy(&ver_str),
        created_at: r.get(9)?,
    })
}

fn row_to_preference(r: &rusqlite::Row<'_>) -> rusqlite::Result<UserPreference> {
    Ok(UserPreference {
        id: r.get(0)?,
        node_id: r.get(1)?,
        language: r.get(2)?,
        preferred_text: r.get(3)?,
        domain: r.get(4)?,
        situation: r.get(5)?,
        note: r.get(6)?,
        updated_at: r.get(7)?,
    })
}
