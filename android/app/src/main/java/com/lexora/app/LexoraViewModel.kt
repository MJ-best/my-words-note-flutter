package com.lexora.app

import android.app.Application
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
    val recentSearches: List<FfiSearchHistory> = emptyList(),
    val libraryItems: List<FfiLibraryItem> = emptyList(),
    val graphSnapshot: FfiGraphSnapshot? = null,
    val documents: List<FfiDocument> = emptyList(),
    val stats: FfiEngineStats? = null,
    val isBusy: Boolean = false,
    val statusBanner: String? = null,
    val errorMessage: String? = null
)

class LexoraViewModel(application: Application) : AndroidViewModel(application) {
    private var core: LexoraCore? = null

    private val _uiState = MutableStateFlow(LexoraUiState())
    val uiState: StateFlow<LexoraUiState> = _uiState.asStateFlow()

    init {
        bootstrap()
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
        val recent = engine.recentSearches(12u)
        val docs = engine.listDocuments()
        val lib = engine.queryLibrary(
            domain = null,
            onlyPreferred = false,
            onlyDocumentExtracted = false,
            limit = 100u
        )
        val graph = engine.getGraphSnapshot(domain = null, limit = 18u)
        val st = engine.stats()
        _uiState.update {
            it.copy(
                recentSearches = recent,
                documents = docs,
                libraryItems = lib,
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

    private fun performSearch(rawQuery: String, domain: String?) {
        val trimmed = rawQuery.trim()
        if (trimmed.isEmpty()) {
            _uiState.update { it.copy(searchHits = emptyList()) }
            return
        }
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val engine = core ?: return@launch
                val hits = engine.search(
                    query = trimmed,
                    domainFilter = domain,
                    contextFilter = null,
                    limit = 25u
                )
                val recent = engine.recentSearches(12u)
                _uiState.update { it.copy(searchHits = hits, recentSearches = recent) }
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

    fun filterLibrary(onlyPreferred: Boolean, onlyFromDocs: Boolean) {
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val items = core?.queryLibrary(
                    domain = null,
                    onlyPreferred = onlyPreferred,
                    onlyDocumentExtracted = onlyFromDocs,
                    limit = 120u
                ).orEmpty()
                _uiState.update { it.copy(libraryItems = items) }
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
                    val hits = engine.search(q.trim(), _uiState.value.selectedDomain, null, 25u)
                    _uiState.update { it.copy(searchHits = hits) }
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
