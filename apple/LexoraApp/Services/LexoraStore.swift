import Foundation
import SwiftUI
import UniformTypeIdentifiers

/// Portable backup FileDocument used by SwiftUI `.fileExporter` so the interpreter can
/// save a `.lexora-backup.json` directly into iCloud Drive, Google Drive (via iOS Files
/// or macOS Finder), or local storage with zero backend server dependency.
struct LexoraBackupFile: FileDocument {
    static var readableContentTypes: [UTType] { [.lexoraBackup, .json] }
    var data: Data

    init(data: Data) {
        self.data = data
    }

    init(configuration: ReadConfiguration) throws {
        self.data = configuration.file.regularFileContents ?? Data()
    }

    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        FileWrapper(regularFileWithContents: data)
    }
}

@MainActor
final class LexoraStore: ObservableObject {
    private var core: LexoraCore?

    @Published var query: String = ""
    @Published var selectedDomain: String? = nil
    @Published var searchHits: [FfiSearchHit] = []
    @Published var recentSearches: [FfiSearchHistory] = []
    @Published var documents: [FfiDocument] = []
    @Published var libraryItems: [FfiLibraryItem] = []
    @Published var stats: FfiEngineStats?
    @Published var isIngesting: Bool = false
    @Published var statusBanner: String?
    @Published var errorMessage: String?

    // Command triggers for macOS menu shortcuts
    @Published var searchFocusToken: Int = 0
    @Published var documentImportToken: Int = 0
    @Published var packImportToken: Int = 0
    @Published var backupExportToken: Int = 0

    init() {
        bootstrap()
    }

    func requestSearchFocus() { searchFocusToken += 1 }
    func triggerDocumentImport() { documentImportToken += 1 }
    func triggerPackImport() { packImportToken += 1 }
    func triggerBackupExport() { backupExportToken += 1 }

    private func bootstrap() {
        do {
            let dbURL = try Self.defaultDatabaseURL()
            let engine = try LexoraCore.open(dbPath: dbURL.path)
            let currentStats = try engine.stats()
            if currentStats.nodes == 0 {
                _ = try engine.loadDefaultPacks()
            }
            self.core = engine
            refreshAll()
        } catch {
            self.errorMessage = "Failed to initialize local database: \(error.localizedDescription)"
        }
    }

    static func defaultDatabaseURL() throws -> URL {
        let appSupport = try FileManager.default.url(
            for: .applicationSupportDirectory,
            in: .userDomainMask,
            appropriateFor: nil,
            create: true
        )
        let dir = appSupport.appendingPathComponent("Lexora", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir.appendingPathComponent("lexora.db")
    }

    func refreshAll() {
        guard let core else { return }
        do {
            self.recentSearches = try core.recentSearches(limit: 12)
            self.documents = try core.listDocuments()
            self.libraryItems = try core.queryLibrary(
                domain: nil,
                onlyPreferred: false,
                onlyDocumentExtracted: false,
                limit: 80
            )
            self.stats = try core.stats()
        } catch {
            self.errorMessage = error.localizedDescription
        }
    }

    func performSearch() {
        guard let core else { return }
        let trimmed = query.trimmingCharacters(in: .whitespacesAndNewlines)
        if trimmed.isEmpty {
            searchHits = []
            return
        }
        do {
            searchHits = try core.search(
                query: trimmed,
                domainFilter: selectedDomain,
                contextFilter: nil,
                limit: 25
            )
            recentSearches = try core.recentSearches(limit: 12)
        } catch {
            errorMessage = error.localizedDescription
        }
    }

    func loadConceptDetail(nodeId: String, expandRelations: Bool = false) -> FfiConceptDetail? {
        guard let core else { return nil }
        do {
            return try core.getConceptDetail(nodeId: nodeId, expandRelations: expandRelations)
        } catch {
            errorMessage = error.localizedDescription
            return nil
        }
    }

    func loadGraphSnapshot(domain: String? = nil, limit: UInt32 = 24) -> FfiGraphSnapshot? {
        guard let core else { return nil }
        do {
            return try core.getGraphSnapshot(domain: domain, limit: limit)
        } catch {
            errorMessage = error.localizedDescription
            return nil
        }
    }

    func traverseNeighborhood(startNodeId: String, maxDepth: UInt32 = 2, maxNodes: UInt32 = 12) -> [FfiTraversalNode] {
        guard let core else { return [] }
        do {
            return try core.traverseGraph(startNodeId: startNodeId, maxDepth: maxDepth, maxNodes: maxNodes)
        } catch {
            errorMessage = error.localizedDescription
            return []
        }
    }

    func savePreference(
        nodeId: String,
        language: String,
        preferredText: String,
        domain: String? = nil,
        situation: String? = nil
    ) {
        guard let core else { return }
        do {
            _ = try core.setPreferredTranslation(
                nodeId: nodeId,
                language: language,
                preferredText: preferredText,
                domain: domain,
                situation: situation,
                note: nil
            )
            statusBanner = "Saved preferred expression: \(preferredText)"
            performSearch()
            refreshAll()
        } catch {
            errorMessage = error.localizedDescription
        }
    }

    func ingestPickedDocument(url: URL) {
        guard let core else { return }
        isIngesting = true
        defer { isIngesting = false }

        let granted = url.startAccessingSecurityScopedResource()
        defer { if granted { url.stopAccessingSecurityScopedResource() } }

        do {
            let tmp = FileManager.default.temporaryDirectory
                .appendingPathComponent("\(UUID().uuidString)-\(url.lastPathComponent)")
            if FileManager.default.fileExists(atPath: tmp.path) {
                try FileManager.default.removeItem(at: tmp)
            }
            try FileManager.default.copyItem(at: url, to: tmp)
            defer { try? FileManager.default.removeItem(at: tmp) }

            let report = try core.ingestFile(
                filePath: tmp.path,
                title: url.deletingPathExtension().lastPathComponent
            )
            statusBanner = "Analyzed \(report.document.title): \(report.extractedTerms) terms (\(report.newNodesCreated) new, \(report.existingNodesLinked) linked)"
            refreshAll()
        } catch {
            errorMessage = "Document analysis failed: \(error.localizedDescription)"
        }
    }

    /// Imports an external LEXORA Knowledge Pack JSON file produced by a separate domain word collector.
    func importKnowledgePack(url: URL) {
        guard let core else { return }
        let granted = url.startAccessingSecurityScopedResource()
        defer { if granted { url.stopAccessingSecurityScopedResource() } }

        do {
            let tmp = FileManager.default.temporaryDirectory
                .appendingPathComponent("\(UUID().uuidString)-\(url.lastPathComponent)")
            if FileManager.default.fileExists(atPath: tmp.path) {
                try FileManager.default.removeItem(at: tmp)
            }
            try FileManager.default.copyItem(at: url, to: tmp)
            defer { try? FileManager.default.removeItem(at: tmp) }

            let summary = try core.importPackFile(filePath: tmp.path)
            statusBanner = "Imported '\(summary.title)': \(summary.nodesImported) concepts, \(summary.edgesImported) relations"
            refreshAll()
            performSearch()
        } catch {
            errorMessage = "Knowledge Pack import failed: \(error.localizedDescription)"
        }
    }

    func deleteDocument(id: String) {
        guard let core else { return }
        do {
            let res = try core.deleteDocument(documentId: id)
            statusBanner = "Deleted document (pruned \(res.prunedNodes) doc-only concepts)"
            refreshAll()
        } catch {
            errorMessage = error.localizedDescription
        }
    }

    func filterLibrary(domain: String?, onlyPreferred: Bool, onlyFromDocs: Bool) {
        guard let core else { return }
        do {
            libraryItems = try core.queryLibrary(
                domain: domain,
                onlyPreferred: onlyPreferred,
                onlyDocumentExtracted: onlyFromDocs,
                limit: 120
            )
        } catch {
            errorMessage = error.localizedDescription
        }
    }

    func prepareBackupFile() -> LexoraBackupFile? {
        guard let core else { return nil }
        let tmp = FileManager.default.temporaryDirectory
            .appendingPathComponent("lexora-backup-\(Int(Date().timeIntervalSince1970)).lexora-backup.json")
        do {
            let manifest = try core.exportBackup(outputPath: tmp.path)
            let data = try Data(contentsOf: tmp)
            try? FileManager.default.removeItem(at: tmp)
            statusBanner = "Backup ready (\(manifest.nodeCount) concepts, SHA-256 verified)"
            return LexoraBackupFile(data: data)
        } catch {
            errorMessage = "Backup export failed: \(error.localizedDescription)"
            return nil
        }
    }

    func restoreBackup(from url: URL) {
        guard let core else { return }
        let granted = url.startAccessingSecurityScopedResource()
        defer { if granted { url.stopAccessingSecurityScopedResource() } }

        do {
            let tmp = FileManager.default.temporaryDirectory
                .appendingPathComponent("\(UUID().uuidString).lexora-backup.json")
            try FileManager.default.copyItem(at: url, to: tmp)
            defer { try? FileManager.default.removeItem(at: tmp) }

            let manifest = try core.restoreBackup(inputPath: tmp.path)
            statusBanner = "Restored \(manifest.nodeCount) concepts & \(manifest.preferenceCount) preferences"
            refreshAll()
            performSearch()
        } catch {
            errorMessage = "Backup restore failed: \(error.localizedDescription)"
        }
    }

    func reloadDefaultPacks() {
        guard let core else { return }
        do {
            let count = try core.loadDefaultPacks()
            statusBanner = "Loaded \(count) verified Knowledge Pack concepts"
            refreshAll()
        } catch {
            errorMessage = error.localizedDescription
        }
    }
}
