# PRD — LEXORA (Local-first Interpreter Knowledge Assistant)

**Document Version:** v0.1 (2026.11)  
**Platform Direction:** iPhone-first Native SwiftUI + Rust Core Engine (UniFFI) + SQLite FTS5  
**Data & Backup Model:** 100% Local-first & Offline-capable; file-based backup & restore via iCloud Drive / Google Drive (zero live cloud database dependency)

---

## 1. Product Vision & Principles

> **The interpreter thinks. The system connects.**

LEXORA builds and maintains a local knowledge graph & ontology directly on the interpreter's device so they can look up technical terms, acronyms, polysemous meanings, context-aware translations, and concept relationships in milliseconds without manual database curation.

### Core Principles
1. **Zero-Input** — Users search, import documents, open results, and optionally tap preferred translations; they are never asked to manually build nodes, wire graph edges, or categorize glossaries.
2. **Zero-Classification** — Domains, node types, and languages are inferred automatically via ontology rules and offline NLP.
3. **Zero-Linking** — Concept relationships are linked automatically with explicit confidence & provenance.
4. **Local-first** — Search, graph traversal, and PDF ingestion execute 100% locally offline. Backup/restore uses portable files exported to iCloud Drive / Google Drive.
5. **Low Cognitive Load** — Lookup-first UX; compact concept cards showing top 5–8 core relationships instead of cluttered graph visualizations.
6. **Evidence-aware** — Clearly distinguishes `Verified`, `SourceDerived`, `Inferred`, `UserPreferred`, and `Unverified` knowledge.

---

## 2. Information Architecture (5 Core Screens)

1. **Lookup** (Default home screen): Single search bar, instant results, recent searches, polysemy badges, concise definition & translation candidates, quick related concepts.
2. **Concept Detail**: Canonical term, multilingual aliases, definition, domain, context-aware translation candidates, 1-tap interpreter preference, parent/child hierarchy, core 5–8 related concepts (expandable), provenance sources & confidence.
3. **Library**: Read-focused explorer of auto-accumulated knowledge (recent concepts, preferred terms, by domain, document-extracted concepts).
4. **Documents**: PDF import, local offline ingestion status (resumable), extracted term count, discovered concepts, safe document deletion with orphan cleanup.
5. **Settings**: Language preferences, iCloud Drive / Google Drive portable backup export & restore, SQLite integrity check, built-in Knowledge Pack management, privacy info.

---

## 3. Core Functional Requirements (MVP)

- **FR-01 Universal Lookup**: Instant offline search (< 100ms exact/alias, < 500ms UI) supporting automatic language detection, Exact / Alias / Acronym ↔ Full-name / FTS5 match, polysemy separation, and local search history.
- **FR-02 Context-aware Terminology**: Multi-domain sense disambiguation (e.g., `Alignment` in AI/ML vs Business vs Engineering vs General; `defendant` in Criminal `피고인` vs Civil `피고`) with contextual translation candidates.
- **FR-03 Concept Graph Exploration**: Typed ontology relations (`IS_A`, `PART_OF`, `RELATED_TO`, `DEPENDS_ON`, `USED_FOR`, `ABBREVIATION_OF`, `TRANSLATED_AS`, `CONTRASTS_WITH`, `APPLIES_IN`, `CAUSES`), cycle-safe traversal, default 5–8 core neighbors with expansion.
- **FR-04 Automatic Knowledge Graph Construction**: Offline extraction → normalization → conservative entity resolution (< 1% false-merge policy) → ontology mapping → graph integration → evidence linking. (Optional AI enricher hook cleanly decoupled for future opt-in.)
- **FR-05 Document Ingestion**: 100% offline local PDF parsing & term/acronym/definition extraction, resumable ingestion jobs, source page/excerpt preservation, and safe document deletion.
- **FR-06 Translation Candidate & Interpreter Preference**: Personal preferred translations stored separately from official/verified translations and boosted in search ranking.
- **FR-07 Provenance & Confidence**: Multi-source `KnowledgeEvidence` linking every concept and edge to its origin (`LocalKnowledgePack`, `UserDocument`, `OfficialDocument`, `Glossary`, `UserPreference`, etc.) and verification status.

---

## 4. Roadmap & Build Order

1. **Phase 0 (Current Milestone)**: Rust Core Engine (`lexora-core`), SQLite + FTS5 schema, Ontology Schema, Knowledge Packs (IT/Networking/AI + migrated Medical & Legal multilingual packs), Offline PDF Ingestion, Portable Backup/Restore, CLI + REPL, UniFFI Swift bindings, and SwiftUI app blueprint.
2. **Phase 1**: Full iOS SwiftUI app build in Xcode linking `LexoraCore.xcframework` + iCloud Drive / Google Drive Files integration.
3. **Phase 2**: Enhanced on-device NLP extraction, DOCX/PPTX support, document briefing.
4. **Phase 3**: Optional on-device embeddings (Semantic Search) & optional BYOK/local SLM enricher.
5. **Phase 4**: Real-time live speech terminology assistance (on-device ASR).

See [RUST_CORE_DESIGN.md](RUST_CORE_DESIGN.md) for the complete technical architecture, database DDL, ranking math, merge policy, and UniFFI interface.
