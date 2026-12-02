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
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.Info
import androidx.compose.material.icons.outlined.Search
import androidx.compose.material.icons.outlined.Settings
import androidx.compose.material.icons.outlined.Star
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.lexora.app.InterpreterDomain
import com.lexora.app.InterpreterProfileHelpers
import com.lexora.app.LexoraUiState
import uniffi.lexora_ffi.FfiSearchHit
import uniffi.lexora_ffi.FfiTranslationCandidate

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun LookupScreen(
    state: LexoraUiState,
    onQueryChange: (String) -> Unit,
    onSelectDomain: (String?) -> Unit,
    onOpenConcept: (String) -> Unit,
    onOpenSetup: () -> Unit,
    onSetShowHomeGuide: (Boolean) -> Unit
) {
    val focusManager = LocalFocusManager.current
    val keyboardController = LocalSoftwareKeyboardController.current
    var isSearchFocused by remember { mutableStateOf(false) }

    fun dismissKeyboard() {
        focusManager.clearFocus()
        keyboardController?.hide()
    }

    Column(modifier = Modifier.fillMaxSize()) {
        TopAppBar(
            title = { Text("LEXORA", fontWeight = FontWeight.Bold) },
            actions = {
                TextButton(
                    onClick = {
                        dismissKeyboard()
                        onOpenSetup()
                    }
                ) {
                    Icon(
                        Icons.Outlined.Settings,
                        contentDescription = "언어 및 분야 설정",
                        modifier = Modifier.size(16.dp)
                    )
                    Spacer(Modifier.width(4.dp))
                    Text(
                        InterpreterProfileHelpers.languageSummary(state.selectedLanguages),
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Medium
                    )
                }
            }
        )

        // Search field + explicit Done button whenever keyboard/focus is active
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            OutlinedTextField(
                value = state.query,
                onValueChange = onQueryChange,
                placeholder = { Text("용어 · 약어 · 다국어 검색", maxLines = 1, overflow = TextOverflow.Ellipsis) },
                leadingIcon = { Icon(Icons.Outlined.Search, contentDescription = null) },
                trailingIcon = {
                    if (state.query.isNotEmpty()) {
                        IconButton(onClick = { onQueryChange("") }) {
                            Icon(Icons.Outlined.Close, contentDescription = "지우기")
                        }
                    }
                },
                singleLine = true,
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                keyboardActions = KeyboardActions(onSearch = { dismissKeyboard() }),
                shape = RoundedCornerShape(14.dp),
                modifier = Modifier
                    .weight(1f)
                    .onFocusChanged { isSearchFocused = it.isFocused }
            )
            if (isSearchFocused) {
                TextButton(onClick = { dismissKeyboard() }) {
                    Text("완료", fontWeight = FontWeight.SemiBold)
                }
            }
        }

        // Domain chips synchronized with user's selected domains
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState())
                .padding(horizontal = 16.dp, vertical = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            if (state.selectedDomains.isEmpty()) {
                FilterChip(
                    selected = state.selectedDomain == null,
                    onClick = {
                        dismissKeyboard()
                        onSelectDomain(null)
                    },
                    label = { Text("전체", fontSize = 12.sp) }
                )
                InterpreterDomain.entries.forEach { dom ->
                    FilterChip(
                        selected = state.selectedDomain == dom.rawValue,
                        onClick = {
                            dismissKeyboard()
                            onSelectDomain(dom.rawValue)
                        },
                        label = { Text(dom.koreanTitle, fontSize = 12.sp) }
                    )
                }
            } else {
                val activeDomains = InterpreterProfileHelpers.orderedDomains(state.selectedDomains)
                if (activeDomains.size > 1) {
                    FilterChip(
                        selected = state.selectedDomain == null,
                        onClick = {
                            dismissKeyboard()
                            onSelectDomain(null)
                        },
                        label = { Text("내 분야 (${activeDomains.size})", fontSize = 12.sp) }
                    )
                }
                activeDomains.forEach { dom ->
                    val chipValue = if (activeDomains.size == 1) null else dom.rawValue
                    FilterChip(
                        selected = state.selectedDomain == chipValue,
                        onClick = {
                            dismissKeyboard()
                            onSelectDomain(chipValue)
                        },
                        label = { Text(dom.koreanTitle, fontSize = 12.sp) }
                    )
                }
                FilterChip(
                    selected = state.selectedDomain == InterpreterProfileHelpers.ALL_DOMAINS_OVERRIDE,
                    onClick = {
                        dismissKeyboard()
                        onSelectDomain(InterpreterProfileHelpers.ALL_DOMAINS_OVERRIDE)
                    },
                    label = { Text("전체 분야", fontSize = 12.sp) }
                )
            }
        }

        if (state.query.isBlank()) {
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(16.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                // 1. Active Language & Domain Profile Strip
                item {
                    Card(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clickable {
                                dismissKeyboard()
                                onOpenSetup()
                            },
                        shape = RoundedCornerShape(14.dp),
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
                            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(5.dp)) {
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                                ) {
                                    Text(
                                        "언어",
                                        fontSize = 11.sp,
                                        fontWeight = FontWeight.SemiBold,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant
                                    )
                                    InterpreterProfileHelpers.orderedLanguages(state.selectedLanguages).forEach { lang ->
                                        Surface(
                                            shape = RoundedCornerShape(4.dp),
                                            color = MaterialTheme.colorScheme.primary.copy(alpha = 0.12f)
                                        ) {
                                            Text(
                                                lang.codeBadge,
                                                fontSize = 10.sp,
                                                fontWeight = FontWeight.Bold,
                                                color = MaterialTheme.colorScheme.primary,
                                                modifier = Modifier.padding(horizontal = 6.dp, vertical = 2.dp)
                                            )
                                        }
                                    }
                                }
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                                ) {
                                    Text(
                                        "분야",
                                        fontSize = 11.sp,
                                        fontWeight = FontWeight.SemiBold,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant
                                    )
                                    Text(
                                        InterpreterProfileHelpers.domainSummary(state.selectedDomains),
                                        fontSize = 12.sp,
                                        fontWeight = FontWeight.Medium,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis
                                    )
                                }
                            }
                            Surface(
                                shape = CircleShape,
                                color = MaterialTheme.colorScheme.primary.copy(alpha = 0.10f)
                            ) {
                                Text(
                                    "변경",
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    color = MaterialTheme.colorScheme.primary,
                                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp)
                                )
                            }
                        }
                    }
                }

                // 2. Interactive Quick Demo & Guide Card
                if (state.showHomeGuide) {
                    item {
                        val demos = InterpreterProfileHelpers.demoPrompts(
                            selectedDomains = state.selectedDomains,
                            languages = state.selectedLanguages
                        )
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
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Row(
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.spacedBy(6.dp)
                                    ) {
                                        Icon(
                                            Icons.Outlined.Info,
                                            contentDescription = null,
                                            tint = MaterialTheme.colorScheme.primary,
                                            modifier = Modifier.size(16.dp)
                                        )
                                        Text(
                                            "빠른 체험 · 사용 가이드",
                                            fontWeight = FontWeight.SemiBold,
                                            fontSize = 14.sp
                                        )
                                    }
                                    IconButton(
                                        onClick = { onSetShowHomeGuide(false) },
                                        modifier = Modifier.size(24.dp)
                                    ) {
                                        Icon(
                                            Icons.Outlined.Close,
                                            contentDescription = "가이드 숨기기",
                                            modifier = Modifier.size(16.dp),
                                            tint = MaterialTheme.colorScheme.onSurfaceVariant
                                        )
                                    }
                                }
                                Text(
                                    "아래 예시 용어를 탭하면 동음이의어 분기·다국어 대역어·지식 그래프를 오프라인에서 바로 체험할 수 있습니다.",
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                                Row(
                                    modifier = Modifier.horizontalScroll(rememberScrollState()),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                                ) {
                                    demos.forEach { demo ->
                                        Surface(
                                            modifier = Modifier
                                                .clip(RoundedCornerShape(10.dp))
                                                .clickable {
                                                    dismissKeyboard()
                                                    onQueryChange(demo.query)
                                                },
                                            shape = RoundedCornerShape(10.dp),
                                            color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.55f),
                                            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
                                        ) {
                                            Column(
                                                modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                                                verticalArrangement = Arrangement.spacedBy(1.dp)
                                            ) {
                                                Text(demo.query, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                                                Text(
                                                    demo.subtitle,
                                                    fontSize = 10.sp,
                                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                                )
                                            }
                                        }
                                    }
                                }
                                Text(
                                    "★ 개념 상세에서 선호 표현 고정 · Library → Graph에서 연관 용어 탐색",
                                    fontSize = 11.sp,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                            }
                        }
                    }
                } else {
                    item {
                        TextButton(
                            onClick = {
                                dismissKeyboard()
                                onSetShowHomeGuide(true)
                            }
                        ) {
                            Icon(Icons.Outlined.Info, contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(6.dp))
                            Text("빠른 체험 · 가이드 다시 보기", fontSize = 12.sp)
                        }
                    }
                }

                // 3. Clean Recent Lookups (only resultCount > 0)
                if (state.recentSearches.isNotEmpty()) {
                    item {
                        Text(
                            "최근 검색",
                            style = MaterialTheme.typography.labelLarge,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                    items(state.recentSearches, key = { it.id }) { item ->
                        Card(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable {
                                    dismissKeyboard()
                                    onQueryChange(item.query)
                                },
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
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(10.dp)
                                ) {
                                    Icon(
                                        Icons.Outlined.Search,
                                        contentDescription = null,
                                        tint = MaterialTheme.colorScheme.onSurfaceVariant,
                                        modifier = Modifier.size(18.dp)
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
                }

                // 4. Featured Terms in User's Selected Domains
                if (state.featuredItems.isNotEmpty()) {
                    item {
                        Text(
                            if (state.selectedDomains.isEmpty()) "주요 용어 미리보기"
                            else "${InterpreterProfileHelpers.domainSummary(state.selectedDomains)} 주요 용어",
                            style = MaterialTheme.typography.labelLarge,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                    items(state.featuredItems, key = { "feat_${it.nodeId}" }) { item ->
                        Card(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable {
                                    dismissKeyboard()
                                    onOpenConcept(item.nodeId)
                                },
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
                                Row(
                                    modifier = Modifier.weight(1f),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                                ) {
                                    Box(
                                        modifier = Modifier
                                            .size(6.dp)
                                            .clip(CircleShape)
                                            .background(OntologyStyle.nodeColor(item.nodeType))
                                    )
                                    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                        Text(
                                            item.acronym ?: item.canonicalName,
                                            fontWeight = FontWeight.SemiBold,
                                            fontSize = 14.sp
                                        )
                                        val pref = item.preferredTranslation
                                        if (pref != null) {
                                            Text("★ $pref", fontSize = 12.sp, color = LexoraAmber, fontWeight = FontWeight.Medium)
                                        } else if (item.topTranslation != null) {
                                            Text(
                                                item.topTranslation!!,
                                                fontSize = 12.sp,
                                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis
                                            )
                                        }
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
        } else if (state.searchHits.isEmpty()) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .clickable { dismissKeyboard() }
                    .padding(24.dp),
                contentAlignment = Alignment.Center
            ) {
                Column(
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    Text("일치하는 로컬 용어 없음", fontWeight = FontWeight.SemiBold)
                    Text(
                        if (state.searchHitsAllDomainsCount > 0)
                            "선택한 분야 외에 전체 분야에서 ${state.searchHitsAllDomainsCount}건의 결과가 있습니다."
                        else
                            "Documents 탭에서 회의 PDF를 분석하거나 Settings에서 추가 도메인 Knowledge Pack을 가져올 수 있습니다.",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                    if (state.searchHitsAllDomainsCount > 0) {
                        Button(
                            onClick = {
                                dismissKeyboard()
                                onSelectDomain(InterpreterProfileHelpers.ALL_DOMAINS_OVERRIDE)
                            },
                            shape = CircleShape
                        ) {
                            Text("전체 분야에서 ${state.searchHitsAllDomainsCount}건 보기")
                        }
                    }
                }
            }
        } else {
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(16.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                val first = state.searchHits.firstOrNull()
                if (first != null && first.polysemyCount > 1u && state.searchHits.size > 1) {
                    item {
                        PolysemyForkCard(
                            query = state.query.trim(),
                            hits = state.searchHits,
                            selectedLanguages = state.selectedLanguages,
                            onSelectNode = {
                                dismissKeyboard()
                                onOpenConcept(it)
                            }
                        )
                    }
                }
                items(state.searchHits, key = { it.nodeId }) { hit ->
                    val translations = InterpreterProfileHelpers.displayTranslationsForCard(hit, state.selectedLanguages)
                    LookupHitCard(
                        hit = hit,
                        translations = translations,
                        onClick = {
                            dismissKeyboard()
                            onOpenConcept(hit.nodeId)
                        }
                    )
                }
            }
        }
    }
}

@Composable
private fun LookupHitCard(
    hit: FfiSearchHit,
    translations: List<FfiTranslationCandidate>,
    onClick: () -> Unit
) {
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
            if (pref != null) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                    Icon(Icons.Outlined.Star, contentDescription = null, tint = LexoraAmber, modifier = Modifier.size(16.dp))
                    Text(pref, fontWeight = FontWeight.SemiBold, color = LexoraAmber, fontSize = 14.sp)
                }
            }

            if (translations.isNotEmpty()) {
                Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                    translations.forEach { tr ->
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
                                    fontSize = 10.sp,
                                    fontWeight = FontWeight.Bold,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    modifier = Modifier.padding(horizontal = 5.dp, vertical = 1.dp)
                                )
                            }
                            Text(
                                tr.text,
                                fontSize = 14.sp,
                                fontWeight = if (tr.isUserPreferred) FontWeight.SemiBold else FontWeight.Medium,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                        }
                    }
                }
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

