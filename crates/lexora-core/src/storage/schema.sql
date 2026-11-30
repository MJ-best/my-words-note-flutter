PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    applied_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS nodes (
    id TEXT PRIMARY KEY,
    canonical_name TEXT NOT NULL,
    normalized_name TEXT NOT NULL,
    node_type TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    primary_domain TEXT NOT NULL DEFAULT 'General',
    secondary_domains_json TEXT NOT NULL DEFAULT '[]',
    verification_status TEXT NOT NULL DEFAULT 'Unverified',
    metadata_json TEXT NOT NULL DEFAULT '{}',
    pack_key TEXT UNIQUE,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_nodes_normalized_name ON nodes(normalized_name);
CREATE INDEX IF NOT EXISTS idx_nodes_primary_domain ON nodes(primary_domain);
CREATE INDEX IF NOT EXISTS idx_nodes_node_type ON nodes(node_type);
CREATE INDEX IF NOT EXISTS idx_nodes_updated_at ON nodes(updated_at DESC);

CREATE TABLE IF NOT EXISTS aliases (
    id TEXT PRIMARY KEY,
    node_id TEXT NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
    text TEXT NOT NULL,
    normalized_text TEXT NOT NULL,
    compact_text TEXT NOT NULL,
    language TEXT NOT NULL,
    alias_type TEXT NOT NULL,
    confidence REAL NOT NULL DEFAULT 1.0,
    note TEXT,
    verification_status TEXT NOT NULL DEFAULT 'Unverified',
    created_at TEXT NOT NULL,
    UNIQUE(node_id, normalized_text, language, alias_type)
);

CREATE INDEX IF NOT EXISTS idx_aliases_node_id ON aliases(node_id);
CREATE INDEX IF NOT EXISTS idx_aliases_normalized_text ON aliases(normalized_text);
CREATE INDEX IF NOT EXISTS idx_aliases_compact_text ON aliases(compact_text);
CREATE INDEX IF NOT EXISTS idx_aliases_language ON aliases(language);

CREATE TABLE IF NOT EXISTS edges (
    id TEXT PRIMARY KEY,
    source_node_id TEXT NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
    relation_type TEXT NOT NULL,
    target_node_id TEXT NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
    confidence REAL NOT NULL DEFAULT 0.8,
    verification_status TEXT NOT NULL DEFAULT 'Inferred',
    note TEXT,
    metadata_json TEXT NOT NULL DEFAULT '{}',
    created_at TEXT NOT NULL,
    UNIQUE(source_node_id, relation_type, target_node_id)
);

CREATE INDEX IF NOT EXISTS idx_edges_source ON edges(source_node_id);
CREATE INDEX IF NOT EXISTS idx_edges_target ON edges(target_node_id);
CREATE INDEX IF NOT EXISTS idx_edges_relation ON edges(relation_type);

CREATE TABLE IF NOT EXISTS contexts (
    id TEXT PRIMARY KEY,
    domain TEXT NOT NULL,
    situation TEXT NOT NULL,
    description TEXT,
    UNIQUE(domain, situation)
);

CREATE TABLE IF NOT EXISTS contextual_terms (
    id TEXT PRIMARY KEY,
    node_id TEXT NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
    context_id TEXT NOT NULL REFERENCES contexts(id) ON DELETE CASCADE,
    language TEXT NOT NULL,
    expression TEXT NOT NULL,
    normalized_expression TEXT NOT NULL,
    register TEXT,
    confidence REAL NOT NULL DEFAULT 0.85,
    note TEXT,
    verification_status TEXT NOT NULL DEFAULT 'Verified',
    UNIQUE(node_id, context_id, language, normalized_expression)
);

CREATE INDEX IF NOT EXISTS idx_contextual_terms_node ON contextual_terms(node_id);
CREATE INDEX IF NOT EXISTS idx_contextual_terms_expr ON contextual_terms(normalized_expression);

CREATE TABLE IF NOT EXISTS documents (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    file_name TEXT NOT NULL,
    file_hash TEXT NOT NULL UNIQUE,
    mime_type TEXT NOT NULL,
    page_count INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'pending',
    error_message TEXT,
    extracted_term_count INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ingestion_jobs (
    id TEXT PRIMARY KEY,
    document_id TEXT NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    status TEXT NOT NULL DEFAULT 'pending',
    current_page INTEGER NOT NULL DEFAULT 0,
    total_pages INTEGER NOT NULL DEFAULT 0,
    processed_chunks INTEGER NOT NULL DEFAULT 0,
    error_message TEXT,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_ingestion_jobs_doc ON ingestion_jobs(document_id);

CREATE TABLE IF NOT EXISTS sources (
    id TEXT PRIMARY KEY,
    source_type TEXT NOT NULL,
    title TEXT NOT NULL,
    document_id TEXT REFERENCES documents(id) ON DELETE CASCADE,
    location TEXT,
    excerpt TEXT,
    translation TEXT,
    situation TEXT,
    verification_status TEXT NOT NULL DEFAULT 'SourceDerived',
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_sources_doc ON sources(document_id);

CREATE TABLE IF NOT EXISTS knowledge_evidence (
    id TEXT PRIMARY KEY,
    target_kind TEXT NOT NULL CHECK(target_kind IN ('node', 'edge')),
    target_id TEXT NOT NULL,
    source_id TEXT NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
    confidence REAL NOT NULL DEFAULT 0.85,
    created_at TEXT NOT NULL,
    UNIQUE(target_kind, target_id, source_id)
);

CREATE INDEX IF NOT EXISTS idx_evidence_target ON knowledge_evidence(target_kind, target_id);
CREATE INDEX IF NOT EXISTS idx_evidence_source ON knowledge_evidence(source_id);

CREATE TABLE IF NOT EXISTS user_preferences (
    id TEXT PRIMARY KEY,
    node_id TEXT NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
    language TEXT NOT NULL,
    preferred_text TEXT NOT NULL,
    domain TEXT NOT NULL DEFAULT '',
    situation TEXT NOT NULL DEFAULT '',
    note TEXT,
    updated_at TEXT NOT NULL,
    UNIQUE(node_id, language, domain, situation)
);

CREATE INDEX IF NOT EXISTS idx_user_preferences_node ON user_preferences(node_id);

CREATE TABLE IF NOT EXISTS search_history (
    id TEXT PRIMARY KEY,
    query TEXT NOT NULL,
    detected_language TEXT NOT NULL,
    domain_filter TEXT,
    result_count INTEGER NOT NULL DEFAULT 0,
    searched_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_search_history_time ON search_history(searched_at DESC);

-- ---------------------------------------------------------------------------
-- FTS5 Full-Text Search Virtual Tables & Synchronization Triggers
-- ---------------------------------------------------------------------------

CREATE VIRTUAL TABLE IF NOT EXISTS nodes_fts USING fts5(
    node_id UNINDEXED,
    canonical_name,
    description,
    primary_domain,
    tokenize = 'unicode61 remove_diacritics 2'
);

CREATE VIRTUAL TABLE IF NOT EXISTS aliases_fts USING fts5(
    alias_id UNINDEXED,
    node_id UNINDEXED,
    text,
    normalized_text,
    language UNINDEXED,
    tokenize = 'unicode61 remove_diacritics 2'
);

CREATE VIRTUAL TABLE IF NOT EXISTS sources_fts USING fts5(
    source_id UNINDEXED,
    document_id UNINDEXED,
    title,
    excerpt,
    tokenize = 'unicode61 remove_diacritics 2'
);

CREATE TRIGGER IF NOT EXISTS trg_nodes_ai AFTER INSERT ON nodes BEGIN
    INSERT INTO nodes_fts(node_id, canonical_name, description, primary_domain)
    VALUES (NEW.id, NEW.canonical_name, NEW.description, NEW.primary_domain);
END;

CREATE TRIGGER IF NOT EXISTS trg_nodes_au AFTER UPDATE ON nodes BEGIN
    DELETE FROM nodes_fts WHERE node_id = OLD.id;
    INSERT INTO nodes_fts(node_id, canonical_name, description, primary_domain)
    VALUES (NEW.id, NEW.canonical_name, NEW.description, NEW.primary_domain);
END;

CREATE TRIGGER IF NOT EXISTS trg_nodes_ad AFTER DELETE ON nodes BEGIN
    DELETE FROM nodes_fts WHERE node_id = OLD.id;
END;

CREATE TRIGGER IF NOT EXISTS trg_aliases_ai AFTER INSERT ON aliases BEGIN
    INSERT INTO aliases_fts(alias_id, node_id, text, normalized_text, language)
    VALUES (NEW.id, NEW.node_id, NEW.text, NEW.normalized_text, NEW.language);
END;

CREATE TRIGGER IF NOT EXISTS trg_aliases_au AFTER UPDATE ON aliases BEGIN
    DELETE FROM aliases_fts WHERE alias_id = OLD.id;
    INSERT INTO aliases_fts(alias_id, node_id, text, normalized_text, language)
    VALUES (NEW.id, NEW.node_id, NEW.text, NEW.normalized_text, NEW.language);
END;

CREATE TRIGGER IF NOT EXISTS trg_aliases_ad AFTER DELETE ON aliases BEGIN
    DELETE FROM aliases_fts WHERE alias_id = OLD.id;
END;

CREATE TRIGGER IF NOT EXISTS trg_sources_ai AFTER INSERT ON sources WHEN NEW.excerpt IS NOT NULL BEGIN
    INSERT INTO sources_fts(source_id, document_id, title, excerpt)
    VALUES (NEW.id, COALESCE(NEW.document_id, ''), NEW.title, NEW.excerpt);
END;

CREATE TRIGGER IF NOT EXISTS trg_sources_ad AFTER DELETE ON sources BEGIN
    DELETE FROM sources_fts WHERE source_id = OLD.id;
END;
