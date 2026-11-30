# LEXORA — Rust Core Engine Detailed Design Specification

**Version:** 0.1.0  
**Architecture:** Local-first iOS (SwiftUI) + Rust Core Engine (UniFFI) + SQLite FTS5  
**Backup Model:** Local-only primary storage with portable file-based backup & restore (iCloud Drive / Google Drive via iOS Files / Document Picker; zero cloud DB dependency)

---

## 1. Domain-Driven Design (DDD) Architecture

LEXORA separates presentation (SwiftUI / CLI) from knowledge processing (`lexora-core`) via an explicit boundary (`lexora-ffi` over UniFFI).

```text
┌──────────────────────────────────────────────────────────────────────┐
│  Presentation Layer                                                  │
│  ├── ios/LexoraApp (SwiftUI: Lookup, Concept Detail, Library, Docs)  │
│  └── crates/lexora-cli (CLI & Interactive REPL for Phase 0 testing)  │
├──────────────────────────────────────────────────────────────────────┤
│  FFI Boundary: crates/lexora-ffi (UniFFI proc-macros -> Swift)       │
├──────────────────────────────────────────────────────────────────────┤
│  Core Engine: crates/lexora-core                                     │
│  ├── ontology    : Schema loader, node/domain/relation validation    │
│  ├── normalize   : Unicode NFKC, language ID, string similarity      │
│  ├── storage     : SQLite + FTS5 repository, migrations, integrity   │
│  ├── search      : Exact / Alias / Acronym / FTS5 + weighted ranking │
│  ├── graph       : Cycle-safe traversal, top 5–8 core neighbors      │
│  ├── preference  : Interpreter preferred translations (isolated)     │
│  ├── ingest      : 100% offline PDF/TXT extraction + resolution      │
│  ├── pack        : Idempotent Knowledge Pack JSON importer           │
│  └── backup      : Portable SHA-256 JSON bundle & SQLite snapshots   │
└──────────────────────────────────────────────────────────────────────┘
```

### Bounded Contexts & Invariants

1. **Ontology Context (`ontology`)**
   - Single source of truth for allowed `NodeType` (12 types), `Domain` (15 built-in + extensible), `ContextType`, and `RelationType` (10 canonical relations with priority and symmetry metadata).
   - **Invariant:** No edge may be created with an unregistered `RelationType`.
2. **Knowledge Graph Context (`graph`, `storage`)**
   - Concept-centric graph: a `Node` represents a *disambiguated sense/concept* (e.g., `Alignment (AI)` vs `Alignment (Business)`), while `Alias` holds multilingual lexical forms, synonyms, acronyms, and translations attached to that concept.
   - **Invariant (Polysemy Safety):** Identical lexical forms in different domains (e.g., `Alignment` in `AI / ML` vs `Business`, or `defendant` in Criminal `피고인` vs Civil `피고`) MUST remain separate `Node` rows linked via `CONTRASTS_WITH` or separate `Alias` rows—never collapsed into a single ambiguous node.
3. **Provenance & Confidence Context (`knowledge_evidence`, `sources`)**
   - Every node and edge can be backed by multiple `Source` rows via `knowledge_evidence`.
   - `VerificationStatus` strictly separates `Verified`, `SourceDerived`, `Inferred`, `UserPreferred`, and `Unverified`.
   - **Invariant:** Automated offline extraction never writes `Verified`; it writes `SourceDerived` (for explicit document terms/acronyms) or `Inferred` (for heuristic relations).
4. **Interpreter Preference Context (`preference`)**
   - Stored in a dedicated `user_preferences` table referencing `(node_id, language, domain, situation)`.
   - **Invariant:** Setting a personal preferred translation never overwrites or mutates `Verified` pack translations or document excerpts.
5. **Local Backup Context (`backup`)**
   - Zero live cloud database or login required.
   - Exports either:
     1. **Portable Bundle (`.lexora-backup.json`)**: Canonical JSON snapshot of all tables + schema version + SHA-256 content digest. Safe to save to **iCloud Drive** or **Google Drive** via iOS Files / `fileExporter` and restore on any device.
     2. **Consistent SQLite Snapshot (`.lexora.db`)**: Produced via SQLite `VACUUM INTO` and validated via `PRAGMA integrity_check`.

---

## 2. SQLite + FTS5 Physical Schema

All tables live inside a single local SQLite file configured with:
- `PRAGMA foreign_keys = ON;`
- `PRAGMA journal_mode = WAL;`
- `PRAGMA synchronous = NORMAL;`
- `PRAGMA busy_timeout = 5000;`

### Core Tables

| Table | Purpose | Key Columns & Constraints |
| --- | --- | --- |
| `schema_migrations` | Ordered schema versioning | `version INTEGER PRIMARY KEY`, `applied_at TEXT` |
| `nodes` | Canonical concept units | `id TEXT PK`, `canonical_name`, `normalized_name`, `node_type`, `description`, `primary_domain`, `secondary_domains_json`, `verification_status`, `metadata_json`, `pack_key` (optional idempotency key) |
| `aliases` | Multilingual expressions, acronyms, synonyms, translations | `id TEXT PK`, `node_id FK`, `text`, `normalized_text`, `language`, `alias_type`, `confidence`, `note`, `verification_status` — UNIQUE`(node_id, normalized_text, language, alias_type)` |
| `edges` | Typed ontology relations | `id TEXT PK`, `source_node_id FK`, `relation_type`, `target_node_id FK`, `confidence`, `verification_status`, `note`, `metadata_json` — UNIQUE`(source_node_id, relation_type, target_node_id)` |
| `contexts` | Reusable domain + situation contexts | `id TEXT PK`, `domain`, `situation`, `description` — UNIQUE`(domain, situation)` |
| `contextual_terms` | Context-specific translation candidates | `id TEXT PK`, `node_id FK`, `context_id FK`, `language`, `expression`, `register`, `confidence`, `note`, `verification_status` |
| `documents` | Imported PDF/TXT/MD metadata | `id TEXT PK`, `title`, `file_name`, `file_hash UNIQUE`, `mime_type`, `page_count`, `status`, `error_message`, `extracted_term_count`, `created_at`, `updated_at` |
| `ingestion_jobs` | Resumable/interruptible pipeline state (FR-05-10) | `id TEXT PK`, `document_id FK`, `status`, `current_page`, `total_pages`, `processed_chunks`, `error_message`, `updated_at` |
| `sources` | Provenance records (Packs, PDFs, Glossaries, Examples) | `id TEXT PK`, `source_type`, `title`, `document_id FK NULL`, `location`, `excerpt`, `translation`, `situation`, `verification_status` |
| `knowledge_evidence` | Many-to-many link `(target_kind, target_id) -> source_id` | `id TEXT PK`, `target_kind IN ('node','edge')`, `target_id`, `source_id FK`, `confidence`, `created_at` |
| `user_preferences` | Interpreter's preferred translation per concept/context | `id TEXT PK`, `node_id FK`, `language`, `preferred_text`, `domain`, `situation`, `note`, `updated_at` — UNIQUE`(node_id, language, domain, situation)` |
| `search_history` | Local recent searches (FR-01-08) | `id TEXT PK`, `query`, `detected_language`, `domain_filter`, `result_count`, `searched_at` |

### Full-Text Search (FTS5) Virtual Tables

1. `nodes_fts (node_id UNINDEXED, canonical_name, description, primary_domain)` — `tokenize = 'unicode61 remove_diacritics 2'`
2. `aliases_fts (alias_id UNINDEXED, node_id UNINDEXED, text, normalized_text, language UNINDEXED)` — `tokenize = 'unicode61 remove_diacritics 2'`
3. `sources_fts (source_id UNINDEXED, document_id UNINDEXED, title, excerpt)` — enables fast offline sentence/excerpt lookup inside imported PDFs.

Triggers keep FTS5 indexes atomically synchronized on `INSERT`, `UPDATE`, and `DELETE`, supplemented by explicit `rebuild_fts_index()` support for corruption recovery (NFR 12.3).

---

## 3. Search Engine & Weighted Ranking Formula

### Multi-Stage Retrieval Pipeline

1. **Query Analysis (`normalize.rs`)**
   - Unicode NFKC normalization, case folding, whitespace collapse, punctuation stripping for comparison (`Equal-Cost Multi-Path` → `equal cost multi path`; `ECMP` → `ecmp`).
   - Automatic script-based language detection (`ko`, `ja`, `ru`, `zh`, `ar`, `en`).
2. **Candidate Generation (Offline, < 10ms typical)**
   - **Exact Canonical Match**: `nodes.normalized_name = :norm`
   - **Exact Alias / Acronym Match**: `aliases.normalized_text = :norm` (handles `ECMP` ↔ `Equal-Cost Multi-Path`, `피고인` ↔ `defendant`, `RDMA` ↔ `원격 직접 메모리 접근`)
   - **Prefix & Substring Match**: fast index-backed prefix/substring scan for instant keystroke-by-keystroke autocomplete (important for Korean/Japanese/Russian where FTS5 unicode61 word boundaries may not split compound Hangul/Kanji stems)
   - **FTS5 Match**: `aliases_fts` and `nodes_fts` BM25 match across descriptions & multi-word phrases
   - **Document Excerpt Match**: `sources_fts` matches surfaced when query matches ingested meeting material
3. **Weighted Ranking Score (PRD §11.2)**

$$
S = w_e E + w_a A + w_d D + w_c C + w_u U + w_r R + w_f F
$$

| Term | Signal | Default Weight | Description |
| --- | --- | --- | --- |
| $E$ | Exact Match | `1.00` | Exact canonical name or exact acronym match |
| $A$ | Alias Match | `0.88` | Exact multilingual alias/translation match (prefix = `0.60`, substring = `0.45`) |
| $D$ | Domain Match | `0.30` | Active domain filter or inferred query domain matches `primary_domain` (`1.0`) or `secondary_domains` (`0.6`) |
| $C$ | Context Match | `0.25` | Active situation/context filter matches a `contextual_terms` entry |
| $U$ | User Preference | `0.20` | Interpreter has an explicit `user_preferences` record for this concept |
| $R$ | Source Reliability | `0.15` | `Verified` = `1.0`, `UserPreferred` = `0.95`, `SourceDerived` = `0.80`, `Inferred` = `0.55`, `Unverified` = `0.35` |
| $F$ | FTS5 Relevance | `0.35` | Normalized BM25 score when matched via full-text search |

4. **Polysemy Preservation**
   - When multiple distinct `Node` records match the exact same query (e.g., `Alignment` → `AI / ML`, `Business`, `Engineering`, `General`; `defendant` → `피고인` vs `피고`), all senses are surfaced with explicit domain badges and distinct summaries so the interpreter never receives an over-confident wrong single answer.

---

## 4. Graph Traversal Algorithm (`graph.rs`)

- **Cycle-Safe & Duplicate-Safe Bounded BFS**: Maintains a `HashSet<String>` of visited `node_id`s and a canonical undirected pair guard for symmetric relations (`CONTRASTS_WITH`, `RELATED_TO`, `TRANSLATED_AS`).
- **Default Card Budget (PRD §7.3 & §8.2)**:
  - Concept Detail exposes the top **6** (configurable 5–8) highest-priority related concepts by default to minimize cognitive load during live interpretation.
  - Priority score per incident edge:
    $$\text{EdgePriority} = \text{relation\_priority}(r) / 100 \times 0.45 + \text{confidence} \times 0.35 + \text{verification\_weight} \times 0.20$$
  - `expand = true` returns the complete neighborhood (and supports 2-hop exploration with cycle guards).
- **Hierarchy Separation**: `IS_A` and `PART_OF` edges are additionally grouped into explicit **Broader / Parent** and **Narrower / Child** sections in `ConceptDetail`.

---

## 5. Offline Knowledge Construction & Conservative Entity Resolution (`ingest/`)

### Pipeline Architecture (100% Offline Default + Future AI Hook)

```text
PDF / TXT / MD File
   │
   ▼  [1. Extraction: pdf.rs]
Page-tagged text blocks (pdf-extract + lopdf fallback; resumable cursor in ingestion_jobs)
   │
   ▼  [2. Offline NLP Extraction: extractor.rs]
- Acronym ↔ Full-name pairs:  "Equal-Cost Multi-Path (ECMP)", "RDMA (Remote Direct Memory Access)", "대규모 언어 모델(LLM)"
- Inline definitions:         "X is a/an ...", "X refers to ...", "X란 ...이다", "X는 ...을 의미한다"
- Domain technical terms:     Multi-word capitalized noun phrases & known glossary/ontology terms
- Relation candidates:        ABBREVIATION_OF, IS_A (from definition head), USED_FOR, RELATED_TO (sentence co-occurrence)
- [Optional Trait Hook]:      trait KnowledgeEnricher (NoopEnricher by default; future optional SLM/API plug-in)
   │
   ▼  [3. Conservative Entity Resolution: resolver.rs]
Evaluate candidate against existing graph (see Merge Policy below)
   │
   ▼  [4. Graph Integration & Provenance]
Insert/link Node, Alias, Edge, Source(page, excerpt), KnowledgeEvidence
```

### Conservative Entity Resolution & Merge Policy (PRD §10.3)

To maintain a **< 1% false-merge rate**:

| Match Condition | Action | Rationale |
| --- | --- | --- |
| Exact normalized `canonical_name` AND compatible `node_type` AND (same `primary_domain` OR one is `General`) | **Auto-Merge** (reuse existing node, add new `Source` & `KnowledgeEvidence`, append new aliases) | High precision match; preserves existing verified metadata |
| Exact `ACRONYM` alias match AND same `primary_domain` (or full-name token initials match acronym) | **Auto-Merge** | Connects e.g. `RDMA` in a new PDF directly to existing `Remote Direct Memory Access` node |
| Exact alias match BUT **different non-General domain** (e.g., `Alignment` in a Business PDF vs existing `Alignment (AI)`) | **Do NOT Merge** → create separate disambiguated node (`Alignment (Business)`) + low-confidence `Inferred` `CONTRASTS_WITH` link | Prevents corrupting polysemous concepts |
| High string similarity (`>= 0.85`) without exact canonical/acronym match | **Do NOT Auto-Merge** → create separate node + `Inferred` `RELATED_TO` candidate edge | Avoids collapsing distinct terms (e.g., `피고` vs `피고인`, `양성 종양` vs `양성 반응`) |
| Unverified co-occurrence relation | Store with `verification_status = Inferred` and capped confidence `<= 0.65` | Keeps verified ontology distinct from heuristic guesses |

### Safe Document Deletion (FR-05-08)

Deleting a `document_id` executes inside a single SQLite transaction:
1. Deletes `knowledge_evidence` referencing any `source` owned by `document_id`.
2. Deletes `sources` and `ingestion_jobs` owned by `document_id`, and deletes the `documents` row.
3. Prunes ONLY `edges` and `nodes` whose `verification_status != 'Verified'` AND that now have **zero** remaining `knowledge_evidence` rows and **zero** `user_preferences`.
4. Pre-existing verified concepts (e.g., `RDMA` from a Knowledge Pack) remain completely intact, with only that deleted document's excerpt removed.

---

## 6. Local-First Backup & Restore (iCloud Drive / Google Drive)

Rather than synchronizing through a remote database server, LEXORA uses **file-based portable backups**:

1. **Export (`export_backup_json` / `export_sqlite_snapshot`)**
   - Serializes the full local knowledge graph, documents metadata, sources, evidence, user preferences, and search history into a self-contained `.lexora-backup.json` file with:
     - `format_version`: `"1.0"`
     - `schema_version`: integer
     - `exported_at`: RFC3339 UTC timestamp
     - `stats`: node/alias/edge/document/preference counts
     - `sha256`: SHA-256 hex digest over canonical payload bytes
   - On iOS, SwiftUI hands this file to the native `.fileExporter` / `UIDocumentPickerViewController` so the interpreter can save directly into **iCloud Drive**, **Google Drive** (via the iOS Files provider), or local Files with one tap—zero backend credentials or OAuth servers required.
2. **Verify (`verify_backup_json`)**
   - Recomputes the SHA-256 checksum and validates schema compatibility before touching the active database.
3. **Atomic Restore (`restore_backup_json`)**
   - Verifies integrity first, then restores all records inside a single SQLite transaction (`BEGIN IMMEDIATE ... COMMIT`) and rebuilds FTS5 indexes, guaranteeing either 100% atomic recovery or zero partial corruption.

---

## 7. UniFFI Swift API Surface (`crates/lexora-ffi`)

`lexora-ffi` exposes a single thread-safe `LexoraCore` UniFFI object (`Mutex<LexoraEngine>`):

```swift
// Generated via UniFFI from crates/lexora-ffi
let core = try LexoraCore.open(dbPath: localDbUrl.path)
try core.loadDefaultPacks()

// Instant Lookup (FR-01, FR-02)
let results: [FfiSearchHit] = try core.search(
    query: "ECMP",
    domainFilter: nil,
    contextFilter: nil,
    limit: 20
)

// Concept Detail & Graph Exploration (FR-03, FR-06, FR-07)
let detail: FfiConceptDetail = try core.getConceptDetail(
    nodeId: results[0].nodeId,
    expandRelations: false
)

// Interpreter Preference (FR-06)
try core.setPreferredTranslation(
    nodeId: detail.node.id,
    language: "ko",
    preferredText: "정합성",
    domain: "Business",
    situation: "Business Meeting",
    note: nil
)

// Local Offline PDF Ingestion (FR-04, FR-05)
let report: FfiIngestionReport = try core.ingestFile(
    filePath: pdfUrl.path,
    title: "Q4 Architecture Brief"
)

// iCloud Drive / Google Drive File Backup & Restore
let manifest: FfiBackupManifest = try core.exportBackup(outputPath: tmpUrl.path)
try core.restoreBackup(inputPath: pickedUrl.path)
```
