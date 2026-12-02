package com.lexora.app.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.ArrowBack
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.Star
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.lexora.app.LexoraViewModel
import uniffi.lexora_ffi.FfiConceptDetail
import uniffi.lexora_ffi.FfiRelatedConcept

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ConceptDetailScreen(
    nodeId: String,
    viewModel: LexoraViewModel,
    onBack: () -> Unit,
    onNavigateConcept: (String) -> Unit
) {
    val uiState by viewModel.uiState.collectAsState()
    var detail by remember(nodeId) { mutableStateOf<FfiConceptDetail?>(null) }
    var expandRelations by remember(nodeId) { mutableStateOf(false) }
    var showAllLanguages by remember(nodeId) { mutableStateOf(false) }
    var maxHops by remember(nodeId) { mutableStateOf(1) }
    var hop2Nodes by remember(nodeId) { mutableStateOf<List<FfiRelatedConcept>>(emptyList()) }
    var showingAddDialog by remember { mutableStateOf(false) }
    var customLang by remember { mutableStateOf("ko") }
    var customText by remember { mutableStateOf("") }

    fun reload() {
        viewModel.loadConceptDetail(nodeId, expandRelations) { loaded ->
            detail = loaded
        }
    }

    LaunchedEffect(nodeId, expandRelations) {
        reload()
    }

    LaunchedEffect(nodeId, maxHops) {
        if (maxHops == 2 && hop2Nodes.isEmpty()) {
            viewModel.loadSecondHop(nodeId) { traversed ->
                hop2Nodes = traversed.filter { it.hop == 2u }.map { it.concept }
            }
        }
    }

    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text(detail?.canonicalName ?: "Concept", maxLines = 1) },
                navigationIcon = {
                    IconButton(onClick = onBack) {
                        Icon(Icons.AutoMirrored.Outlined.ArrowBack, contentDescription = "Back")
                    }
                }
            )
        }
    ) { innerPadding ->
        val d = detail
        if (d == null) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(innerPadding),
                contentAlignment = Alignment.Center
            ) {
                CircularProgressIndicator()
            }
        } else {
            val filteredCandidates = remember(d.translations, uiState.selectedLanguages) {
                com.lexora.app.InterpreterProfileHelpers.filterTranslations(d.translations, uiState.selectedLanguages)
            }
            val visibleCandidates = if (showAllLanguages) d.translations else filteredCandidates
            val hiddenLanguageCount = (d.translations.size - filteredCandidates.size).coerceAtLeast(0)

            LazyColumn(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(innerPadding),
                contentPadding = PaddingValues(16.dp),
                verticalArrangement = Arrangement.spacedBy(14.dp)
            ) {
                // Ontology taxonomy + description
                item {
                    Card(
                        shape = RoundedCornerShape(14.dp),
                        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
                    ) {
                        Column(
                            modifier = Modifier.padding(14.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.SpaceBetween
                            ) {
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                                ) {
                                    Surface(shape = CircleShape, color = MaterialTheme.colorScheme.primaryContainer) {
                                        Text(
                                            d.primaryDomain,
                                            fontSize = 12.sp,
                                            fontWeight = FontWeight.SemiBold,
                                            color = MaterialTheme.colorScheme.onPrimaryContainer,
                                            modifier = Modifier.padding(horizontal = 9.dp, vertical = 3.dp)
                                        )
                                    }
                                    Row(
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.spacedBy(4.dp)
                                    ) {
                                        Box(
                                            modifier = Modifier
                                                .size(6.dp)
                                                .clip(CircleShape)
                                                .background(OntologyStyle.nodeColor(d.nodeType))
                                        )
                                        Text(d.nodeType, fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    }
                                }
                                VerificationBadgeChip(d.verificationStatus)
                            }

                            if (d.broaderConcepts.isNotEmpty()) {
                                Row(
                                    modifier = Modifier.horizontalScroll(rememberScrollState()),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                                ) {
                                    d.broaderConcepts.forEach { parent ->
                                        Text(
                                            text = "${OntologyStyle.shortPredicate(parent.relationType)}: ${parent.canonicalName}",
                                            fontSize = 12.sp,
                                            fontWeight = FontWeight.Medium,
                                            color = MaterialTheme.colorScheme.primary,
                                            modifier = Modifier.clickable { onNavigateConcept(parent.nodeId) }
                                        )
                                    }
                                }
                            }

                            Text(d.description, style = MaterialTheme.typography.bodyMedium)
                        }
                    }
                }

                // Minimalist Interactive Concept Ego-Graph
                if (d.relatedConcepts.isNotEmpty()) {
                    item {
                        ConceptEgoGraphCard(
                            detail = d,
                            hop2Nodes = hop2Nodes,
                            maxHops = maxHops,
                            onHopsChange = { maxHops = it },
                            onSelectNode = onNavigateConcept
                        )
                    }
                }

                // Translation Candidates + ★ Personal Preference
                item {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        Text(
                            "Translation Candidates",
                            style = MaterialTheme.typography.labelLarge,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                        if (!showAllLanguages && uiState.selectedLanguages.size < com.lexora.app.InterpreterLanguage.entries.size) {
                            Text(
                                "· ${com.lexora.app.InterpreterProfileHelpers.languageSummary(uiState.selectedLanguages)}",
                                style = MaterialTheme.typography.labelMedium,
                                color = MaterialTheme.colorScheme.primary
                            )
                        }
                    }
                }
                item {
                    Card(
                        shape = RoundedCornerShape(14.dp),
                        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
                    ) {
                        Column {
                            visibleCandidates.forEachIndexed { idx, tr ->
                                if (idx > 0) HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                                Row(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(horizontal = 14.dp, vertical = 10.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.SpaceBetween
                                ) {
                                    Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                        Row(
                                            verticalAlignment = Alignment.CenterVertically,
                                            horizontalArrangement = Arrangement.spacedBy(6.dp)
                                        ) {
                                            Surface(
                                                shape = RoundedCornerShape(4.dp),
                                                color = MaterialTheme.colorScheme.surfaceVariant
                                            ) {
                                                Text(
                                                    tr.language.uppercase(),
                                                    fontSize = 11.sp,
                                                    fontWeight = FontWeight.Bold,
                                                    modifier = Modifier.padding(horizontal = 5.dp, vertical = 2.dp)
                                                )
                                            }
                                            Text(
                                                tr.text,
                                                fontWeight = if (tr.isUserPreferred) FontWeight.SemiBold else FontWeight.Normal
                                            )
                                            if (tr.situation != null) {
                                                Text(
                                                    "· ${tr.situation}",
                                                    fontSize = 12.sp,
                                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                                )
                                            }
                                        }
                                        if (tr.note != null) {
                                            Text(
                                                tr.note!!,
                                                fontSize = 12.sp,
                                                color = MaterialTheme.colorScheme.onSurfaceVariant
                                            )
                                        }
                                    }
                                    IconButton(
                                        onClick = {
                                            viewModel.savePreferredTranslation(
                                                nodeId = d.nodeId,
                                                language = tr.language,
                                                preferredText = tr.text,
                                                domain = tr.domain,
                                                situation = tr.situation
                                            ) { reload() }
                                        }
                                    ) {
                                        Icon(
                                            imageVector = Icons.Outlined.Star,
                                            contentDescription = "Set preferred",
                                            tint = if (tr.isUserPreferred) LexoraAmber else MaterialTheme.colorScheme.outline
                                        )
                                    }
                                }
                            }
                            if (hiddenLanguageCount > 0) {
                                HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                                TextButton(
                                    onClick = { showAllLanguages = !showAllLanguages },
                                    modifier = Modifier.fillMaxWidth()
                                ) {
                                    Text(
                                        if (showAllLanguages) "선택한 언어만 보기" else "다른 언어 +${hiddenLanguageCount}개 보기",
                                        color = MaterialTheme.colorScheme.onSurfaceVariant
                                    )
                                }
                            }
                            HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                            TextButton(
                                onClick = {
                                    customLang = com.lexora.app.InterpreterProfileHelpers
                                        .orderedLanguages(uiState.selectedLanguages)
                                        .firstOrNull()?.code ?: "ko"
                                    showingAddDialog = true
                                },
                                modifier = Modifier.fillMaxWidth()
                            ) {
                                Icon(Icons.Outlined.Add, contentDescription = null)
                                Spacer(Modifier.width(6.dp))
                                Text("나만의 선호 표현 추가")
                            }
                        }
                    }
                }

                // Related Concepts List
                if (d.relatedConcepts.isNotEmpty()) {
                    item {
                        Text(
                            "Related Concepts (${d.relatedConcepts.size}/${d.totalRelationCount})",
                            style = MaterialTheme.typography.labelLarge,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                    items(d.relatedConcepts, key = { it.edgeId }) { rel ->
                        Card(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable { onNavigateConcept(rel.nodeId) },
                            shape = RoundedCornerShape(12.dp),
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
                        ) {
                            Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(3.dp)) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Text(rel.canonicalName, fontWeight = FontWeight.Medium)
                                    Text(
                                        OntologyStyle.shortPredicate(rel.relationType),
                                        fontSize = 12.sp,
                                        color = if (OntologyStyle.isContrast(rel.relationType)) LexoraAmber else MaterialTheme.colorScheme.onSurfaceVariant
                                    )
                                }
                                if (rel.note != null) {
                                    Text(rel.note!!, fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                }
                            }
                        }
                    }
                    if (!expandRelations && d.totalRelationCount.toInt() > d.relatedConcepts.size) {
                        item {
                            TextButton(onClick = { expandRelations = true }) {
                                Text("Show all ${d.totalRelationCount} relations")
                            }
                        }
                    }
                }

                // Provenance & Evidence
                if (d.sources.isNotEmpty()) {
                    item {
                        Text(
                            "Provenance & Evidence",
                            style = MaterialTheme.typography.labelLarge,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                    items(d.sources, key = { it.id }) { src ->
                        Card(
                            shape = RoundedCornerShape(12.dp),
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
                        ) {
                            Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Text(src.title, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, modifier = Modifier.weight(1f))
                                    VerificationBadgeChip(src.verificationStatus)
                                }
                                if (src.location != null) {
                                    Text(src.location!!, fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                }
                                if (src.excerpt != null) {
                                    Text(
                                        "\"${src.excerpt}\"",
                                        fontSize = 12.sp,
                                        fontStyle = FontStyle.Italic,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant
                                    )
                                }
                                if (src.translation != null) {
                                    Text("→ ${src.translation}", fontSize = 12.sp)
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if (showingAddDialog && detail != null) {
        val current = detail!!
        AlertDialog(
            onDismissRequest = { showingAddDialog = false },
            title = { Text("Personal Preference") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        listOf("ko", "en", "ja", "ru").forEach { lang ->
                            FilterChip(
                                selected = customLang == lang,
                                onClick = { customLang = lang },
                                label = { Text(lang.uppercase()) }
                            )
                        }
                    }
                    OutlinedTextField(
                        value = customText,
                        onValueChange = { customText = it },
                        label = { Text("Preferred expression") },
                        singleLine = true
                    )
                }
            },
            confirmButton = {
                Button(
                    onClick = {
                        val trimmed = customText.trim()
                        if (trimmed.isNotEmpty()) {
                            viewModel.savePreferredTranslation(
                                nodeId = current.nodeId,
                                language = customLang,
                                preferredText = trimmed,
                                domain = current.primaryDomain
                            ) {
                                customText = ""
                                showingAddDialog = false
                                reload()
                            }
                        }
                    }
                ) {
                    Text("Save")
                }
            },
            dismissButton = {
                TextButton(onClick = { showingAddDialog = false }) {
                    Text("Cancel")
                }
            }
        )
    }
}

@Composable
fun VerificationBadgeChip(status: String) {
    val color = when (status) {
        "Verified" -> LexoraGreen
        "UserPreferred" -> LexoraAmber
        "SourceDerived" -> Color(0xFF2563EB)
        else -> Color(0xFF64748B)
    }
    Surface(
        shape = CircleShape,
        color = color.copy(alpha = 0.14f)
    ) {
        Text(
            text = status,
            fontSize = 11.sp,
            fontWeight = FontWeight.SemiBold,
            color = color,
            modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp)
        )
    }
}
