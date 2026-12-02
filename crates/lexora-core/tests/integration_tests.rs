use lexora_core::{
    LexoraEngine, LibraryQuery, RelationType, SearchOptions, VerificationStatus,
};
use lopdf::{dictionary, content::{Content, Operation}, Document as PdfDoc, Object, Stream};
use std::path::Path;
use tempfile::tempdir;

/// Helper to create a real multi-page PDF file on disk using `lopdf` so we test
/// actual offline PDF parsing end-to-end without external fixtures.
fn write_sample_pdf(path: &Path, pages_text: &[&str]) {
    let mut doc = PdfDoc::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });
    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! {
            "F1" => font_id,
        },
    });

    let mut page_ids = Vec::new();
    for page_text in pages_text {
        let mut ops = vec![
            Operation::new("BT", vec![]),
            Operation::new("Tf", vec!["F1".into(), 12.into()]),
            Operation::new("Td", vec![50.into(), 750.into()]),
        ];
        for (idx, line) in page_text.lines().enumerate() {
            if idx > 0 {
                ops.push(Operation::new("Td", vec![0.into(), (-16).into()]));
            }
            ops.push(Operation::new("Tj", vec![Object::string_literal(line)]));
        }
        ops.push(Operation::new("ET", vec![]));

        let content = Content { operations: ops };
        let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "Contents" => content_id,
            "Resources" => resources_id,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        });
        page_ids.push(Object::Reference(page_id));
    }

    let pages = dictionary! {
        "Type" => "Pages",
        "Kids" => page_ids.clone(),
        "Count" => page_ids.len() as i64,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages));

    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);
    doc.compress();
    doc.save(path).expect("save sample PDF");
}

#[test]
fn test_default_packs_idempotent_and_multilingual_search() {
    let engine = LexoraEngine::open_in_memory().unwrap();
    let first = engine.load_default_packs().unwrap();
    assert_eq!(first.len(), 3);
    let stats_first = engine.stats().unwrap();
    assert!(stats_first.nodes >= 115);
    assert!(stats_first.integrity_ok);

    // Loading again must be idempotent (no duplicated nodes or edges)
    engine.load_default_packs().unwrap();
    let stats_second = engine.stats().unwrap();
    assert_eq!(stats_first.nodes, stats_second.nodes);
    assert_eq!(stats_first.edges, stats_second.edges);

    // 1. Acronym search -> Full name & Korean translation & related concepts
    let ecmp_hits = engine.search("ECMP", &SearchOptions::default()).unwrap();
    assert!(!ecmp_hits.is_empty());
    assert_eq!(ecmp_hits[0].canonical_name, "Equal-Cost Multi-Path");
    assert_eq!(ecmp_hits[0].acronym.as_deref(), Some("ECMP"));
    assert!(ecmp_hits[0]
        .top_translations
        .iter()
        .any(|t| t.text == "동일 비용 다중 경로"));
    assert!(ecmp_hits[0].related_preview.len() >= 4);

    // 2. Full name search resolves same concept
    let full_hits = engine
        .search("Equal-Cost Multi-Path", &SearchOptions::default())
        .unwrap();
    assert_eq!(full_hits[0].node_id, ecmp_hits[0].node_id);

    // 3. Korean translation reverse lookup -> RDMA
    let ko_hits = engine
        .search("원격 직접 메모리 접근", &SearchOptions::default())
        .unwrap();
    assert_eq!(ko_hits[0].canonical_name, "Remote Direct Memory Access");
    assert_eq!(ko_hits[0].detected_query_language, "ko");

    // 4. Migrated Medical starter pack across 4 languages (ko, en, ja, ru)
    for query in ["painkiller", "analgesic", "痛み止め", "обезболивающее"] {
        let hits = engine.search(query, &SearchOptions::default()).unwrap();
        assert!(
            !hits.is_empty() && hits[0].canonical_name == "진통제",
            "expected '진통제' for query '{query}', got {:?}",
            hits.first().map(|h| &h.canonical_name)
        );
        // Diverse top_translations must retain ko, en, ru, ja simultaneously for language filtering
        let langs: std::collections::HashSet<&str> = hits[0]
            .top_translations
            .iter()
            .map(|t| t.language.as_str())
            .collect();
        assert!(langs.contains("ko") && langs.contains("en") && langs.contains("ru"));
    }

    // 5. Zero-result partial keystrokes must NOT pollute recent_searches
    let empty_hits = engine.search("ㄱ", &SearchOptions::default()).unwrap();
    assert!(empty_hits.is_empty());
    let recent = engine.recent_searches(20).unwrap();
    assert!(!recent.iter().any(|h| h.query == "ㄱ"));
    assert!(recent.iter().any(|h| h.query == "ECMP"));
}

#[test]
fn test_polysemy_disambiguation_alignment_and_defendant() {
    let engine = LexoraEngine::open_in_memory().unwrap();
    engine.load_default_packs().unwrap();

    // Alignment has 4 distinct senses across domains (PRD FR-02)
    let hits = engine.search("Alignment", &SearchOptions::default()).unwrap();
    let alignment_domains: Vec<&str> = hits.iter().map(|h| h.primary_domain.as_str()).collect();
    assert!(alignment_domains.contains(&"AI / ML"));
    assert!(alignment_domains.contains(&"Business"));
    assert!(alignment_domains.contains(&"Engineering"));
    assert!(alignment_domains.contains(&"General"));
    assert!(hits[0].polysemy_count >= 4);

    // Filtering by domain surfaces the exact right sense first
    let biz_hits = engine
        .search(
            "Alignment",
            &SearchOptions {
                domain_filter: Some("Business".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(biz_hits[0].canonical_name, "Alignment (Business)");
    assert!(biz_hits[0]
        .top_translations
        .iter()
        .any(|t| t.text == "정합성"));

    // Legal polysemy from migrated pack: "defendant" -> both 피고인 (criminal) & 피고 (civil)
    let def_hits = engine.search("defendant", &SearchOptions::default()).unwrap();
    let names: Vec<&str> = def_hits.iter().map(|h| h.canonical_name.as_str()).collect();
    assert!(names.contains(&"피고인"));
    assert!(names.contains(&"피고"));
    assert!(def_hits[0].polysemy_count >= 2);
}

#[test]
fn test_user_preference_isolation_and_search_boost() {
    let engine = LexoraEngine::open_in_memory().unwrap();
    engine.load_default_packs().unwrap();

    let hits = engine.search("Deployment", &SearchOptions::default()).unwrap();
    let dep_id = hits[0].node_id.clone();

    // Set interpreter preferred translation ("전개")
    engine
        .set_preferred_translation(
            &dep_id,
            "ko",
            "전개",
            Some("Business"),
            Some("Presentation"),
            Some("인프라 확산 발표에서는 전개 선호"),
        )
        .unwrap();

    let detail = engine.get_concept_detail(&dep_id, false).unwrap();
    assert_eq!(detail.user_preferences.len(), 1);
    // First translation candidate must be UserPreferred
    assert!(detail.translations[0].is_user_preferred);
    assert_eq!(detail.translations[0].text, "전개");
    assert_eq!(
        detail.translations[0].verification_status,
        VerificationStatus::UserPreferred
    );
    // Official Verified translation ("배포") must remain intact & separate
    assert!(detail.translations.iter().any(|t| {
        t.text == "배포" && t.verification_status == VerificationStatus::Verified
    }));

    // Searching by user preference finds the concept and boosts it
    let pref_search = engine.search("전개", &SearchOptions::default()).unwrap();
    assert_eq!(pref_search[0].node_id, dep_id);
    assert_eq!(pref_search[0].preferred_translation.as_deref(), Some("전개"));
}

#[test]
fn test_graph_traversal_cycle_safe_and_core_relation_cap() {
    let engine = LexoraEngine::open_in_memory().unwrap();
    engine.load_default_packs().unwrap();

    let ecmp = engine.resolve_and_get_concept("ECMP", false).unwrap();
    assert!(!ecmp.relations_expanded);
    assert!(ecmp.related_concepts.len() <= 6);
    assert!(!ecmp.broader_concepts.is_empty());
    assert_eq!(ecmp.broader_concepts[0].canonical_name, "Routing Mechanism");
    assert_eq!(ecmp.broader_concepts[0].relation_type, RelationType::IsA);

    // 2-hop traversal must never duplicate nodes even across cyclic / symmetric edges
    let traversed = engine.traverse_graph(&ecmp.node.id, 3, 25).unwrap();
    let mut seen = std::collections::HashSet::new();
    for (_depth, rel) in &traversed {
        assert!(
            seen.insert(rel.node_id.clone()),
            "duplicate node in traversal: {}",
            rel.canonical_name
        );
        assert_ne!(rel.node_id, ecmp.node.id);
    }
    assert!(traversed.len() >= 5);

    // Graph snapshot prioritizes connected ontology nodes and preserves edges between them
    let snap = engine.get_graph_snapshot(Some("Networking"), 20).unwrap();
    assert!(snap.nodes.len() >= 5);
    assert!(!snap.edges.is_empty());
    assert!(snap.edges.iter().any(|e| e.relation_type == RelationType::IsA));
}

#[test]
fn test_offline_real_pdf_ingestion_resolution_and_safe_deletion() {
    let dir = tempdir().unwrap();
    let pdf_path = dir.path().join("datacenter_brief.pdf");
    write_sample_pdf(
        &pdf_path,
        &[
            "AI Cluster Networking Brief\n\
             In distributed training fabrics, Remote Direct Memory Access (RDMA) reduces latency.\n\
             Border Gateway Protocol (BGP) is a routing protocol used for exchanging routes between autonomous systems.",
            "Lossless Ethernet Design\n\
             Priority Flow Control (PFC) depends on Ethernet framing to prevent packet drops.\n\
             Zero Trust Architecture (ZTA) is a security model requiring continuous verification.",
        ],
    );

    let mut engine = LexoraEngine::open_in_memory().unwrap();
    engine.load_default_packs().unwrap();
    let rdma_before = engine.resolve_and_get_concept("RDMA", false).unwrap();
    let nodes_before = engine.stats().unwrap().nodes;

    // 1. Ingest real PDF 100% offline
    let report = engine
        .ingest_file(&pdf_path, Some("AI Cluster Brief"))
        .unwrap();
    assert_eq!(report.document.page_count, 2);
    assert_eq!(report.document.status, "completed");
    assert!(!report.skipped_duplicate_document);
    assert!(report.existing_nodes_linked >= 1, "expected RDMA to link to existing node, report={report:?}");
    assert!(
        report.new_nodes_created >= 3,
        "expected BGP, PFC, ZTA to be created, got report={report:?}"
    );

    // 2. Existing RDMA was NOT duplicated, and now has the PDF Page 1 excerpt attached!
    let rdma_after = engine.resolve_and_get_concept("RDMA", false).unwrap();
    assert_eq!(rdma_before.node.id, rdma_after.node.id);
    assert!(rdma_after
        .sources
        .iter()
        .any(|s| s.document_id.as_deref() == Some(report.document.id.as_str())));

    // 3. Newly extracted acronym & full name are immediately searchable offline!
    let bgp_hits = engine.search("BGP", &SearchOptions::default()).unwrap();
    assert!(!bgp_hits.is_empty());
    assert_eq!(bgp_hits[0].canonical_name, "Border Gateway Protocol");
    assert_eq!(bgp_hits[0].verification_status, VerificationStatus::SourceDerived);

    let zta_hits = engine.search("ZTA", &SearchOptions::default()).unwrap();
    assert!(!zta_hits.is_empty());
    assert_eq!(zta_hits[0].canonical_name, "Zero Trust Architecture");
    assert_eq!(zta_hits[0].primary_domain, "Cybersecurity");

    // 4. Library document filter surfaces extracted concepts
    let doc_lib = engine
        .query_library(&LibraryQuery {
            only_document_extracted: true,
            ..Default::default()
        })
        .unwrap();
    assert!(doc_lib.iter().any(|i| i.canonical_name == "Border Gateway Protocol"));

    // 5. Re-ingesting identical PDF skips duplicate work via SHA-256
    let dup_report = engine
        .ingest_file(&pdf_path, Some("AI Cluster Brief"))
        .unwrap();
    assert!(dup_report.skipped_duplicate_document);

    // 6. Deleting document prunes document-exclusive nodes (BGP/PFC/ZTA) while preserving Verified RDMA
    let (pruned_nodes, _pruned_edges) = engine.delete_document(&report.document.id).unwrap();
    assert!(pruned_nodes >= 3);

    let bgp_after = engine.search("Border Gateway Protocol", &SearchOptions::default()).unwrap();
    assert!(bgp_after.is_empty(), "document-exclusive BGP node should have been pruned");

    let rdma_post_delete = engine.resolve_and_get_concept("RDMA", false).unwrap();
    assert_eq!(rdma_post_delete.node.verification_status, VerificationStatus::Verified);
    assert!(
        !rdma_post_delete
            .sources
            .iter()
            .any(|s| s.document_id.as_deref() == Some(report.document.id.as_str())),
        "deleted document evidence must be removed from RDMA"
    );
    assert_eq!(engine.stats().unwrap().nodes, nodes_before);
}

#[test]
fn test_conservative_entity_resolution_guards_against_cross_domain_false_merge() {
    let dir = tempdir().unwrap();
    let txt_path = dir.path().join("finance_memo.txt");
    std::fs::write(
        &txt_path,
        "Finance Strategy Memo.\n\
         Alignment is a financial liquidity and bond yield synchronization policy across equity funds.\n",
    )
    .unwrap();

    let engine = LexoraEngine::open_in_memory().unwrap();
    engine.load_default_packs().unwrap();
    let ai_alignment_before = engine
        .search(
            "Alignment",
            &SearchOptions {
                domain_filter: Some("AI / ML".into()),
                ..Default::default()
            },
        )
        .unwrap()[0]
        .clone();

    engine.ingest_file(&txt_path, Some("Finance Memo")).unwrap();

    // AI Alignment must NOT be corrupted by the Finance document
    let ai_after = engine
        .get_concept_detail(&ai_alignment_before.node_id, false)
        .unwrap();
    assert_eq!(ai_after.node.primary_domain, "AI / ML");
    assert!(!ai_after.node.description.contains("bond yield"));

    // Finance sense exists separately
    let fin_hits = engine
        .search(
            "Alignment",
            &SearchOptions {
                domain_filter: Some("Finance".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert!(
        !fin_hits.is_empty() && fin_hits[0].primary_domain == "Finance",
        "expected separate Finance Alignment sense, got {fin_hits:?}"
    );
}

#[test]
fn test_portable_backup_verify_tamper_detection_and_atomic_restore() {
    let dir = tempdir().unwrap();
    let db1_path = dir.path().join("device_a.db");
    let db2_path = dir.path().join("device_b.db");
    let backup_path = dir.path().join("icloud_drive_lexora.lexora-backup.json");
    let tampered_path = dir.path().join("tampered.lexora-backup.json");
    let snapshot_path = dir.path().join("snapshot.db");

    // Populate Device A
    let engine_a = LexoraEngine::open(&db1_path).unwrap();
    engine_a.load_default_packs().unwrap();
    let ecmp = engine_a.resolve_and_get_concept("ECMP", false).unwrap();
    engine_a
        .set_preferred_translation(&ecmp.node.id, "ko", "동일비용 다중경로(ECMP)", None, None, None)
        .unwrap();
    let stats_a = engine_a.stats().unwrap();

    // Export portable backup bundle (for iCloud Drive / Google Drive)
    let manifest = engine_a.export_backup(&backup_path).unwrap();
    assert_eq!(manifest.counts.nodes, stats_a.nodes);
    assert_eq!(manifest.counts.user_preferences, 1);

    // Verify clean backup
    let verified = engine_a.verify_backup(&backup_path).unwrap();
    assert_eq!(verified.sha256, manifest.sha256);

    // Tamper detection must fail SHA-256 verification
    let raw = std::fs::read_to_string(&backup_path).unwrap();
    let tampered = raw.replacen("Equal-Cost Multi-Path", "Tampered Concept Name", 1);
    std::fs::write(&tampered_path, tampered).unwrap();
    assert!(engine_a.verify_backup(&tampered_path).is_err());

    // Restore onto fresh Device B database
    let mut engine_b = LexoraEngine::open(&db2_path).unwrap();
    assert_eq!(engine_b.stats().unwrap().nodes, 0);
    engine_b.restore_backup(&backup_path).unwrap();

    let stats_b = engine_b.stats().unwrap();
    assert_eq!(stats_b.nodes, stats_a.nodes);
    assert_eq!(stats_b.edges, stats_a.edges);
    assert_eq!(stats_b.user_preferences, 1);
    assert!(stats_b.integrity_ok);

    // FTS5 and preferences work immediately on restored Device B
    let hits = engine_b.search("ECMP", &SearchOptions::default()).unwrap();
    assert_eq!(
        hits[0].preferred_translation.as_deref(),
        Some("동일비용 다중경로(ECMP)")
    );

    // SQLite binary snapshot also valid
    engine_a.export_sqlite_snapshot(&snapshot_path).unwrap();
    let snap_engine = LexoraEngine::open(&snapshot_path).unwrap();
    assert!(snap_engine.check_integrity().unwrap());
    assert_eq!(snap_engine.stats().unwrap().nodes, stats_a.nodes);
}

#[test]
fn test_search_latency_meets_prd_p95_budget() {
    let engine = LexoraEngine::open_in_memory().unwrap();
    engine.load_default_packs().unwrap();

    let queries = [
        "ECMP",
        "RDMA",
        "Alignment",
        "defendant",
        "painkiller",
        "진통제",
        "피고인",
        "라우팅",
        "수렴",
        "양성 종양",
    ];

    let mut timings_ms = Vec::new();
    for _ in 0..10 {
        for q in queries {
            let start = std::time::Instant::now();
            let _ = engine
                .search(
                    q,
                    &SearchOptions {
                        record_history: false,
                        ..Default::default()
                    },
                )
                .unwrap();
            timings_ms.push(start.elapsed().as_secs_f64() * 1000.0);
        }
    }

    timings_ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let p95 = timings_ms[(timings_ms.len() * 95) / 100];
    assert!(
        p95 < 100.0,
        "expected P95 search latency < 100ms (PRD §12.1), got {p95:.2} ms"
    );
}
