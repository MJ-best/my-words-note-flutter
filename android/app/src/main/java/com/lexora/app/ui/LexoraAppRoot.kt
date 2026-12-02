package com.lexora.app.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.List
import androidx.compose.material.icons.outlined.Create
import androidx.compose.material.icons.outlined.Search
import androidx.compose.material.icons.outlined.Settings
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import com.lexora.app.LexoraViewModel

enum class LexoraTab(val label: String) {
    Lookup("Lookup"),
    Library("Library"),
    Documents("Documents"),
    Settings("Settings")
}

@Composable
fun LexoraAppRoot(viewModel: LexoraViewModel) {
    val uiState by viewModel.uiState.collectAsState()
    var activeTab by remember { mutableStateOf(LexoraTab.Lookup) }
    val conceptStack = remember { mutableStateListOf<String>() }

    BackHandler(enabled = conceptStack.isNotEmpty()) {
        conceptStack.removeAt(conceptStack.lastIndex)
    }

    if (uiState.errorMessage != null) {
        AlertDialog(
            onDismissRequest = { viewModel.dismissError() },
            title = { Text("LEXORA") },
            text = { Text(uiState.errorMessage ?: "") },
            confirmButton = {
                TextButton(onClick = { viewModel.dismissError() }) {
                    Text("OK")
                }
            }
        )
    }

    if (!uiState.hasCompletedOnboarding || uiState.showingSetupSheet) {
        WelcomeSetupDialog(
            state = uiState,
            onToggleLanguage = viewModel::toggleLanguage,
            onApplyLanguagePreset = viewModel::applyLanguagePreset,
            onToggleDomain = viewModel::togglePreferredDomain,
            onSelectAllDomains = viewModel::selectAllDomains,
            onComplete = viewModel::completeOnboarding,
            onDismiss = viewModel::closeSetupSheet
        )
    }

    val currentConceptId = conceptStack.lastOrNull()
    if (currentConceptId != null) {
        ConceptDetailScreen(
            nodeId = currentConceptId,
            viewModel = viewModel,
            onBack = { conceptStack.removeAt(conceptStack.lastIndex) },
            onNavigateConcept = { nextId -> conceptStack.add(nextId) }
        )
    } else {
        Scaffold(
            bottomBar = {
                NavigationBar {
                    LexoraTab.entries.forEach { tab ->
                        val icon = when (tab) {
                            LexoraTab.Lookup -> Icons.Outlined.Search
                            LexoraTab.Library -> Icons.AutoMirrored.Outlined.List
                            LexoraTab.Documents -> Icons.Outlined.Create
                            LexoraTab.Settings -> Icons.Outlined.Settings
                        }
                        NavigationBarItem(
                            selected = activeTab == tab,
                            onClick = { activeTab = tab },
                            icon = { Icon(icon, contentDescription = tab.label) },
                            label = { Text(tab.label) }
                        )
                    }
                }
            }
        ) { innerPadding ->
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(innerPadding)
            ) {
                when (activeTab) {
                    LexoraTab.Lookup -> LookupScreen(
                        state = uiState,
                        onQueryChange = viewModel::updateQuery,
                        onSelectDomain = viewModel::selectDomain,
                        onOpenConcept = { conceptStack.add(it) },
                        onOpenSetup = viewModel::openSetupSheet,
                        onSetShowHomeGuide = viewModel::setShowHomeGuide
                    )
                    LexoraTab.Library -> LibraryScreen(
                        state = uiState,
                        onFilterLibrary = viewModel::filterLibrary,
                        onLoadGraph = viewModel::loadGraphSnapshot,
                        onOpenConcept = { conceptStack.add(it) },
                        onOpenSetup = viewModel::openSetupSheet
                    )
                    LexoraTab.Documents -> DocumentsScreen(
                        state = uiState,
                        onImportUri = viewModel::ingestDocumentUri,
                        onDeleteDocument = viewModel::deleteDocument
                    )
                    LexoraTab.Settings -> SettingsScreen(
                        state = uiState,
                        onOpenSetup = viewModel::openSetupSheet,
                        onSetShowHomeGuide = viewModel::setShowHomeGuide,
                        onExportBackup = viewModel::exportBackupToUri,
                        onRestoreBackup = viewModel::restoreBackupFromUri,
                        onImportPack = viewModel::importPackFromUri,
                        onReloadDefaultPacks = viewModel::reloadDefaultPacks
                    )
                }
            }
        }
    }
}
