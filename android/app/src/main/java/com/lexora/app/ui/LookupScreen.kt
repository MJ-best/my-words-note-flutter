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
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.Search
import androidx.compose.material.icons.outlined.Star
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.lexora.app.LexoraUiState
import uniffi.lexora_ffi.FfiSearchHit

private val QUICK_DOMAINS = listOf("Networking", "AI / ML", "Business", "Medicine", "Law")

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun LookupScreen(
    state: LexoraUiState,
    onQueryChange: (String) -> Unit,
    onSelectDomain: (String?) -> Unit,
    onOpenConcept: (String) -> Unit
) {
    Column(modifier = Modifier.fillMaxSize()) {
        TopAppBar(
            title = { Text("LEXORA", fontWeight = FontWeight.Bold) }
        )

        OutlinedTextField(
            value = state.query,
            onValueChange = onQueryChange,
            placeholder = { Text("Search terminology, acronyms, or concepts") },
            leadingIcon = { Icon(Icons.Outlined.Search, contentDescription = null) },
            trailingIcon = {
                if (state.query.isNotEmpty()) {
                    IconButton(onClick = { onQueryChange("") }) {
                        Icon(Icons.Outlined.Close, contentDescription = "Clear")
                    }
                }
            },
            singleLine = true,
            shape = RoundedCornerShape(14.dp),
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp)
        )

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState())
                .padding(horizontal = 16.dp, vertical = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            FilterChip(
                selected = state.selectedDomain == null,
                onClick = { onSelectDomain(null) },
                label = { Text("All", fontSize = 12.sp) }
            )
            QUICK_DOMAINS.forEach { dom ->
                FilterChip(
                    selected = state.selectedDomain == dom,
                    onClick = { onSelectDomain(dom) },
                    label = { Text(dom, fontSize = 12.sp) }
                )
            }
        }

        if (state.query.isBlank()) {
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(16.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                if (state.recentSearches.isNotEmpty()) {
                    item {
                        Text(
                            "Recent Lookups",
                            style = MaterialTheme.typography.labelLarge,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                    items(state.recentSearches, key = { it.id }) { item ->
                        Card(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable { onQueryChange(item.query) },
                            shape = RoundedCornerShape(12.dp),
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
                        ) {
                            Row(
                                modifier = Modifier.padding(horizontal = 14.dp, vertical = 12.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.SpaceBetween
                            ) {
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(10.dp)
                                ) {
                                    Icon(
                                        Icons.Outlined.Search,
                                        contentDescription = null,
                                        tint = MaterialTheme.colorScheme.onSurfaceVariant
                                    )
                                    Text(item.query, style = MaterialTheme.typography.bodyMedium)
                                }
                                Text(
                                    "${item.resultCount}",
                                    style = MaterialTheme.typography.labelMedium,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                            }
                        }
                    }
                } else {
                    item {
                        Card(
                            shape = RoundedCornerShape(14.dp),
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
                        ) {
                            Column(
                                modifier = Modifier.padding(16.dp),
                                verticalArrangement = Arrangement.spacedBy(8.dp)
                            ) {
                                Text("Instant Offline Interpreter Lookup", fontWeight = FontWeight.SemiBold)
                                Text(
                                    "Try searching ECMP, RDMA, Alignment, defendant, or 진통제.",
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    listOf("ECMP", "Alignment", "진통제", "defendant").forEach { sample ->
                                        AssistChip(
                                            onClick = { onQueryChange(sample) },
                                            label = { Text(sample, fontSize = 12.sp) }
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            }
        } else if (state.searchHits.isEmpty()) {
            Box(modifier = Modifier.fillMaxSize().padding(24.dp), contentAlignment = Alignment.Center) {
                Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text("No local match", fontWeight = FontWeight.SemiBold)
                    Text(
                        "Import a meeting PDF in Documents or add a domain Knowledge Pack in Settings.",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
            }
        } else {
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(16.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                val first = state.searchHits.firstOrNull()
                if (first != null && first.polysemyCount > 1u) {
                    item {
                        PolysemyForkCard(
                            query = state.query.trim(),
                            hits = state.searchHits,
                            onSelectNode = onOpenConcept
                        )
                    }
                }
                items(state.searchHits, key = { it.nodeId }) { hit ->
                    LookupHitCard(hit = hit, onClick = { onOpenConcept(hit.nodeId) })
                }
            }
        }
    }
}

@Composable
private fun LookupHitCard(hit: FfiSearchHit, onClick: () -> Unit) {
    Card(
        modifier = Modifier
            .fillMaxWidth()
            .clickable(onClick = onClick),
        shape = RoundedCornerShape(14.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
    ) {
        Column(
            modifier = Modifier.padding(14.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Row(
                    modifier = Modifier.weight(1f),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    Box(
                        modifier = Modifier
                            .size(7.dp)
                            .clip(CircleShape)
                            .background(OntologyStyle.nodeColor(hit.nodeType))
                    )
                    Text(
                        text = hit.acronym ?: hit.canonicalName,
                        style = MaterialTheme.typography.titleMedium,
                        fontWeight = FontWeight.SemiBold
                    )
                    if (hit.acronym != null) {
                        Text(
                            text = hit.canonicalName,
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                    }
                }
                Surface(
                    shape = CircleShape,
                    color = MaterialTheme.colorScheme.primaryContainer
                ) {
                    Text(
                        text = hit.primaryDomain,
                        fontSize = 11.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = MaterialTheme.colorScheme.onPrimaryContainer,
                        modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp)
                    )
                }
            }

            val pref = hit.preferredTranslation
            val top = hit.topTranslations.firstOrNull()
            if (pref != null) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                    Icon(Icons.Outlined.Star, contentDescription = null, tint = LexoraAmber, modifier = Modifier.size(16.dp))
                    Text(pref, fontWeight = FontWeight.SemiBold, color = LexoraAmber, fontSize = 14.sp)
                }
            } else if (top != null) {
                Text("[${top.language}] ${top.text}", fontWeight = FontWeight.SemiBold, fontSize = 14.sp)
            }

            if (hit.summary.isNotBlank()) {
                Text(
                    text = hit.summary,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis
                )
            }

            if (hit.relatedPreview.isNotEmpty()) {
                Row(
                    modifier = Modifier.horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    hit.relatedPreview.take(4).forEach { rel ->
                        val isContrast = OntologyStyle.isContrast(rel.relationType)
                        Surface(
                            shape = RoundedCornerShape(6.dp),
                            color = if (isContrast) LexoraAmber.copy(alpha = 0.12f) else MaterialTheme.colorScheme.surfaceVariant
                        ) {
                            Text(
                                text = "${OntologyStyle.shortPredicate(rel.relationType)} ${rel.canonicalName}",
                                fontSize = 11.sp,
                                color = if (isContrast) LexoraAmber else MaterialTheme.colorScheme.onSurfaceVariant,
                                fontWeight = if (isContrast) FontWeight.SemiBold else FontWeight.Normal,
                                modifier = Modifier.padding(horizontal = 7.dp, vertical = 3.dp)
                            )
                        }
                    }
                }
            }
        }
    }
}
