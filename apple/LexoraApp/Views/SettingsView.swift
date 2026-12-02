import SwiftUI
import UniformTypeIdentifiers

struct SettingsView: View {
    @EnvironmentObject private var store: LexoraStore
    @State private var backupDocument: LexoraBackupFile?
    @State private var showingExporter = false
    @State private var showingRestorer = false
    @State private var showingPackImporter = false

    var body: some View {
        NavigationStack {
            Form {
                if let banner = store.statusBanner {
                    Section {
                        Text(banner)
                            .font(.footnote)
                            .foregroundStyle(.green)
                    }
                }

                Section {
                    LabeledContent("사용 언어", value: InterpreterProfileHelpers.languageSummary(for: store.selectedLanguages))
                    LabeledContent("통역 분야", value: InterpreterProfileHelpers.domainSummary(for: store.selectedDomains))
                    Button {
                        store.showingSetupSheet = true
                    } label: {
                        Label("언어 · 통역 분야 · 가이드 다시 설정", systemImage: "slider.horizontal.3")
                    }
                    Toggle(
                        "홈 화면 빠른 체험 · 가이드 표시",
                        isOn: Binding(
                            get: { store.showHomeGuide },
                            set: { store.setShowHomeGuide($0) }
                        )
                    )
                } header: {
                    Text("통역 프로필 (언어 · 분야)")
                } footer: {
                    Text("선택한 언어(예: 한·러·영)와 통역 분야(예: 의료·법률)에 맞춰 첫 화면, 검색, 라이브러리, 그래프가 정리됩니다.")
                }

                Section {
                    Button {
                        triggerExport()
                    } label: {
                        Label("Export Backup to iCloud Drive / Google Drive", systemImage: "icloud.and.arrow.up")
                    }

                    Button {
                        showingRestorer = true
                    } label: {
                        Label("Restore Backup from Files / Drive", systemImage: "icloud.and.arrow.down")
                    }
                } header: {
                    Text("Backup & Restore (Local-First)")
                } footer: {
                    Text("LEXORA stores all data locally in SQLite with no cloud database or login. Save a SHA-256 verified backup file directly to iCloud Drive or Google Drive via the native Files / Finder sheet.")
                }

                Section {
                    Button {
                        showingPackImporter = true
                    } label: {
                        Label("Import External Domain Knowledge Pack (.json)", systemImage: "square.and.arrow.down.on.square")
                    }

                    Button {
                        store.reloadDefaultPacks()
                    } label: {
                        Label("Re-sync Built-in Knowledge Packs (IT · Medical · Legal)", systemImage: "arrow.clockwise")
                    }
                } header: {
                    Text("Knowledge Packs")
                } footer: {
                    Text("Import additional domain packs produced by external word collectors in LEXORA JSON format without rebuilding the app.")
                }

                Section("Local Knowledge Base") {
                    if let stats = store.stats {
                        LabeledContent("Concepts", value: "\(stats.nodes)")
                        LabeledContent("Aliases & Translations", value: "\(stats.aliases)")
                        LabeledContent("Relationships", value: "\(stats.edges)")
                        LabeledContent("Documents", value: "\(stats.documents)")
                        LabeledContent("Personal Preferences", value: "\(stats.userPreferences)")
                        LabeledContent("SQLite Integrity", value: stats.integrityOk ? "OK" : "Check Needed")
                    }
                }

                Section("Privacy") {
                    Text("100% offline search, PDF analysis, and Knowledge Pack import. Documents and interpreter preferences never leave your device unless you explicitly export a backup file.")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                }

                Section("About") {
                    LabeledContent("Version", value: appVersionDisplay)
                    if let privacyURL = URL(string: "https://mj-best.github.io/my-words-note-flutter/privacy.html") {
                        Link("Privacy Policy", destination: privacyURL)
                    }
                    if let supportURL = URL(string: "https://mj-best.github.io/my-words-note-flutter/") {
                        Link("Support & Documentation", destination: supportURL)
                    }
                }
            }
            .formStyle(.grouped)
            .navigationTitle("Settings")
            .onChange(of: store.backupExportToken) { _, _ in
                triggerExport()
            }
            .onChange(of: store.packImportToken) { _, _ in
                showingPackImporter = true
            }
            .fileExporter(
                isPresented: $showingExporter,
                document: backupDocument,
                contentType: .json,
                defaultFilename: "lexora-backup-\(ISO8601DateFormatter().string(from: Date()).prefix(10)).lexora-backup.json"
            ) { result in
                if case .failure(let err) = result {
                    store.errorMessage = "Export failed: \(err.localizedDescription)"
                } else {
                    store.statusBanner = "Backup exported successfully."
                }
            }
            .fileImporter(
                isPresented: $showingRestorer,
                allowedContentTypes: [.lexoraBackup, .json],
                allowsMultipleSelection: false
            ) { result in
                if case .success(let urls) = result, let url = urls.first {
                    store.restoreBackup(from: url)
                }
            }
            .fileImporter(
                isPresented: $showingPackImporter,
                allowedContentTypes: [.lexoraPack, .json],
                allowsMultipleSelection: false
            ) { result in
                if case .success(let urls) = result, let url = urls.first {
                    store.importKnowledgePack(url: url)
                }
            }
        }
    }

    private var appVersionDisplay: String {
        let shortVersion = Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? "1.0.0"
        let build = Bundle.main.infoDictionary?["CFBundleVersion"] as? String ?? "1"
        return "\(shortVersion) (\(build))"
    }

    private func triggerExport() {
        if let doc = store.prepareBackupFile() {
            backupDocument = doc
            showingExporter = true
        }
    }
}
