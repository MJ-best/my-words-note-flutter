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
    static let allDomainsOverride = "__ALL__"

    private enum DefaultsKey {
        static let selectedLanguages = "lexora.selectedLanguages"
        static let selectedDomains = "lexora.selectedDomains"
        static let hasCompletedOnboarding = "lexora.hasCompletedOnboarding"
        static let showHomeGuide = "lexora.showHomeGuide"
    }

    private var core: LexoraCore?
    private var allLibraryCache: [FfiLibraryItem] = []

    @Published var query: String = ""
    /// Lookup bar sub-filter: `nil` uses `selectedDomains` (user's profile), `allDomainsOverride` peeks all domains, or a specific `InterpreterDomain.rawValue`.
    @Published var selectedDomain: String? = nil
    @Published var searchHits: [FfiSearchHit] = []
    @Published var searchHitsAllDomainsCount: Int = 0
    @Published var recentSearches: [FfiSearchHistory] = []
    @Published var documents: [FfiDocument] = []
    @Published var libraryItems: [FfiLibraryItem] = []
    @Published var featuredItems: [FfiLibraryItem] = []
    @Published var stats: FfiEngineStats?
    @Published var isIngesting: Bool = false
    @Published var statusBanner: String?
    @Published var errorMessage: String?

    // Persisted interpreter profile (languages, domains, onboarding & guide)
    @Published var selectedLanguages: Set<String>
    @Published var selectedDomains: Set<String>
    @Published var hasCompletedOnboarding: Bool
    @Published var showHomeGuide: Bool
    @Published var showingSetupSheet: Bool = false

    // Command triggers for macOS menu shortcuts
    @Published var searchFocusToken: Int = 0
    @Published var documentImportToken: Int = 0
    @Published var packImportToken: Int = 0
    @Published var backupExportToken: Int = 0

    init() {
        let defaults = UserDefaults.standard
        if let savedLangs = defaults.stringArray(forKey: DefaultsKey.selectedLanguages), !savedLangs.isEmpty {
            self.selectedLanguages = Set(savedLangs)
        } else {
            self.selectedLanguages = InterpreterLanguage.defaultCodes
        }
        if let savedDomains = defaults.stringArray(forKey: DefaultsKey.selectedDomains) {
            self.selectedDomains = Set(savedDomains)
        } else {
            self.selectedDomains = []
        }
        self.hasCompletedOnboarding = defaults.bool(forKey: DefaultsKey.hasCompletedOnboarding)
        if defaults.object(forKey: DefaultsKey.showHomeGuide) != nil {
            self.showHomeGuide = defaults.bool(forKey: DefaultsKey.showHomeGuide)
        } else {
            self.showHomeGuide = true
        }
        bootstrap()
    }

    func requestSearchFocus() { searchFocusToken += 1 }
    func triggerDocumentImport() { documentImportToken += 1 }
    func triggerPackImport() { packImportToken += 1 }
    func triggerBackupExport() { backupExportToken += 1 }

    // MARK: - Interpreter Profile Management

    func toggleLanguage(_ code: String) {
        if selectedLanguages.contains(code) {
            guard selectedLanguages.count > 1 else { return }
            selectedLanguages.remove(code)
        } else {
            selectedLanguages.insert(code)
        }
        persistProfile()
    }

    func applyLanguagePreset(_ codes: [String]) {
        guard !codes.isEmpty else { return }
        selectedLanguages = Set(codes)
        persistProfile()
    }

    func togglePreferredDomain(_ rawValue: String) {
        if selectedDomains.contains(rawValue) {
            selectedDomains.remove(rawValue)
        } else {
            selectedDomains.insert(rawValue)
        }
        selectedDomain = nil
        persistProfile()
        applyDomainFiltersToViews()
    }

    func selectAllDomains() {
        selectedDomains = []
        selectedDomain = nil
        persistProfile()
        applyDomainFiltersToViews()
    }

    func completeOnboarding() {
        hasCompletedOnboarding = true
        showingSetupSheet = false
        persistProfile()
        applyDomainFiltersToViews()
    }

    func setShowHomeGuide(_ visible: Bool) {
        showHomeGuide = visible
        UserDefaults.standard.set(visible, forKey: DefaultsKey.showHomeGuide)
    }

    private func persistProfile() {
        let defaults = UserDefaults.standard
        defaults.set(Array(selectedLanguages).sorted(), forKey: DefaultsKey.selectedLanguages)
        defaults.set(Array(selectedDomains).sorted(), forKey: DefaultsKey.selectedDomains)
        defaults.set(hasCompletedOnboarding, forKey: DefaultsKey.hasCompletedOnboarding)
        defaults.set(showHomeGuide, forKey: DefaultsKey.showHomeGuide)
    }

    private func applyDomainFiltersToViews() {
        updateFeaturedItems()
        filterLibrary(domainOverride: nil, onlyPreferred: false, onlyFromDocs: false)
        if !query.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            performSearch()
        }
    }

    func conceptCount(for domain: InterpreterDomain) -> Int {
        allLibraryCache.filter {
            InterpreterProfileHelpers.matches(primaryDomain: $0.primaryDomain, selectedDomains: [domain.rawValue])
        }.count
    }

    func filteredTranslations(from candidates: [FfiTranslationCandidate]) -> [FfiTranslationCandidate] {
        let allowed = Set(selectedLanguages.map { $0.lowercased() })
        let langOrder = InterpreterLanguage.allCases.map(\.rawValue)
        let matching = candidates.filter { allowed.contains($0.language.lowercased()) }
        let base = matching.isEmpty ? candidates : matching
        return base.sorted { lhs, rhs in
            if lhs.isUserPreferred != rhs.isUserPreferred {
                return lhs.isUserPreferred && !rhs.isUserPreferred
            }
            let li = langOrder.firstIndex(of: lhs.language.lowercased()) ?? 99
            let ri = langOrder.firstIndex(of: rhs.language.lowercased()) ?? 99
            if li != ri { return li < ri }
            return lhs.confidence > rhs.confidence
        }
    }

    func displayTranslationsForCard(hit: FfiSearchHit) -> [FfiTranslationCandidate] {
        let ordered = filteredTranslations(from: hit.topTranslations)
        var picked: [FfiTranslationCandidate] = []
        var seenLangs: Set<String> = []
        for tr in ordered {
            let lang = tr.language.lowercased()
            if seenLangs.insert(lang).inserted {
                picked.append(tr)
            }
            if picked.count >= 3 { break }
        }
        return picked
    }

    // MARK: - Core Engine Lifecycle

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
            self.recentSearches = try core.recentSearches(limit: 20).filter { $0.resultCount > 0 }.prefix(10).map { $0 }
            self.documents = try core.listDocuments()
            self.allLibraryCache = try core.queryLibrary(
                domain: nil,
                onlyPreferred: false,
                onlyDocumentExtracted: false,
                limit: 300
            )
            updateFeaturedItems()
            self.libraryItems = filteredLibrary(from: allLibraryCache, respectProfileDomains: true)
            self.stats = try core.stats()
        } catch {
            self.errorMessage = error.localizedDescription
        }
    }

    private func updateFeaturedItems() {
        let scoped = filteredLibrary(from: allLibraryCache, respectProfileDomains: true)
        let source = scoped.isEmpty ? allLibraryCache : scoped
        self.featuredItems = Array(source.prefix(8))
    }

    private func filteredLibrary(from items: [FfiLibraryItem], respectProfileDomains: Bool) -> [FfiLibraryItem] {
        guard respectProfileDomains, !selectedDomains.isEmpty else {
            return items
        }
        return items.filter {
            InterpreterProfileHelpers.matches(primaryDomain: $0.primaryDomain, selectedDomains: selectedDomains)
        }
    }

    func performSearch() {
        guard let core else { return }
        let trimmed = query.trimmingCharacters(in: .whitespacesAndNewlines)
        if trimmed.isEmpty {
            searchHits = []
            searchHitsAllDomainsCount = 0
            return
        }
        do {
            let rawHits = try core.search(
                query: trimmed,
                domainFilter: nil,
                contextFilter: nil,
                limit: 40
            )

            let effectiveDomains: Set<String>
            if let override = selectedDomain {
                if override == Self.allDomainsOverride {
                    effectiveDomains = []
                } else {
                    effectiveDomains = [override]
                }
            } else {
                effectiveDomains = selectedDomains
            }

            if effectiveDomains.isEmpty {
                searchHits = Array(rawHits.prefix(25))
                searchHitsAllDomainsCount = rawHits.count
            } else {
                let filtered = rawHits.filter {
                    InterpreterProfileHelpers.matches(
                        primaryDomain: $0.primaryDomain,
                        secondaryDomains: $0.secondaryDomains,
                        selectedDomains: effectiveDomains
                    )
                }
                searchHits = Array(filtered.prefix(25))
                searchHitsAllDomainsCount = rawHits.count
            }

            recentSearches = try core.recentSearches(limit: 20).filter { $0.resultCount > 0 }.prefix(10).map { $0 }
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

    func filterLibrary(
        domainOverride: String? = nil,
        onlyPreferred: Bool,
        onlyFromDocs: Bool,
        respectProfileDomains: Bool = true
    ) {
        guard let core else { return }
        do {
            let raw = try core.queryLibrary(
                domain: domainOverride,
                onlyPreferred: onlyPreferred,
                onlyDocumentExtracted: onlyFromDocs,
                limit: 300
            )
            libraryItems = filteredLibrary(from: raw, respectProfileDomains: respectProfileDomains && domainOverride == nil)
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
