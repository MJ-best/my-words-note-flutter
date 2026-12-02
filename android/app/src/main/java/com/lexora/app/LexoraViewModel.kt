package com.lexora.app

import android.app.Application
import android.content.Context
import android.net.Uri
import android.provider.OpenableColumns
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import uniffi.lexora_ffi.FfiConceptDetail
import uniffi.lexora_ffi.FfiDocument
import uniffi.lexora_ffi.FfiEngineStats
import uniffi.lexora_ffi.FfiGraphSnapshot
import uniffi.lexora_ffi.FfiLibraryItem
import uniffi.lexora_ffi.FfiSearchHistory
import uniffi.lexora_ffi.FfiSearchHit
import uniffi.lexora_ffi.FfiTraversalNode
import uniffi.lexora_ffi.LexoraCore
import java.io.File
import java.util.UUID

data class LexoraUiState(
    val query: String = "",
    val selectedDomain: String? = null,
    val searchHits: List<FfiSearchHit> = emptyList(),
    val searchHitsAllDomainsCount: Int = 0,
    val recentSearches: List<FfiSearchHistory> = emptyList(),
    val libraryItems: List<FfiLibraryItem> = emptyList(),
    val featuredItems: List<FfiLibraryItem> = emptyList(),
    val domainCounts: Map<String, Int> = emptyMap(),
    val graphSnapshot: FfiGraphSnapshot? = null,
    val documents: List<FfiDocument> = emptyList(),
    val stats: FfiEngineStats? = null,
    val selectedLanguages: Set<String> = InterpreterLanguage.defaultCodes,
    val selectedDomains: Set<String> = emptySet(),
    val hasCompletedOnboarding: Boolean = false,
    val showHomeGuide: Boolean = true,
    val showingSetupSheet: Boolean = false,
    val isBusy: Boolean = false,
    val statusBanner: String? = null,
    val errorMessage: String? = null
)

class LexoraViewModel(application: Application) : AndroidViewModel(application) {
    private object PrefKeys {
        const val PREFS_NAME = "lexora_profile_prefs"
        const val SELECTED_LANGUAGES = "selected_languages"
        const val SELECTED_DOMAINS = "selected_domains"
        const val HAS_COMPLETED_ONBOARDING = "has_completed_onboarding"
        const val SHOW_HOME_GUIDE = "show_home_guide"
    }

    private var core: LexoraCore? = null
    private var allLibraryCache: List<FfiLibraryItem> = emptyList()
    private val prefs = application.getSharedPreferences(PrefKeys.PREFS_NAME, Context.MODE_PRIVATE)

    private val _uiState = MutableStateFlow(loadInitialProfileState())
    val uiState: StateFlow<LexoraUiState> = _uiState.asStateFlow()

    init {
        bootstrap()
    }

    private fun loadInitialProfileState(): LexoraUiState {
        val savedLangs = prefs.getStringSet(PrefKeys.SELECTED_LANGUAGES, null)
            ?.filter { it.isNotBlank() }
            ?.toSet()
            ?.ifEmpty { InterpreterLanguage.defaultCodes }
            ?: InterpreterLanguage.defaultCodes
        val savedDomains = prefs.getStringSet(PrefKeys.SELECTED_DOMAINS, null)
            ?.filter { it.isNotBlank() }
            ?.toSet()
            ?: emptySet()
        val completed = prefs.getBoolean(PrefKeys.HAS_COMPLETED_ONBOARDING, false)
        val showGuide = prefs.getBoolean(PrefKeys.SHOW_HOME_GUIDE, true)
        return LexoraUiState(
            selectedLanguages = savedLangs,
            selectedDomains = savedDomains,
            hasCompletedOnboarding = completed,
            showHomeGuide = showGuide
        )
    }

    private fun persistProfile(state: LexoraUiState) {
        prefs.edit()
            .putStringSet(PrefKeys.SELECTED_LANGUAGES, state.selectedLanguages)
            .putStringSet(PrefKeys.SELECTED_DOMAINS, state.selectedDomains)
            .putBoolean(PrefKeys.HAS_COMPLETED_ONBOARDING, state.hasCompletedOnboarding)
            .putBoolean(PrefKeys.SHOW_HOME_GUIDE, state.showHomeGuide)
            .apply()
    }

    // MARK: - Interpreter Profile Actions

    fun toggleLanguage(code: String) {
        _uiState.update { current ->
            val next = if (code in current.selectedLanguages) {
                if (current.selectedLanguages.size <= 1) return@update current
                current.selectedLanguages - code
            } else {
                current.selectedLanguages + code
            }
            val updated = current.copy(selectedLanguages = next)
            persistProfile(updated)
            updated
        }
    }

    fun applyLanguagePreset(codes: List<String>) {
        if (codes.isEmpty()) return
        _uiState.update { current ->
            val updated = current.copy(selectedLanguages = codes.toSet())
            persistProfile(updated)
            updated
        }
    }

    fun togglePreferredDomain(rawValue: String) {
        _uiState.update { current ->
            val next = if (rawValue in current.selectedDomains) {
                current.selectedDomains - rawValue
            } else {
                current.selectedDomains + rawValue
            }
            val updated = current.copy(
                selectedDomains = next,
                selectedDomain = null,
                featuredItems = computeFeaturedItems(allLibraryCache, next),
                libraryItems = filterItemsByDomains(allLibraryCache, next, true)
            )
            persistProfile(updated)
            updated
        }
        val state = _uiState.value
        if (state.query.isNotBlank()) {
            performSearch(state.query, null)
        }
    }

    fun selectAllDomains() {
        _uiState.update { current ->
            val updated = current.copy(
                selectedDomains = emptySet(),
                selectedDomain = null,
                featuredItems = computeFeaturedItems(allLibraryCache, emptySet()),
                libraryItems = allLibraryCache
            )
            persistProfile(updated)
            updated
        }
        val state = _uiState.value
        if (state.query.isNotBlank()) {
            performSearch(state.query, null)
        }
    }

    fun completeOnboarding() {
        _uiState.update { current ->
            val updated = current.copy(
                hasCompletedOnboarding = true,
                showingSetupSheet = false,
                featuredItems = computeFeaturedItems(allLibraryCache, current.selectedDomains),
                libraryItems = filterItemsByDomains(allLibraryCache, current.selectedDomains, true)
            )
            persistProfile(updated)
            updated
        }
        val state = _uiState.value
        if (state.query.isNotBlank()) {
            performSearch(state.query, state.selectedDomain)
        }
    }

    fun openSetupSheet() {
        _uiState.update { it.copy(showingSetupSheet = true) }
    }

    fun closeSetupSheet() {
        _uiState.update { it.copy(showingSetupSheet = false) }
    }

    fun setShowHomeGuide(visible: Boolean) {
        _uiState.update { current ->
            val updated = current.copy(showHomeGuide = visible)
            persistProfile(updated)
            updated
        }
    }

    private fun computeFeaturedItems(
        cache: List<FfiLibraryItem>,
        selectedDomains: Set<String>
    ): List<FfiLibraryItem> {
        val scoped = filterItemsByDomains(cache, selectedDomains, true)
        return (scoped.ifEmpty { cache }).take(8)
    }

    private fun filterItemsByDomains(
        items: List<FfiLibraryItem>,
        selectedDomains: Set<String>,
        respectProfileDomains: Boolean
    ): List<FfiLibraryItem> {
        if (!respectProfileDomains || selectedDomains.isEmpty()) return items
        return items.filter {
            InterpreterProfileHelpers.matches(
                primaryDomain = it.primaryDomain,
                selectedDomains = selectedDomains
            )
        }
    }

    private fun computeDomainCounts(cache: List<FfiLibraryItem>): Map<String, Int> {
        return InterpreterDomain.entries.associate { domain ->
            val count = cache.count {
                InterpreterProfileHelpers.matches(
                    primaryDomain = it.primaryDomain,
                    selectedDomains = setOf(domain.rawValue)
                )
            }
            domain.rawValue to count
        }
    }

    private fun bootstrap() {
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val app = getApplication<Application>()
                val dir = File(app.filesDir, "lexora").apply { mkdirs() }
                val dbFile = File(dir, "lexora.db")
                val engine = LexoraCore.open(dbFile.absolutePath)
                val initialStats = engine.stats()
                if (initialStats.nodes == 0u) {
                    engine.loadDefaultPacks()
                }
                core = engine
                refreshAllSync()
            } catch (e: Throwable) {
                _uiState.update { it.copy(errorMessage = "Database init failed: ${e.message}") }
            }
        }
    }

    private fun refreshAllSync() {
        val engine = core ?: return
        val recent = engine.recentSearches(20u).filter { it.resultCount > 0u }.take(10)
        val docs = engine.listDocuments()
        val lib = engine.queryLibrary(
            domain = null,
            onlyPreferred = false,
            onlyDocumentExtracted = false,
            limit = 300u
        )
        allLibraryCache = lib
        val selectedDomains = _uiState.value.selectedDomains
        val defaultGraphDomain = InterpreterProfileHelpers.orderedDomains(selectedDomains).firstOrNull()?.rawValue
        val graph = engine.getGraphSnapshot(domain = defaultGraphDomain, limit = 18u)
        val st = engine.stats()
        _uiState.update {
            it.copy(
                recentSearches = recent,
                documents = docs,
                libraryItems = filterItemsByDomains(lib, it.selectedDomains, true),
                featuredItems = computeFeaturedItems(lib, it.selectedDomains),
                domainCounts = computeDomainCounts(lib),
                graphSnapshot = graph,
                stats = st
            )
        }
    }

    fun updateQuery(newQuery: String) {
        _uiState.update { it.copy(query = newQuery) }
        performSearch(newQuery, _uiState.value.selectedDomain)
    }

    fun selectDomain(domain: String?) {
        _uiState.update { it.copy(selectedDomain = domain) }
        performSearch(_uiState.value.query, domain)
    }

    private fun performSearch(rawQuery: String, domainOverride: String?) {
        val trimmed = rawQuery.trim()
        if (trimmed.isEmpty()) {
            _uiState.update { it.copy(searchHits = emptyList(), searchHitsAllDomainsCount = 0) }
            return
        }
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val engine = core ?: return@launch
                val rawHits = engine.search(
                    query = trimmed,
                    domainFilter = null,
                    contextFilter = null,
                    limit = 40u
                )
                val profileDomains = _uiState.value.selectedDomains
                val effectiveDomains: Set<String> = when {
                    domainOverride == InterpreterProfileHelpers.ALL_DOMAINS_OVERRIDE -> emptySet()
                    domainOverride != null -> setOf(domainOverride)
                    else -> profileDomains
                }

                val filtered = if (effectiveDomains.isEmpty()) {
                    rawHits.take(25)
                } else {
                    rawHits.filter {
                        InterpreterProfileHelpers.matches(
                            primaryDomain = it.primaryDomain,
                            secondaryDomains = it.secondaryDomains,
                            selectedDomains = effectiveDomains
                        )
                    }.take(25)
                }
                val recent = engine.recentSearches(20u).filter { it.resultCount > 0u }.take(10)
                _uiState.update {
                    it.copy(
                        searchHits = filtered,
                        searchHitsAllDomainsCount = rawHits.size,
                        recentSearches = recent
                    )
                }
            } catch (e: Throwable) {
                _uiState.update { it.copy(errorMessage = e.message) }
            }
        }
    }

    fun loadConceptDetail(nodeId: String, expandRelations: Boolean, onLoaded: (FfiConceptDetail?) -> Unit) {
        viewModelScope.launch(Dispatchers.IO) {
            val detail = try {
                core?.getConceptDetail(nodeId, expandRelations)
            } catch (e: Throwable) {
                _uiState.update { it.copy(errorMessage = e.message) }
                null
            }
            launch(Dispatchers.Main) { onLoaded(detail) }
        }
    }

    fun loadSecondHop(startNodeId: String, onLoaded: (List<FfiTraversalNode>) -> Unit) {
        viewModelScope.launch(Dispatchers.IO) {
            val nodes = try {
                core?.traverseGraph(startNodeId, 2u, 10u).orEmpty()
            } catch (_: Throwable) {
                emptyList()
            }
            launch(Dispatchers.Main) { onLoaded(nodes) }
        }
    }

    fun loadGraphSnapshot(domain: String?) {
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val snap = core?.getGraphSnapshot(domain, 18u)
                _uiState.update { it.copy(graphSnapshot = snap) }
            } catch (e: Throwable) {
                _uiState.update { it.copy(errorMessage = e.message) }
            }
        }
    }

    fun filterLibrary(
        onlyPreferred: Boolean,
        onlyFromDocs: Boolean,
        respectProfileDomains: Boolean = true
    ) {
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val raw = core?.queryLibrary(
                    domain = null,
                    onlyPreferred = onlyPreferred,
                    onlyDocumentExtracted = onlyFromDocs,
                    limit = 300u
                ).orEmpty()
                val scoped = filterItemsByDomains(raw, _uiState.value.selectedDomains, respectProfileDomains)
                _uiState.update { it.copy(libraryItems = scoped) }
            } catch (e: Throwable) {
                _uiState.update { it.copy(errorMessage = e.message) }
            }
        }
    }

    fun savePreferredTranslation(
        nodeId: String,
        language: String,
        preferredText: String,
        domain: String? = null,
        situation: String? = null,
        onDone: () -> Unit = {}
    ) {
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val engine = core ?: return@launch
                engine.setPreferredTranslation(
                    nodeId = nodeId,
                    language = language,
                    preferredText = preferredText,
                    domain = domain,
                    situation = situation,
                    note = null
                )
                refreshAllSync()
                val q = _uiState.value.query
                if (q.isNotBlank()) {
                    performSearch(q, _uiState.value.selectedDomain)
                }
                _uiState.update { it.copy(statusBanner = "Saved preferred expression: $preferredText") }
                launch(Dispatchers.Main) { onDone() }
            } catch (e: Throwable) {
                _uiState.update { it.copy(errorMessage = e.message) }
            }
        }
    }

    fun ingestDocumentUri(uri: Uri) {
        viewModelScope.launch(Dispatchers.IO) {
            _uiState.update { it.copy(isBusy = true) }
            try {
                val engine = core ?: return@launch
                val app = getApplication<Application>()
                val displayName = resolveDisplayName(uri) ?: "meeting-document.pdf"
                val tmp = File(app.cacheDir, "${UUID.randomUUID()}-$displayName")
                try {
                    app.contentResolver.openInputStream(uri)?.use { input ->
                        tmp.outputStream().use { output -> input.copyTo(output) }
                    } ?: error("Cannot read selected file")

                    val title = displayName.substringBeforeLast('.')
                    val report = engine.ingestFile(tmp.absolutePath, title)
                    refreshAllSync()
                    _uiState.update {
                        it.copy(
                            statusBanner = "Analyzed ${report.document.title}: ${report.extractedTerms} terms (${report.newNodesCreated} new, ${report.existingNodesLinked} linked)"
                        )
                    }
                } finally {
                    tmp.delete()
                }
            } catch (e: Throwable) {
                _uiState.update { it.copy(errorMessage = "Document analysis failed: ${e.message}") }
            } finally {
                _uiState.update { it.copy(isBusy = false) }
            }
        }
    }

    fun deleteDocument(documentId: String) {
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val res = core?.deleteDocument(documentId) ?: return@launch
                refreshAllSync()
                _uiState.update {
                    it.copy(statusBanner = "Deleted document (pruned ${res.prunedNodes} doc-only concepts)")
                }
            } catch (e: Throwable) {
                _uiState.update { it.copy(errorMessage = e.message) }
            }
        }
    }

    fun exportBackupToUri(uri: Uri) {
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val engine = core ?: return@launch
                val app = getApplication<Application>()
                val tmp = File(app.cacheDir, "lexora-backup-${UUID.randomUUID()}.json")
                try {
                    val manifest = engine.exportBackup(tmp.absolutePath)
                    app.contentResolver.openOutputStream(uri)?.use { out ->
                        tmp.inputStream().use { input -> input.copyTo(out) }
                    } ?: error("Cannot write to selected destination")
                    _uiState.update {
                        it.copy(statusBanner = "Backup exported (${manifest.nodeCount} concepts, SHA-256 verified)")
                    }
                } finally {
                    tmp.delete()
                }
            } catch (e: Throwable) {
                _uiState.update { it.copy(errorMessage = "Backup export failed: ${e.message}") }
            }
        }
    }

    fun restoreBackupFromUri(uri: Uri) {
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val engine = core ?: return@launch
                val app = getApplication<Application>()
                val tmp = File(app.cacheDir, "lexora-restore-${UUID.randomUUID()}.json")
                try {
                    app.contentResolver.openInputStream(uri)?.use { input ->
                        tmp.outputStream().use { out -> input.copyTo(out) }
                    } ?: error("Cannot read selected backup")
                    val manifest = engine.restoreBackup(tmp.absolutePath)
                    refreshAllSync()
                    _uiState.update {
                        it.copy(statusBanner = "Restored ${manifest.nodeCount} concepts & ${manifest.preferenceCount} preferences")
                    }
                } finally {
                    tmp.delete()
                }
            } catch (e: Throwable) {
                _uiState.update { it.copy(errorMessage = "Backup restore failed: ${e.message}") }
            }
        }
    }

    fun importPackFromUri(uri: Uri) {
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val engine = core ?: return@launch
                val app = getApplication<Application>()
                val tmp = File(app.cacheDir, "lexora-pack-${UUID.randomUUID()}.json")
                try {
                    app.contentResolver.openInputStream(uri)?.use { input ->
                        tmp.outputStream().use { out -> input.copyTo(out) }
                    } ?: error("Cannot read selected Knowledge Pack")
                    val summary = engine.importPackFile(tmp.absolutePath)
                    refreshAllSync()
                    _uiState.update {
                        it.copy(statusBanner = "Imported '${summary.title}': ${summary.nodesImported} concepts, ${summary.edgesImported} relations")
                    }
                } finally {
                    tmp.delete()
                }
            } catch (e: Throwable) {
                _uiState.update { it.copy(errorMessage = "Knowledge Pack import failed: ${e.message}") }
            }
        }
    }

    fun reloadDefaultPacks() {
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val count = core?.loadDefaultPacks() ?: return@launch
                refreshAllSync()
                _uiState.update { it.copy(statusBanner = "Synced $count verified Knowledge Pack concepts") }
            } catch (e: Throwable) {
                _uiState.update { it.copy(errorMessage = e.message) }
            }
        }
    }

    fun dismissError() {
        _uiState.update { it.copy(errorMessage = null) }
    }

    private fun resolveDisplayName(uri: Uri): String? {
        val resolver = getApplication<Application>().contentResolver
        resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
            if (cursor.moveToFirst()) {
                val idx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                if (idx >= 0) return cursor.getString(idx)
            }
        }
        return uri.lastPathSegment
    }

    override fun onCleared() {
        super.onCleared()
        try {
            core?.close()
        } catch (_: Throwable) {
        }
        core = null
    }
}
