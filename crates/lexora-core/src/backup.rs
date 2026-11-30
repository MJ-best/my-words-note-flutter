use crate::error::{LexoraError, Result};
use crate::ingest::pdf::sha256_hex;
use crate::model::*;
use crate::normalize::{normalize_compact, normalize_text};
use crate::storage::{now_iso, Storage, CURRENT_SCHEMA_VERSION};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const BACKUP_FORMAT_VERSION: &str = "1.0";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupCounts {
    pub nodes: usize,
    pub aliases: usize,
    pub edges: usize,
    pub contexts: usize,
    pub contextual_terms: usize,
    pub documents: usize,
    pub sources: usize,
    pub knowledge_evidence: usize,
    pub user_preferences: usize,
    pub search_history: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupManifest {
    pub format_version: String,
    pub schema_version: i64,
    pub exported_at: String,
    pub sha256: String,
    pub counts: BackupCounts,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupPayload {
    pub nodes: Vec<Node>,
    pub aliases: Vec<Alias>,
    pub edges: Vec<Edge>,
    pub contexts: Vec<Context>,
    pub contextual_terms: Vec<ContextualTerm>,
    pub documents: Vec<Document>,
    pub sources: Vec<Source>,
    pub knowledge_evidence: Vec<KnowledgeEvidence>,
    pub user_preferences: Vec<UserPreference>,
    pub search_history: Vec<SearchHistoryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupBundle {
    pub format_version: String,
    pub schema_version: i64,
    pub exported_at: String,
    pub sha256: String,
    pub counts: BackupCounts,
    pub payload: BackupPayload,
}

/// Exports the entire local knowledge graph, preferences, documents metadata, and provenance
/// to a portable SHA-256 verified JSON file suitable for saving to iCloud Drive or Google Drive.
pub fn export_backup_json(storage: &Storage, output_path: &Path) -> Result<BackupManifest> {
    if let Some(parent) = output_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let payload = BackupPayload {
        nodes: storage.list_all_nodes()?,
        aliases: storage.list_all_aliases()?,
        edges: storage.list_all_edges()?,
        contexts: storage.list_all_contexts()?,
        contextual_terms: storage.list_all_contextual_terms()?,
        documents: storage.list_documents()?,
        sources: storage.list_all_sources()?,
        knowledge_evidence: storage.list_all_evidence()?,
        user_preferences: storage.list_all_preferences()?,
        search_history: storage.list_all_search_history()?,
    };

    let counts = BackupCounts {
        nodes: payload.nodes.len(),
        aliases: payload.aliases.len(),
        edges: payload.edges.len(),
        contexts: payload.contexts.len(),
        contextual_terms: payload.contextual_terms.len(),
        documents: payload.documents.len(),
        sources: payload.sources.len(),
        knowledge_evidence: payload.knowledge_evidence.len(),
        user_preferences: payload.user_preferences.len(),
        search_history: payload.search_history.len(),
    };

    let canonical_payload = serde_json::to_vec(&payload)?;
    let digest = sha256_hex(&canonical_payload);
    let exported_at = now_iso();

    let bundle = BackupBundle {
        format_version: BACKUP_FORMAT_VERSION.to_string(),
        schema_version: CURRENT_SCHEMA_VERSION,
        exported_at: exported_at.clone(),
        sha256: digest.clone(),
        counts: counts.clone(),
        payload,
    };

    let json = serde_json::to_string_pretty(&bundle)?;
    std::fs::write(output_path, json)?;

    Ok(BackupManifest {
        format_version: BACKUP_FORMAT_VERSION.to_string(),
        schema_version: CURRENT_SCHEMA_VERSION,
        exported_at,
        sha256: digest,
        counts,
    })
}

/// Verifies a `.lexora-backup.json` file's format, schema compatibility, and SHA-256 digest
/// without modifying the active database.
pub fn verify_backup_json(input_path: &Path) -> Result<BackupManifest> {
    let raw = std::fs::read_to_string(input_path)?;
    let bundle: BackupBundle = serde_json::from_str(&raw).map_err(|e| {
        LexoraError::BackupIntegrity(format!("invalid LEXORA backup JSON: {e}"))
    })?;

    if bundle.schema_version > CURRENT_SCHEMA_VERSION {
        return Err(LexoraError::BackupIntegrity(format!(
            "backup schema version {} is newer than supported version {}",
            bundle.schema_version, CURRENT_SCHEMA_VERSION
        )));
    }

    let canonical_payload = serde_json::to_vec(&bundle.payload)?;
    let actual_hash = sha256_hex(&canonical_payload);
    if actual_hash != bundle.sha256 {
        return Err(LexoraError::BackupIntegrity(format!(
            "SHA-256 checksum mismatch (expected {}, got {})",
            bundle.sha256, actual_hash
        )));
    }

    Ok(BackupManifest {
        format_version: bundle.format_version,
        schema_version: bundle.schema_version,
        exported_at: bundle.exported_at,
        sha256: bundle.sha256,
        counts: bundle.counts,
    })
}

/// Atomically restores a verified `.lexora-backup.json` file into the local SQLite database
/// inside a single transaction and rebuilds all FTS5 indexes.
pub fn restore_backup_json(storage: &mut Storage, input_path: &Path) -> Result<BackupManifest> {
    let raw = std::fs::read_to_string(input_path)?;
    let bundle: BackupBundle = serde_json::from_str(&raw).map_err(|e| {
        LexoraError::BackupIntegrity(format!("invalid LEXORA backup JSON: {e}"))
    })?;

    if bundle.schema_version > CURRENT_SCHEMA_VERSION {
        return Err(LexoraError::BackupIntegrity(format!(
            "backup schema version {} is newer than supported version {}",
            bundle.schema_version, CURRENT_SCHEMA_VERSION
        )));
    }

    let canonical_payload = serde_json::to_vec(&bundle.payload)?;
    let actual_hash = sha256_hex(&canonical_payload);
    if actual_hash != bundle.sha256 {
        return Err(LexoraError::BackupIntegrity(format!(
            "SHA-256 checksum mismatch (expected {}, got {})",
            bundle.sha256, actual_hash
        )));
    }

    let tx = storage.conn_mut().transaction()?;

    // Clear existing tables cleanly in foreign-key-safe order
    tx.execute_batch(
        "DELETE FROM search_history;
         DELETE FROM user_preferences;
         DELETE FROM knowledge_evidence;
         DELETE FROM sources;
         DELETE FROM ingestion_jobs;
         DELETE FROM documents;
         DELETE FROM contextual_terms;
         DELETE FROM contexts;
         DELETE FROM edges;
         DELETE FROM aliases;
         DELETE FROM nodes;",
    )?;

    for node in &bundle.payload.nodes {
        let secondary = serde_json::to_string(&node.secondary_domains)?;
        let metadata = serde_json::to_string(&node.metadata)?;
        tx.execute(
            "INSERT INTO nodes(
                id, canonical_name, normalized_name, node_type, description,
                primary_domain, secondary_domains_json, verification_status,
                metadata_json, pack_key, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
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
    }

    for alias in &bundle.payload.aliases {
        let compact = normalize_compact(&alias.text);
        tx.execute(
            "INSERT INTO aliases(
                id, node_id, text, normalized_text, compact_text, language,
                alias_type, confidence, note, verification_status, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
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
    }

    for edge in &bundle.payload.edges {
        let metadata = serde_json::to_string(&edge.metadata)?;
        tx.execute(
            "INSERT INTO edges(
                id, source_node_id, relation_type, target_node_id,
                confidence, verification_status, note, metadata_json, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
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
    }

    for ctx in &bundle.payload.contexts {
        tx.execute(
            "INSERT INTO contexts(id, domain, situation, description) VALUES (?1, ?2, ?3, ?4)",
            params![ctx.id, ctx.domain, ctx.situation, ctx.description],
        )?;
    }

    for ct in &bundle.payload.contextual_terms {
        let norm_expr = normalize_text(&ct.expression);
        tx.execute(
            "INSERT INTO contextual_terms(
                id, node_id, context_id, language, expression, normalized_expression,
                register, confidence, note, verification_status
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                ct.id,
                ct.node_id,
                ct.context_id,
                ct.language,
                ct.expression,
                norm_expr,
                ct.register,
                ct.confidence,
                ct.note,
                ct.verification_status.as_str(),
            ],
        )?;
    }

    for doc in &bundle.payload.documents {
        tx.execute(
            "INSERT INTO documents(
                id, title, file_name, file_hash, mime_type, page_count,
                status, error_message, extracted_term_count, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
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
    }

    for src in &bundle.payload.sources {
        tx.execute(
            "INSERT INTO sources(
                id, source_type, title, document_id, location, excerpt,
                translation, situation, verification_status, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                src.id,
                src.source_type.as_str(),
                src.title,
                src.document_id,
                src.location,
                src.excerpt,
                src.translation,
                src.situation,
                src.verification_status.as_str(),
                src.created_at,
            ],
        )?;
    }

    for ev in &bundle.payload.knowledge_evidence {
        tx.execute(
            "INSERT INTO knowledge_evidence(id, target_kind, target_id, source_id, confidence, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                ev.id,
                ev.target_kind,
                ev.target_id,
                ev.source_id,
                ev.confidence,
                ev.created_at,
            ],
        )?;
    }

    for pref in &bundle.payload.user_preferences {
        tx.execute(
            "INSERT INTO user_preferences(id, node_id, language, preferred_text, domain, situation, note, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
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
    }

    for hist in &bundle.payload.search_history {
        tx.execute(
            "INSERT INTO search_history(id, query, detected_language, domain_filter, result_count, searched_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                hist.id,
                hist.query,
                hist.detected_language,
                hist.domain_filter,
                hist.result_count,
                hist.searched_at,
            ],
        )?;
    }

    tx.commit()?;
    storage.rebuild_fts_indexes()?;

    Ok(BackupManifest {
        format_version: bundle.format_version,
        schema_version: bundle.schema_version,
        exported_at: bundle.exported_at,
        sha256: bundle.sha256,
        counts: bundle.counts,
    })
}

/// Exports a compacted, consistent SQLite snapshot using `VACUUM INTO` for fast binary
/// archival to iCloud Drive / Google Drive.
pub fn export_sqlite_snapshot(storage: &Storage, output_path: &Path) -> Result<()> {
    if output_path.exists() {
        std::fs::remove_file(output_path)?;
    }
    if let Some(parent) = output_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let path_str = output_path.to_string_lossy().replace('\'', "''");
    storage
        .conn()
        .execute(&format!("VACUUM INTO '{path_str}'"), [])?;
    Ok(())
}
