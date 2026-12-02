package com.lexora.app.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Settings
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.lexora.app.InterpreterProfileHelpers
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
    onFilterLibrary: (onlyPreferred: Boolean, onlyFromDocs: Boolean, respectProfileDomains: Boolean) -> Unit,
    onLoadGraph: (String?) -> Unit,
    onOpenConcept: (String) -> Unit,
    onOpenSetup: () -> Unit
) {
    var mode by remember { mutableStateOf(LibraryFilterMode.All) }
    var showAllDomains by remember { mutableStateOf(false) }
    var graphDomain by remember {
        mutableStateOf(InterpreterProfileHelpers.orderedDomains(state.selectedDomains).firstOrNull()?.rawValue)
    }

    LaunchedEffect(state.selectedDomains) {
        showAllDomains = false
        val firstSelected = InterpreterProfileHelpers.orderedDomains(state.selectedDomains).firstOrNull()?.rawValue
        graphDomain = firstSelected
        if (mode == LibraryFilterMode.Graph) {
            onLoadGraph(firstSelected)
        }
    }

    LaunchedEffect(mode, showAllDomains, state.selectedDomains) {
        when (mode) {
            LibraryFilterMode.All -> onFilterLibrary(false, false, !showAllDomains)
            LibraryFilterMode.Preferred -> onFilterLibrary(true, false, !showAllDomains)
            LibraryFilterMode.FromDocs -> onFilterLibrary(false, true, !showAllDomains)
            LibraryFilterMode.Graph -> onLoadGraph(graphDomain)
        }
    }

    Column(modifier = Modifier.fillMaxSize()) {
        TopAppBar(
            title = { Text("Library", fontWeight = FontWeight.Bold) },
            actions = {
                IconButton(onClick = onOpenSetup) {
                    Icon(Icons.Outlined.Settings, contentDescription = "언어 및 분야 설정")
                }
            }
        )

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

        if (state.selectedDomains.isNotEmpty() && mode != LibraryFilterMode.Graph) {
            Surface(
                color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.55f),
                modifier = Modifier.fillMaxWidth()
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Text(
                        text = if (showAllDomains) "전체 분야 표시 중"
                        else "분야: ${InterpreterProfileHelpers.domainSummary(state.selectedDomains)}",
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Medium,
                        color = if (showAllDomains) MaterialTheme.colorScheme.onSurfaceVariant
                        else MaterialTheme.colorScheme.onSurface,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f)
                    )
                    TextButton(
                        onClick = { showAllDomains = !showAllDomains },
                        contentPadding = PaddingValues(horizontal = 8.dp, vertical = 2.dp)
                    ) {
                        Text(
                            if (showAllDomains) "내 분야만" else "전체 보기",
                            fontSize = 12.sp,
                            fontWeight = FontWeight.SemiBold
                        )
                    }
                }
            }
            HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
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
        } else if (state.libraryItems.isEmpty()) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(24.dp),
                contentAlignment = Alignment.Center
            ) {
                Column(
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    Text("표시할 용어가 없습니다", fontWeight = FontWeight.SemiBold)
                    Text(
                        if (state.selectedDomains.isNotEmpty() && !showAllDomains)
                            "선택한 통역 분야에 해당하는 항목이 없습니다. 상단에서 '전체 보기'를 눌러 확인할 수 있습니다."
                        else
                            "검색에서 ★ 선호 표현을 고정하거나 Documents 탭에서 회의 문서를 추가해 보세요.",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
            }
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

