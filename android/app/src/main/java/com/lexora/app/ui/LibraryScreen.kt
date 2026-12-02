package com.lexora.app.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.lexora.app.LexoraUiState

private enum class LibraryFilterMode(val label: String) {
    All("All"),
    Graph("Graph"),
    Preferred("Preferred ★"),
    FromDocs("From Docs")
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun LibraryScreen(
    state: LexoraUiState,
    onFilterLibrary: (onlyPreferred: Boolean, onlyFromDocs: Boolean) -> Unit,
    onLoadGraph: (String?) -> Unit,
    onOpenConcept: (String) -> Unit
) {
    var mode by remember { mutableStateOf(LibraryFilterMode.All) }
    var graphDomain by remember { mutableStateOf<String?>(null) }

    LaunchedEffect(mode) {
        when (mode) {
            LibraryFilterMode.All -> onFilterLibrary(false, false)
            LibraryFilterMode.Preferred -> onFilterLibrary(true, false)
            LibraryFilterMode.FromDocs -> onFilterLibrary(false, true)
            LibraryFilterMode.Graph -> onLoadGraph(graphDomain)
        }
    }

    Column(modifier = Modifier.fillMaxSize()) {
        TopAppBar(title = { Text("Library", fontWeight = FontWeight.Bold) })

        SingleChoiceSegmentedButtonRow(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp, vertical = 6.dp)
        ) {
            LibraryFilterMode.entries.forEachIndexed { idx, item ->
                SegmentedButton(
                    selected = mode == item,
                    onClick = { mode = item },
                    shape = SegmentedButtonDefaults.itemShape(idx, LibraryFilterMode.entries.size),
                    label = { Text(item.label, fontSize = 12.sp, maxLines = 1) }
                )
            }
        }

        if (mode == LibraryFilterMode.Graph) {
            OntologyGraphExplorer(
                snapshot = state.graphSnapshot,
                selectedDomain = graphDomain,
                onDomainChange = {
                    graphDomain = it
                    onLoadGraph(it)
                },
                onOpenConcept = onOpenConcept
            )
        } else {
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(16.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                items(state.libraryItems, key = { it.nodeId }) { item ->
                    Card(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clickable { onOpenConcept(item.nodeId) },
                        shape = RoundedCornerShape(12.dp),
                        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
                    ) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 14.dp, vertical = 11.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween
                        ) {
                            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                                ) {
                                    Box(
                                        modifier = Modifier
                                            .size(6.dp)
                                            .clip(CircleShape)
                                            .background(OntologyStyle.nodeColor(item.nodeType))
                                    )
                                    Text(item.acronym ?: item.canonicalName, fontWeight = FontWeight.SemiBold)
                                }
                                val pref = item.preferredTranslation
                                if (pref != null) {
                                    Text("★ $pref", fontSize = 12.sp, color = LexoraAmber, fontWeight = FontWeight.Medium)
                                } else if (item.topTranslation != null) {
                                    Text(item.topTranslation!!, fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                }
                            }
                            Surface(
                                shape = CircleShape,
                                color = MaterialTheme.colorScheme.surfaceVariant
                            ) {
                                Text(
                                    item.primaryDomain,
                                    fontSize = 11.sp,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp)
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}
