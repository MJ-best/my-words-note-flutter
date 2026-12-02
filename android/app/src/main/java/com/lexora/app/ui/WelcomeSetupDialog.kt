package com.lexora.app.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Check
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.Info
import androidx.compose.material.icons.outlined.Search
import androidx.compose.material.icons.outlined.Star
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import com.lexora.app.InterpreterDomain
import com.lexora.app.InterpreterLanguage
import com.lexora.app.InterpreterProfileHelpers
import com.lexora.app.LexoraUiState

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun WelcomeSetupDialog(
    state: LexoraUiState,
    onToggleLanguage: (String) -> Unit,
    onApplyLanguagePreset: (List<String>) -> Unit,
    onToggleDomain: (String) -> Unit,
    onSelectAllDomains: () -> Unit,
    onComplete: () -> Unit,
    onDismiss: () -> Unit
) {
    Dialog(
        onDismissRequest = {
            if (state.hasCompletedOnboarding) onDismiss() else onComplete()
        },
        properties = DialogProperties(usePlatformDefaultWidth = false)
    ) {
        Surface(
            modifier = Modifier.fillMaxSize(),
            color = MaterialTheme.colorScheme.background
        ) {
            Scaffold(
                topBar = {
                    TopAppBar(
                        title = {
                            Text(
                                "LEXORA 설정 · 가이드",
                                fontWeight = FontWeight.SemiBold,
                                fontSize = 18.sp
                            )
                        },
                        navigationIcon = {
                            if (state.hasCompletedOnboarding) {
                                IconButton(onClick = onDismiss) {
                                    Icon(Icons.Outlined.Close, contentDescription = "닫기")
                                }
                            }
                        },
                        actions = {
                            TextButton(onClick = onComplete) {
                                Text(
                                    if (state.hasCompletedOnboarding) "적용" else "시작하기",
                                    fontWeight = FontWeight.SemiBold
                                )
                            }
                        }
                    )
                },
                bottomBar = {
                    Surface(
                        color = MaterialTheme.colorScheme.surface,
                        tonalElevation = 2.dp
                    ) {
                        Column {
                            HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                            Button(
                                onClick = onComplete,
                                shape = RoundedCornerShape(12.dp),
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 16.dp, vertical = 12.dp)
                                    .height(48.dp)
                            ) {
                                Text(
                                    if (state.hasCompletedOnboarding) "선택한 언어·분야 적용하기" else "LEXORA 시작하기",
                                    fontWeight = FontWeight.SemiBold,
                                    fontSize = 15.sp
                                )
                            }
                        }
                    }
                }
            ) { innerPadding ->
                LazyColumn(
                    modifier = Modifier
                        .fillMaxSize()
                        .padding(innerPadding),
                    contentPadding = PaddingValues(16.dp),
                    verticalArrangement = Arrangement.spacedBy(16.dp)
                ) {
                    // Header Banner
                    item {
                        Card(
                            shape = RoundedCornerShape(14.dp),
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
                        ) {
                            Column(
                                modifier = Modifier.padding(14.dp),
                                verticalArrangement = Arrangement.spacedBy(6.dp)
                            ) {
                                Text(
                                    "오프라인 통역 지식 어시스턴트",
                                    style = MaterialTheme.typography.titleMedium,
                                    fontWeight = FontWeight.SemiBold
                                )
                                Text(
                                    "사용할 언어와 통역 분야를 고르면 첫 화면·검색·라이브러리·그래프가 내 통역 환경에 맞게 정리됩니다.",
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                            }
                        }
                    }

                    // 30-Second Quick Guide
                    item {
                        Card(
                            shape = RoundedCornerShape(14.dp),
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
                        ) {
                            Column(
                                modifier = Modifier.padding(14.dp),
                                verticalArrangement = Arrangement.spacedBy(10.dp)
                            ) {
                                Text(
                                    "30초 사용 가이드",
                                    style = MaterialTheme.typography.titleSmall,
                                    fontWeight = FontWeight.SemiBold
                                )
                                SetupGuideRow(
                                    icon = Icons.Outlined.Search,
                                    tint = LexoraBlue,
                                    title = "1. 즉시 오프라인 검색",
                                    detail = "약어(ECMP), 원어(defendant), 한국어(진통제), 러시아어(давление) 모두 인터넷 없이 바로 검색됩니다."
                                )
                                SetupGuideRow(
                                    icon = Icons.Outlined.Info,
                                    tint = Color(0xFF6366F1),
                                    title = "2. 문맥 분기 & 개념 그래프",
                                    detail = "동음이의어는 분야별로 자동 분기되며, 개념 상세와 Library → Graph에서 연관 용어를 탐색합니다."
                                )
                                SetupGuideRow(
                                    icon = Icons.Outlined.Star,
                                    tint = LexoraAmber,
                                    title = "3. 나만의 표현 고정 & PDF 분석",
                                    detail = "자주 쓰는 통역 표현에 ★ 즐겨찾기를 고정하고, Documents 탭에서 회의 PDF 용어를 로컬 추출합니다."
                                )
                            }
                        }
                    }

                    // 1. Working Language Selection
                    item {
                        Card(
                            shape = RoundedCornerShape(14.dp),
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
                        ) {
                            Column(
                                modifier = Modifier.padding(14.dp),
                                verticalArrangement = Arrangement.spacedBy(10.dp)
                            ) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Text(
                                        "1. 사용할 언어 선택",
                                        style = MaterialTheme.typography.titleSmall,
                                        fontWeight = FontWeight.SemiBold
                                    )
                                    Text(
                                        InterpreterProfileHelpers.languageSummary(state.selectedLanguages),
                                        style = MaterialTheme.typography.labelMedium,
                                        color = MaterialTheme.colorScheme.primary
                                    )
                                }

                                Row(
                                    modifier = Modifier.horizontalScroll(rememberScrollState()),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                                ) {
                                    val presets = listOf(
                                        "한·러·영" to listOf("ko", "ru", "en"),
                                        "한·영" to listOf("ko", "en"),
                                        "한·일·영" to listOf("ko", "ja", "en"),
                                        "전체 (4개)" to listOf("ko", "en", "ru", "ja")
                                    )
                                    presets.forEach { (title, codes) ->
                                        val isMatch = state.selectedLanguages == codes.toSet()
                                        FilterChip(
                                            selected = isMatch,
                                            onClick = { onApplyLanguagePreset(codes) },
                                            label = { Text(title, fontSize = 12.sp) }
                                        )
                                    }
                                }

                                val rows = InterpreterLanguage.entries.chunked(2)
                                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                    rows.forEach { pair ->
                                        Row(
                                            modifier = Modifier.fillMaxWidth(),
                                            horizontalArrangement = Arrangement.spacedBy(8.dp)
                                        ) {
                                            pair.forEach { lang ->
                                                val isOn = lang.code in state.selectedLanguages
                                                Surface(
                                                    modifier = Modifier
                                                        .weight(1f)
                                                        .clip(RoundedCornerShape(10.dp))
                                                        .clickable { onToggleLanguage(lang.code) },
                                                    shape = RoundedCornerShape(10.dp),
                                                    color = if (isOn) MaterialTheme.colorScheme.primary.copy(alpha = 0.09f)
                                                    else MaterialTheme.colorScheme.surface,
                                                    border = BorderStroke(
                                                        if (isOn) 1.3.dp else 1.dp,
                                                        if (isOn) MaterialTheme.colorScheme.primary
                                                        else MaterialTheme.colorScheme.outlineVariant
                                                    )
                                                ) {
                                                    Row(
                                                        modifier = Modifier.padding(horizontal = 10.dp, vertical = 10.dp),
                                                        verticalAlignment = Alignment.CenterVertically,
                                                        horizontalArrangement = Arrangement.SpaceBetween
                                                    ) {
                                                        Row(
                                                            verticalAlignment = Alignment.CenterVertically,
                                                            horizontalArrangement = Arrangement.spacedBy(7.dp)
                                                        ) {
                                                            Surface(
                                                                shape = RoundedCornerShape(5.dp),
                                                                color = if (isOn) MaterialTheme.colorScheme.primary
                                                                else MaterialTheme.colorScheme.surfaceVariant
                                                            ) {
                                                                Text(
                                                                    lang.codeBadge,
                                                                    fontSize = 10.sp,
                                                                    fontWeight = FontWeight.Bold,
                                                                    color = if (isOn) MaterialTheme.colorScheme.onPrimary
                                                                    else MaterialTheme.colorScheme.onSurfaceVariant,
                                                                    modifier = Modifier.padding(horizontal = 5.dp, vertical = 2.dp)
                                                                )
                                                            }
                                                            Text(
                                                                lang.displayName,
                                                                fontSize = 13.sp,
                                                                fontWeight = FontWeight.Medium
                                                            )
                                                        }
                                                        if (isOn) {
                                                            Icon(
                                                                Icons.Outlined.Check,
                                                                contentDescription = null,
                                                                tint = MaterialTheme.colorScheme.primary,
                                                                modifier = Modifier.size(16.dp)
                                                            )
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }

                                Text(
                                    "선택한 언어의 대역어 위주로 검색 결과와 개념 상세가 표시됩니다. (최소 1개 이상)",
                                    fontSize = 11.sp,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                            }
                        }
                    }

                    // 2. Interpreting Domain Selection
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
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Text(
                                        "2. 통역 분야 선택",
                                        style = MaterialTheme.typography.titleSmall,
                                        fontWeight = FontWeight.SemiBold
                                    )
                                    Text(
                                        InterpreterProfileHelpers.domainSummary(state.selectedDomains),
                                        style = MaterialTheme.typography.labelMedium,
                                        color = MaterialTheme.colorScheme.primary
                                    )
                                }

                                val isAllSelected = state.selectedDomains.isEmpty()
                                DomainSelectableRow(
                                    title = "전체 분야",
                                    subtitle = "의료·법률·IT·AI·비즈니스 모든 용어 표시",
                                    count = state.stats?.nodes?.toInt() ?: 0,
                                    selected = isAllSelected,
                                    onClick = onSelectAllDomains
                                )

                                InterpreterDomain.entries.forEach { domain ->
                                    val isOn = domain.rawValue in state.selectedDomains
                                    val count = state.domainCounts[domain.rawValue] ?: 0
                                    DomainSelectableRow(
                                        title = domain.koreanTitle,
                                        subtitle = domain.subtitle,
                                        count = count,
                                        selected = isOn,
                                        onClick = { onToggleDomain(domain.rawValue) }
                                    )
                                }

                                Text(
                                    "복수 선택 가능 (예: 의료 + 법률). 선택을 모두 해제하면 전체 분야가 표시됩니다.",
                                    fontSize = 11.sp,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun SetupGuideRow(
    icon: ImageVector,
    tint: Color,
    title: String,
    detail: String
) {
    Row(
        verticalAlignment = Alignment.Top,
        horizontalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        Box(
            modifier = Modifier
                .size(26.dp)
                .clip(RoundedCornerShape(7.dp))
                .background(tint.copy(alpha = 0.12f)),
            contentAlignment = Alignment.Center
        ) {
            Icon(
                icon,
                contentDescription = null,
                tint = tint,
                modifier = Modifier.size(15.dp)
            )
        }
        Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(title, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
            Text(detail, fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}

@Composable
private fun DomainSelectableRow(
    title: String,
    subtitle: String,
    count: Int,
    selected: Boolean,
    onClick: () -> Unit
) {
    Surface(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(10.dp))
            .clickable(onClick = onClick),
        shape = RoundedCornerShape(10.dp),
        color = if (selected) MaterialTheme.colorScheme.primary.copy(alpha = 0.08f)
        else MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.35f),
        border = BorderStroke(
            if (selected) 1.3.dp else 1.dp,
            if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.outlineVariant
        )
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
                Text(title, fontSize = 14.sp, fontWeight = FontWeight.Medium)
                Text(subtitle, fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                if (count > 0) {
                    Surface(
                        shape = CircleShape,
                        color = MaterialTheme.colorScheme.surfaceVariant
                    ) {
                        Text(
                            "$count",
                            fontSize = 11.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.padding(horizontal = 7.dp, vertical = 2.dp)
                        )
                    }
                }
                if (selected) {
                    Icon(
                        Icons.Outlined.Check,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.primary,
                        modifier = Modifier.size(18.dp)
                    )
                }
            }
        }
    }
}
