use clap::{Parser, Subcommand};
use lexora_core::{LexoraEngine, LibraryQuery, SearchOptions};
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "lexora",
    version,
    about = "LEXORA — Local-first Interpreter Knowledge Assistant (Phase 0 Core Engine CLI)"
)]
struct Cli {
    /// Path to local SQLite database file
    #[arg(long, global = true, default_value = "lexora.db")]
    db: PathBuf,

    /// Emit machine-readable JSON output
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize local database and load built-in Knowledge Packs (IT/Networking/AI, Medical, Legal)
    Init,

    /// Universal Lookup: instant offline search across terms, acronyms, multilingual aliases, and docs
    Search {
        /// Search term, acronym, phrase, or translation
        query: String,
        /// Optional domain filter (e.g., Networking, "AI / ML", Business, Medicine, Law)
        #[arg(short, long)]
        domain: Option<String>,
        /// Optional context/situation filter (e.g., "Technical Meeting", "환자 설명", "법정")
        #[arg(short, long)]
        context: Option<String>,
        /// Optional language filter (e.g., ko, en, ja, ru)
        #[arg(short, long)]
        lang: Option<String>,
        /// Max results to display
        #[arg(short = 'n', long, default_value_t = 10)]
        limit: usize,
    },

    /// Inspect full Concept Detail (aliases, context translations, preferences, relations, provenance)
    Concept {
        /// Concept UUID or term/acronym query
        id_or_query: String,
        /// Expand all relations instead of default top 6 core relations
        #[arg(long)]
        expand: bool,
    },

    /// Ingest a PDF, TXT, or Markdown document 100% offline to build/link local knowledge
    Ingest {
        /// Path to PDF / TXT / MD document
        file: PathBuf,
        /// Optional document title override
        #[arg(short, long)]
        title: Option<String>,
    },

    /// Import an external LEXORA JSON Knowledge Pack
    Pack {
        /// Path to Knowledge Pack JSON file
        file: PathBuf,
    },

    /// Manage imported documents (list, inspect concepts, delete with orphan cleanup)
    Docs {
        #[command(subcommand)]
        action: DocsAction,
    },

    /// Save an interpreter's personal preferred translation (never overwrites Verified sources)
    Prefer {
        /// Concept UUID or name/acronym
        concept: String,
        /// Target language code (e.g., ko, en, ja, ru)
        lang: String,
        /// Preferred translation expression
        translation: String,
        /// Optional domain scope
        #[arg(short, long)]
        domain: Option<String>,
        /// Optional situation/context scope
        #[arg(short, long)]
        situation: Option<String>,
        /// Optional personal nuance note
        #[arg(short, long)]
        note: Option<String>,
    },

    /// Browse auto-accumulated Library (by domain, preferred, or document-extracted)
    Library {
        #[arg(short, long)]
        domain: Option<String>,
        #[arg(long)]
        preferred: bool,
        #[arg(long)]
        from_docs: bool,
        #[arg(short = 'n', long, default_value_t = 30)]
        limit: usize,
    },

    /// Portable local backup & restore (for saving to iCloud Drive or Google Drive)
    Backup {
        #[command(subcommand)]
        action: BackupAction,
    },

    /// Show database statistics, domain distribution, and integrity check
    Stats,

    /// Launch fast interactive Lookup REPL
    Repl,
}

#[derive(Subcommand)]
enum DocsAction {
    List,
    Show { document_id: String },
    Delete { document_id: String },
}

#[derive(Subcommand)]
enum BackupAction {
    /// Export SHA-256 verified portable JSON backup (.lexora-backup.json)
    Export { output: PathBuf },
    /// Verify a backup bundle without modifying the local database
    Verify { input: PathBuf },
    /// Atomically restore from a verified backup bundle
    Restore { input: PathBuf },
    /// Export compacted SQLite binary snapshot via VACUUM INTO
    Snapshot { output: PathBuf },
}

fn main() {
    if let Err(err) = run() {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let mut engine = LexoraEngine::open(&cli.db)?;

    match cli.command {
        Commands::Init => {
            let summaries = engine.load_default_packs()?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&summaries)?);
            } else {
                println!("LEXORA initialized at {}", cli.db.display());
                for s in summaries {
                    println!(
                        "  ✓ {} [{}]: {} concepts, {} aliases, {} relations, {} contexts, {} examples",
                        s.title,
                        s.pack_id,
                        s.nodes_imported,
                        s.aliases_imported,
                        s.edges_imported,
                        s.contextual_terms_imported,
                        s.examples_imported
                    );
                }
            }
        }

        Commands::Search {
            query,
            domain,
            context,
            lang,
            limit,
        } => {
            let start = std::time::Instant::now();
            let hits = engine.search(
                &query,
                &SearchOptions {
                    domain_filter: domain,
                    context_filter: context,
                    language_filter: lang,
                    limit,
                    record_history: true,
                },
            )?;
            let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;

            if cli.json {
                println!("{}", serde_json::to_string_pretty(&hits)?);
            } else {
                print_search_hits(&query, &hits, elapsed_ms);
            }
        }

        Commands::Concept {
            id_or_query,
            expand,
        } => {
            let detail = engine.resolve_and_get_concept(&id_or_query, expand)?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&detail)?);
            } else {
                print_concept_detail(&detail);
            }
        }

        Commands::Ingest { file, title } => {
            let start = std::time::Instant::now();
            let report = engine.ingest_file(&file, title.as_deref())?;
            let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;

            if cli.json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!(
                    "Document: {} ({} pages) [{}]",
                    report.document.title, report.document.page_count, report.document.status
                );
                if report.skipped_duplicate_document {
                    println!("  Already ingested (identical SHA-256 hash); skipped duplicate work.");
                } else {
                    println!(
                        "  Extracted: {} terms | New concepts: {} | Linked existing: {} | Inferred edges: {} | Sources: {} ({:.1} ms)",
                        report.extracted_terms,
                        report.new_nodes_created,
                        report.existing_nodes_linked,
                        report.new_edges_created,
                        report.sources_recorded,
                        elapsed_ms
                    );
                }
                if !report.top_discovered_terms.is_empty() {
                    println!("  Key concepts: {}", report.top_discovered_terms.join(", "));
                }
                println!("  Document ID: {}", report.document.id);
            }
        }

        Commands::Pack { file } => {
            let summary = engine.import_pack_file(&file)?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&summary)?);
            } else {
                println!(
                    "Imported pack '{}': {} concepts, {} relations",
                    summary.title, summary.nodes_imported, summary.edges_imported
                );
            }
        }

        Commands::Docs { action } => match action {
            DocsAction::List => {
                let docs = engine.list_documents()?;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&docs)?);
                } else if docs.is_empty() {
                    println!("No documents imported yet. Run `lexora ingest <file.pdf>`.");
                } else {
                    for d in docs {
                        println!(
                            "- [{}] {} ({}, {}p, {} terms) id={}",
                            d.status, d.title, d.file_name, d.page_count, d.extracted_term_count, d.id
                        );
                    }
                }
            }
            DocsAction::Show { document_id } => {
                let nodes = engine.get_document_concepts(&document_id)?;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&nodes)?);
                } else {
                    println!("Concepts linked to document {document_id} ({}):", nodes.len());
                    for n in nodes {
                        println!(
                            "  • {} [{} · {} · {:?}] ({})",
                            n.canonical_name,
                            n.primary_domain,
                            n.node_type.as_str(),
                            n.verification_status,
                            n.id
                        );
                    }
                }
            }
            DocsAction::Delete { document_id } => {
                let (pruned_nodes, pruned_edges) = engine.delete_document(&document_id)?;
                if cli.json {
                    println!(
                        "{}",
                        serde_json::json!({
                            "deleted_document_id": document_id,
                            "pruned_nodes": pruned_nodes,
                            "pruned_edges": pruned_edges
                        })
                    );
                } else {
                    println!(
                        "Deleted document {document_id}. Pruned {pruned_nodes} document-exclusive concepts and {pruned_edges} edges (Verified concepts preserved)."
                    );
                }
            }
        },

        Commands::Prefer {
            concept,
            lang,
            translation,
            domain,
            situation,
            note,
        } => {
            let detail = engine.resolve_and_get_concept(&concept, false)?;
            let pref = engine.set_preferred_translation(
                &detail.node.id,
                &lang,
                &translation,
                domain.as_deref(),
                situation.as_deref(),
                note.as_deref(),
            )?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&pref)?);
            } else {
                println!(
                    "★ Saved personal preference for '{}' ({}): \"{}\" (Verified sources untouched)",
                    detail.node.canonical_name, pref.language, pref.preferred_text
                );
            }
        }

        Commands::Library {
            domain,
            preferred,
            from_docs,
            limit,
        } => {
            let items = engine.query_library(&LibraryQuery {
                domain,
                only_preferred: preferred,
                only_document_extracted: from_docs,
                limit,
            })?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&items)?);
            } else if items.is_empty() {
                println!("No library concepts match your filter.");
            } else {
                for item in items {
                    let acr = item
                        .acronym
                        .as_deref()
                        .map(|a| format!(" ({a})"))
                        .unwrap_or_default();
                    let tr = item
                        .preferred_translation
                        .as_deref()
                        .map(|p| format!(" ★ {p}"))
                        .or_else(|| item.top_translation.as_deref().map(|t| format!(" → {t}")))
                        .unwrap_or_default();
                    println!(
                        "• {}{} [{} · {:?}]{} (sources: {})",
                        item.canonical_name,
                        acr,
                        item.primary_domain,
                        item.verification_status,
                        tr,
                        item.source_count
                    );
                }
            }
        }

        Commands::Backup { action } => match action {
            BackupAction::Export { output } => {
                let manifest = engine.export_backup(&output)?;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&manifest)?);
                } else {
                    println!("✓ Exported portable backup to {}", output.display());
                    println!("  SHA-256: {}", manifest.sha256);
                    println!(
                        "  Counts: {} nodes, {} aliases, {} edges, {} docs, {} prefs",
                        manifest.counts.nodes,
                        manifest.counts.aliases,
                        manifest.counts.edges,
                        manifest.counts.documents,
                        manifest.counts.user_preferences
                    );
                    println!("  Tip: Save this file to iCloud Drive or Google Drive for offline-first backup.");
                }
            }
            BackupAction::Verify { input } => {
                let manifest = engine.verify_backup(&input)?;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&manifest)?);
                } else {
                    println!("✓ Backup verified OK: {}", input.display());
                    println!(
                        "  Schema v{} | Exported {} | SHA-256 {}",
                        manifest.schema_version, manifest.exported_at, manifest.sha256
                    );
                }
            }
            BackupAction::Restore { input } => {
                let manifest = engine.restore_backup(&input)?;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&manifest)?);
                } else {
                    println!(
                        "✓ Atomically restored {} nodes, {} edges, {} preferences from {}",
                        manifest.counts.nodes,
                        manifest.counts.edges,
                        manifest.counts.user_preferences,
                        input.display()
                    );
                }
            }
            BackupAction::Snapshot { output } => {
                engine.export_sqlite_snapshot(&output)?;
                println!("✓ Exported compacted SQLite snapshot to {}", output.display());
            }
        },

        Commands::Stats => {
            let stats = engine.stats()?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&stats)?);
            } else {
                println!("LEXORA Local Database Stats ({})", cli.db.display());
                println!(
                    "  Nodes: {} | Aliases: {} | Edges: {} | Contexts: {}",
                    stats.nodes, stats.aliases, stats.edges, stats.contextual_terms
                );
                println!(
                    "  Documents: {} | Sources: {} | Preferences: {} | Searches: {}",
                    stats.documents, stats.sources, stats.user_preferences, stats.search_history
                );
                println!(
                    "  SQLite Integrity: {}",
                    if stats.integrity_ok { "OK" } else { "FAILED" }
                );
                println!("  Domains:");
                for (dom, cnt) in stats.domains {
                    println!("    - {dom}: {cnt}");
                }
            }
        }

        Commands::Repl => {
            run_repl(&engine)?;
        }
    }

    Ok(())
}

fn print_search_hits(query: &str, hits: &[lexora_core::SearchHit], elapsed_ms: f64) {
    if hits.is_empty() {
        println!("No results for '{query}' ({elapsed_ms:.1} ms).");
        return;
    }

    println!(
        "LEXORA Lookup: \"{query}\" — {} result(s) in {:.2} ms (lang: {})",
        hits.len(),
        elapsed_ms,
        hits[0].detected_query_language
    );
    if hits[0].polysemy_count > 1 {
        println!(
            "  ⚡ Multiple senses detected ({}) — review domain context before interpreting:",
            hits[0].polysemy_count
        );
    }
    println!("{}", "─".repeat(72));

    for (idx, hit) in hits.iter().enumerate() {
        let header = match &hit.acronym {
            Some(acr) => format!("{}  ({})", acr, hit.canonical_name),
            None => hit.canonical_name.clone(),
        };
        println!(
            "{}. {}   [{} · {} · {:?}]  (score {:.2})",
            idx + 1,
            header,
            hit.primary_domain,
            hit.node_type.as_str(),
            hit.verification_status,
            hit.score
        );

        if let Some(ref pref) = hit.preferred_translation {
            println!("   ★ Preferred: {pref}");
        }
        if !hit.top_translations.is_empty() {
            let trs: Vec<String> = hit
                .top_translations
                .iter()
                .map(|t| {
                    let badge = if t.is_user_preferred { "★" } else { "" };
                    let sit = t
                        .situation
                        .as_deref()
                        .map(|s| format!(" [{s}]"))
                        .unwrap_or_default();
                    format!("{badge}[{}] {}{sit}", t.language, t.text)
                })
                .collect();
            println!("   Translations: {}", trs.join("  |  "));
        }
        if !hit.summary.is_empty() {
            println!("   {}", hit.summary);
        }
        if !hit.related_preview.is_empty() {
            let rels: Vec<String> = hit
                .related_preview
                .iter()
                .map(|r| format!("{} ({})", r.canonical_name, r.relation_type.as_str()))
                .collect();
            println!("   Related: {}", rels.join(" · "));
        }
        println!(
            "   Match: {} ({}) | Sources: {} | id: {}",
            hit.match_reason, hit.matched_text, hit.source_count, hit.node_id
        );
        println!();
    }
}

fn print_concept_detail(detail: &lexora_core::ConceptDetail) {
    println!("{}", "═".repeat(72));
    println!(
        "{}   [{} · {} · {:?}]",
        detail.node.canonical_name,
        detail.node.primary_domain,
        detail.node.node_type.as_str(),
        detail.node.verification_status
    );
    if !detail.node.secondary_domains.is_empty() {
        println!(
            "Secondary Domains: {}",
            detail.node.secondary_domains.join(", ")
        );
    }
    println!("{}", "─".repeat(72));
    println!("{}", detail.node.description);

    if !detail.user_preferences.is_empty() {
        println!("\n★ User Preferred Translations:");
        for p in &detail.user_preferences {
            let scope = if !p.situation.is_empty() {
                format!(" [{}]", p.situation)
            } else {
                String::new()
            };
            println!("  • [{}] {}{}", p.language, p.preferred_text, scope);
        }
    }

    println!("\nTranslation Candidates:");
    for t in &detail.translations {
        let mark = if t.is_user_preferred { "★" } else { "•" };
        let ctx = t
            .situation
            .as_deref()
            .map(|s| format!(" ({}/{s})", t.domain))
            .unwrap_or_else(|| format!(" ({})", t.domain));
        let note = t
            .note
            .as_deref()
            .map(|n| format!(" — {n}"))
            .unwrap_or_default();
        println!(
            "  {mark} [{}] {}{} [{:?} {:.0}%]{}",
            t.language,
            t.text,
            ctx,
            t.verification_status,
            t.confidence * 100.0,
            note
        );
    }

    if !detail.broader_concepts.is_empty() {
        println!("\nBroader / Parent Concepts:");
        for r in &detail.broader_concepts {
            println!(
                "  ↑ {} ({}, {:.0}%)",
                r.canonical_name,
                r.relation_type.as_str(),
                r.confidence * 100.0
            );
        }
    }
    if !detail.narrower_concepts.is_empty() {
        println!("\nNarrower / Child Concepts:");
        for r in &detail.narrower_concepts {
            println!(
                "  ↓ {} ({}, {:.0}%)",
                r.canonical_name,
                r.relation_type.as_str(),
                r.confidence * 100.0
            );
        }
    }

    println!(
        "\nRelated Concepts (showing {}/{}):",
        detail.related_concepts.len(),
        detail.total_relation_count
    );
    for r in &detail.related_concepts {
        let note = r
            .note
            .as_deref()
            .map(|n| format!(" — {n}"))
            .unwrap_or_default();
        println!(
            "  → {} [{} · {:?} {:.0}%]{}",
            r.canonical_name,
            r.relation_type.as_str(),
            r.verification_status,
            r.confidence * 100.0,
            note
        );
    }

    println!("\nProvenance & Sources ({}):", detail.sources.len());
    for s in &detail.sources {
        let loc = s
            .location
            .as_deref()
            .map(|l| format!(" @ {l}"))
            .unwrap_or_default();
        println!(
            "  • {} [{:?} · {:?}]{}",
            s.title, s.source_type, s.verification_status, loc
        );
        if let Some(ref ex) = s.excerpt {
            println!("      \"{}\"", ex);
        }
        if let Some(ref tr) = s.translation {
            println!("      → {}", tr);
        }
    }
    println!("{}", "═".repeat(72));
}

fn run_repl(engine: &LexoraEngine) -> Result<(), Box<dyn std::error::Error>> {
    println!("LEXORA Interactive Lookup (offline). Type a term, `:detail <term>`, `:recent`, or `:quit`.");
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    loop {
        print!("lexora> ");
        stdout.flush()?;
        let mut line = String::new();
        if stdin.lock().read_line(&mut line)? == 0 {
            break;
        }
        let input = line.trim();
        if input.is_empty() {
            continue;
        }
        if input == ":quit" || input == ":q" || input == "exit" {
            break;
        }
        if input == ":recent" {
            for h in engine.recent_searches(10)? {
                println!("  • {} ({} results, {})", h.query, h.result_count, h.detected_language);
            }
            continue;
        }
        if let Some(rest) = input.strip_prefix(":detail ") {
            match engine.resolve_and_get_concept(rest.trim(), false) {
                Ok(d) => print_concept_detail(&d),
                Err(e) => println!("  {e}"),
            }
            continue;
        }
        let start = std::time::Instant::now();
        let hits = engine.search(
            input,
            &SearchOptions {
                limit: 5,
                ..Default::default()
            },
        )?;
        print_search_hits(input, &hits, start.elapsed().as_secs_f64() * 1000.0);
    }
    Ok(())
}
