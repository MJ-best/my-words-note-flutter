package com.lexora.app.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.lexora_ffi.FfiConceptDetail
import uniffi.lexora_ffi.FfiGraphEdge
import uniffi.lexora_ffi.FfiGraphNode
import uniffi.lexora_ffi.FfiGraphSnapshot
import uniffi.lexora_ffi.FfiRelatedConcept
import uniffi.lexora_ffi.FfiSearchHit
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.roundToInt
import kotlin.math.sin

object OntologyStyle {
    fun nodeColor(nodeType: String): Color = when (nodeType.uppercase()) {
        "TECHNOLOGY", "COMPONENT", "PROTOCOL", "ARCHITECTURE" -> Color(0xFF2563EB)
        "METHOD", "METRIC" -> Color(0xFF0D9488)
        "CONCEPT" -> Color(0xFF6366F1)
        "PROCESS" -> Color(0xFF7C3AED)
        "ROLE", "ORGANIZATION" -> Color(0xFFDB2777)
        "TERM", "ACRONYM" -> Color(0xFF059669)
        else -> LexoraBlue
    }

    fun shortPredicate(relationType: String): String = when (relationType.uppercase()) {
        "IS_A" -> "is a"
        "PART_OF" -> "part of"
        "DEPENDS_ON" -> "depends on"
        "USED_FOR" -> "used for"
        "RELATED_TO" -> "related"
        "CONTRASTS_WITH" -> "≠ contrast"
        "SYNONYM_OF" -> "synonym"
        "CAUSES" -> "causes"
        else -> relationType.lowercase().replace('_', ' ')
    }

    fun isContrast(relationType: String): Boolean =
        relationType.equals("CONTRASTS_WITH", ignoreCase = true)

    fun shortLabel(canonicalName: String, acronym: String? = null, maxLength: Int = 13): String {
        if (!acronym.isNullOrBlank()) return acronym
        if (canonicalName.startsWith("Alignment (") && canonicalName.endsWith(")")) {
            return "Align · " + canonicalName.removePrefix("Alignment (").removeSuffix(")")
        }
        return if (canonicalName.length > maxLength) canonicalName.take(maxLength - 1) + "…" else canonicalName
    }
}

@Composable
fun MinimalNodePill(
    label: String,
    dotColor: Color,
    isCenter: Boolean = false,
    isSubtle: Boolean = false,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    val bg = if (isCenter) {
        MaterialTheme.colorScheme.primary.copy(alpha = 0.11f)
    } else {
        MaterialTheme.colorScheme.surface
    }
    val stroke = if (isCenter) {
        MaterialTheme.colorScheme.primary
    } else {
        MaterialTheme.colorScheme.outline
    }
    Surface(
        modifier = modifier
            .alpha(if (isSubtle) 0.68f else 1f)
            .clip(CircleShape)
            .clickable(onClick = onClick),
        shape = CircleShape,
        color = bg,
        border = BorderStroke(if (isCenter) 1.3.dp else 0.9.dp, stroke)
    ) {
        Row(
            modifier = Modifier.padding(horizontal = if (isCenter) 11.dp else 9.dp, vertical = 5.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(5.dp)
        ) {
            Box(
                modifier = Modifier
                    .size(if (isCenter) 7.dp else 6.dp)
                    .clip(CircleShape)
                    .background(dotColor)
            )
            Text(
                text = label,
                fontSize = 12.sp,
                fontWeight = if (isCenter) FontWeight.SemiBold else FontWeight.Medium,
                color = MaterialTheme.colorScheme.onSurface,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
    }
}

@Composable
fun ConceptEgoGraphCard(
    detail: FfiConceptDetail,
    hop2Nodes: List<FfiRelatedConcept>,
    maxHops: Int,
    onHopsChange: (Int) -> Unit,
    onSelectNode: (String) -> Unit
) {
    val leftRelations = remember(detail) {
        detail.relatedConcepts.filter {
            (it.relationType == "IS_A" || it.relationType == "PART_OF") && it.direction == "outgoing"
        }.take(3)
    }
    val rightRelations = remember(detail, leftRelations) {
        val leftIds = leftRelations.map { it.nodeId }.toSet()
        detail.relatedConcepts.filter { it.nodeId !in leftIds }.take(4)
    }
    val visibleHop2 = remember(maxHops, hop2Nodes, detail, leftRelations, rightRelations) {
        if (maxHops < 2) emptyList()
        else {
            val directIds = buildSet {
                add(detail.nodeId)
                leftRelations.forEach { add(it.nodeId) }
                rightRelations.forEach { add(it.nodeId) }
            }
            hop2Nodes.filter { it.nodeId !in directIds }.take(2)
        }
    }

    val rowCount = maxOf(leftRelations.size, rightRelations.size, visibleHop2.size, 1)
    val graphHeightDp = maxOf(156, rowCount * 48 + 38).dp
    val hairline = MaterialTheme.colorScheme.outline
    val primary = MaterialTheme.colorScheme.primary
    val canvasBg = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.45f)

    Card(
        shape = RoundedCornerShape(14.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
    ) {
        Column {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 12.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text("Concept Graph", style = MaterialTheme.typography.labelLarge, fontWeight = FontWeight.SemiBold)
                    Text("${detail.relatedConcepts.size} links", style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                Row(
                    modifier = Modifier
                        .clip(RoundedCornerShape(8.dp))
                        .background(MaterialTheme.colorScheme.surfaceVariant)
                        .padding(2.dp),
                    horizontalArrangement = Arrangement.spacedBy(2.dp)
                ) {
                    listOf(1 to "1-Hop", 2 to "2-Hop").forEach { (hops, label) ->
                        val selected = maxHops == hops
                        Text(
                            text = label,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.Medium,
                            color = if (selected) MaterialTheme.colorScheme.onSurface else MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier
                                .clip(RoundedCornerShape(6.dp))
                                .background(if (selected) MaterialTheme.colorScheme.surface else Color.Transparent)
                                .clickable { onHopsChange(hops) }
                                .padding(horizontal = 8.dp, vertical = 3.dp)
                        )
                    }
                }
            }
            HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

            BoxWithConstraints(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(graphHeightDp)
                    .background(canvasBg)
            ) {
                val density = LocalDensity.current
                val wPx = with(density) { maxWidth.toPx() }
                val hPx = with(density) { maxHeight.toPx() }
                val gapPx = with(density) { 46.dp.toPx() }
                val hasLeft = leftRelations.isNotEmpty()
                val hasRight = rightRelations.isNotEmpty()
                val hasHop2 = visibleHop2.isNotEmpty()

                val centerX = when {
                    hasLeft && hasRight -> if (hasHop2) wPx * 0.40f else wPx * 0.46f
                    hasLeft -> wPx * 0.70f
                    else -> wPx * 0.24f
                }
                val leftX = wPx * 0.17f
                val rightX = if (hasHop2) wPx * 0.72f else wPx * 0.80f
                val hop2X = wPx * 0.90f
                val cy = hPx / 2f

                fun distributeY(count: Int): List<Float> {
                    if (count <= 1) return listOf(cy)
                    val total = (count - 1) * gapPx
                    val start = cy - total / 2f
                    return List(count) { start + it * gapPx }
                }

                val leftYs = distributeY(leftRelations.size)
                val rightYs = distributeY(rightRelations.size)
                val hop2Ys = distributeY(visibleHop2.size)
                val dashEffect = PathEffect.dashPathEffect(floatArrayOf(8f, 8f), 0f)

                Canvas(modifier = Modifier.fillMaxSize()) {
                    fun drawCurve(from: Offset, to: Offset, relType: String, subtle: Boolean) {
                        val isContrast = OntologyStyle.isContrast(relType)
                        val dx = (to.x - from.x) * 0.48f
                        val path = Path().apply {
                            moveTo(from.x, from.y)
                            cubicTo(from.x + dx, from.y, to.x - dx, to.y, to.x, to.y)
                        }
                        val color = if (isContrast) LexoraAmber.copy(alpha = 0.85f) else hairline.copy(alpha = if (subtle) 0.5f else 0.9f)
                        drawPath(
                            path = path,
                            color = color,
                            style = Stroke(
                                width = if (isContrast) 3f else 2.2f,
                                pathEffect = if (isContrast || subtle) dashEffect else null
                            )
                        )
                        drawCircle(
                            color = if (isContrast) LexoraAmber else primary.copy(alpha = 0.75f),
                            radius = 5f,
                            center = to
                        )
                    }

                    leftRelations.forEachIndexed { i, rel ->
                        drawCurve(Offset(centerX - 80f, cy), Offset(leftX + 80f, leftYs[i]), rel.relationType, false)
                    }
                    rightRelations.forEachIndexed { i, rel ->
                        drawCurve(Offset(centerX + 80f, cy), Offset(rightX - 80f, rightYs[i]), rel.relationType, false)
                    }
                    visibleHop2.forEachIndexed { i, rel ->
                        val py = rightYs.getOrElse(i) { cy }
                        drawCurve(Offset(rightX + 60f, py), Offset(hop2X - 55f, hop2Ys[i]), rel.relationType, true)
                    }
                }

                // Center pill
                Box(
                    modifier = Modifier.offset {
                        IntOffset((centerX - 110f).roundToInt(), (cy - 36f).roundToInt())
                    }
                ) {
                    MinimalNodePill(
                        label = OntologyStyle.shortLabel(detail.canonicalName, maxLength = 12),
                        dotColor = primary,
                        isCenter = true,
                        onClick = {}
                    )
                }

                leftRelations.forEachIndexed { i, rel ->
                    Box(
                        modifier = Modifier.offset {
                            IntOffset((leftX - 95f).roundToInt().coerceAtLeast(10), (leftYs[i] - 32f).roundToInt())
                        }
                    ) {
                        MinimalNodePill(
                            label = OntologyStyle.shortLabel(rel.canonicalName, maxLength = 10),
                            dotColor = OntologyStyle.nodeColor(rel.nodeType),
                            onClick = { onSelectNode(rel.nodeId) }
                        )
                    }
                }

                rightRelations.forEachIndexed { i, rel ->
                    Box(
                        modifier = Modifier.offset {
                            IntOffset((rightX - 95f).roundToInt(), (rightYs[i] - 32f).roundToInt())
                        }
                    ) {
                        MinimalNodePill(
                            label = OntologyStyle.shortLabel(rel.canonicalName, maxLength = 10),
                            dotColor = if (OntologyStyle.isContrast(rel.relationType)) LexoraAmber else OntologyStyle.nodeColor(rel.nodeType),
                            onClick = { onSelectNode(rel.nodeId) }
                        )
                    }
                }

                visibleHop2.forEachIndexed { i, rel ->
                    Box(
                        modifier = Modifier.offset {
                            IntOffset((hop2X - 75f).roundToInt(), (hop2Ys[i] - 30f).roundToInt())
                        }
                    ) {
                        MinimalNodePill(
                            label = OntologyStyle.shortLabel(rel.canonicalName, maxLength = 8),
                            dotColor = OntologyStyle.nodeColor(rel.nodeType),
                            isSubtle = true,
                            onClick = { onSelectNode(rel.nodeId) }
                        )
                    }
                }
            }
        }
    }
}

@Composable
fun PolysemyForkCard(
    query: String,
    hits: List<FfiSearchHit>,
    selectedLanguages: Set<String> = com.lexora.app.InterpreterLanguage.defaultCodes,
    onSelectNode: (String) -> Unit
) {
    val branches = hits.take(4)
    val hairline = MaterialTheme.colorScheme.outline
    val primary = MaterialTheme.colorScheme.primary
    val canvasBg = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.45f)

    Card(
        shape = RoundedCornerShape(14.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
    ) {
        Column {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 12.dp, vertical = 8.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(
                    text = "Sense Fork · ${branches.size} senses",
                    style = MaterialTheme.typography.labelLarge,
                    fontWeight = FontWeight.SemiBold,
                    color = LexoraAmber
                )
                Text("도메인 맥락 선택", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(canvasBg)
                    .padding(12.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                MinimalNodePill(
                    label = query.take(10),
                    dotColor = primary,
                    isCenter = true,
                    onClick = {}
                )

                Canvas(
                    modifier = Modifier
                        .width(34.dp)
                        .height((branches.size * 36).coerceAtLeast(72).dp)
                ) {
                    val midY = size.height / 2f
                    branches.forEachIndexed { idx, hit ->
                        val targetY = (size.height / (branches.size + 1)) * (idx + 1)
                        val dx = size.width * 0.55f
                        val p = Path().apply {
                            moveTo(0f, midY)
                            cubicTo(dx, midY, size.width - dx, targetY, size.width, targetY)
                        }
                        drawPath(p, color = hairline, style = Stroke(width = 2.2f))
                        drawCircle(OntologyStyle.nodeColor(hit.nodeType), radius = 4.5f, center = Offset(size.width, targetY))
                    }
                }

                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    branches.forEach { hit ->
                        val tr = hit.preferredTranslation
                            ?: com.lexora.app.InterpreterProfileHelpers
                                .displayTranslationsForCard(hit, selectedLanguages)
                                .firstOrNull()?.text
                            ?: hit.topTranslations.firstOrNull()?.text
                            ?: hit.canonicalName
                        Surface(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(CircleShape)
                                .clickable { onSelectNode(hit.nodeId) },
                            shape = CircleShape,
                            color = MaterialTheme.colorScheme.surface,
                            border = BorderStroke(0.9.dp, MaterialTheme.colorScheme.outline)
                        ) {
                            Row(
                                modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(6.dp)
                            ) {
                                Box(
                                    modifier = Modifier
                                        .size(6.dp)
                                        .clip(CircleShape)
                                        .background(OntologyStyle.nodeColor(hit.nodeType))
                                )
                                Text(
                                    text = hit.primaryDomain,
                                    fontSize = 12.sp,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    maxLines = 1
                                )
                                Text(
                                    text = tr,
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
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
fun OntologyGraphExplorer(
    snapshot: FfiGraphSnapshot?,
    selectedDomain: String?,
    onDomainChange: (String?) -> Unit,
    onOpenConcept: (String) -> Unit
) {
    var onlyContrast by remember { mutableStateOf(false) }
    val nodes = remember(snapshot) { snapshot?.nodes?.take(12).orEmpty() }
    var selectedNodeId by remember(nodes) { mutableStateOf(nodes.firstOrNull()?.nodeId) }

    val edges = remember(snapshot, nodes, onlyContrast) {
        val ids = nodes.map { it.nodeId }.toSet()
        snapshot?.edges.orEmpty().filter { e ->
            e.sourceId in ids && e.targetId in ids && (!onlyContrast || OntologyStyle.isContrast(e.relationType))
        }
    }

    val hairline = MaterialTheme.colorScheme.outline
    val primary = MaterialTheme.colorScheme.primary
    val canvasBg = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.45f)

    Column(
        modifier = Modifier.fillMaxSize(),
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState())
                .padding(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            FilterChip(
                selected = selectedDomain == null,
                onClick = { onDomainChange(null) },
                label = { Text("전체", fontSize = 12.sp) }
            )
            com.lexora.app.InterpreterDomain.entries.forEach { dom ->
                FilterChip(
                    selected = selectedDomain == dom.rawValue,
                    onClick = { onDomainChange(dom.rawValue) },
                    label = { Text(dom.koreanTitle, fontSize = 12.sp) }
                )
            }
            FilterChip(
                selected = onlyContrast,
                onClick = { onlyContrast = !onlyContrast },
                label = { Text("≠ Contrast", fontSize = 12.sp) }
            )
        }

        if (nodes.isEmpty()) {
            Box(modifier = Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
                Text("No graph nodes for this filter.", color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        } else {
            val activeId = selectedNodeId ?: nodes.first().nodeId
            val adjacent = remember(activeId, edges) {
                buildSet {
                    add(activeId)
                    edges.forEach {
                        if (it.sourceId == activeId) add(it.targetId)
                        if (it.targetId == activeId) add(it.sourceId)
                    }
                }
            }

            BoxWithConstraints(
                modifier = Modifier
                    .weight(1f)
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp)
                    .clip(RoundedCornerShape(14.dp))
                    .background(canvasBg)
                    .border(1.dp, MaterialTheme.colorScheme.outlineVariant, RoundedCornerShape(14.dp))
            ) {
                val density = LocalDensity.current
                val wPx = with(density) { maxWidth.toPx() }
                val hPx = with(density) { maxHeight.toPx() }
                val cx = wPx / 2f
                val cy = hPx / 2f
                val rx = (wPx * 0.34f).coerceAtLeast(110f)
                val ry = (hPx * 0.34f).coerceAtLeast(100f)

                val coords = remember(nodes, wPx, hPx) {
                    buildMap<String, Offset> {
                        nodes.firstOrNull()?.let { put(it.nodeId, Offset(cx, cy)) }
                        val outer = nodes.drop(1)
                        outer.forEachIndexed { idx, node ->
                            val angle = (idx.toDouble() / outer.size.coerceAtLeast(1)) * (PI * 2.0) - (PI / 2.0)
                            put(
                                node.nodeId,
                                Offset(cx + (cos(angle) * rx).toFloat(), cy + (sin(angle) * ry).toFloat())
                            )
                        }
                    }
                }

                val dashEffect = PathEffect.dashPathEffect(floatArrayOf(8f, 8f), 0f)
                Canvas(modifier = Modifier.fillMaxSize()) {
                    edges.forEach { e ->
                        val p1 = coords[e.sourceId] ?: return@forEach
                        val p2 = coords[e.targetId] ?: return@forEach
                        val highlight = e.sourceId == activeId || e.targetId == activeId
                        val isContrast = OntologyStyle.isContrast(e.relationType)
                        val mid = Offset((p1.x + p2.x) / 2f, (p1.y + p2.y) / 2f - 20f)
                        val path = Path().apply {
                            moveTo(p1.x, p1.y)
                            quadraticTo(mid.x, mid.y, p2.x, p2.y)
                        }
                        val color = when {
                            isContrast -> LexoraAmber.copy(alpha = if (highlight) 0.9f else 0.45f)
                            highlight -> primary.copy(alpha = 0.85f)
                            else -> hairline.copy(alpha = 0.42f)
                        }
                        drawPath(
                            path = path,
                            color = color,
                            style = Stroke(
                                width = if (highlight) 3.2f else 2f,
                                pathEffect = if (isContrast) dashEffect else null
                            )
                        )
                    }
                }

                nodes.forEach { node ->
                    val pt = coords[node.nodeId] ?: return@forEach
                    val isSel = node.nodeId == activeId
                    Box(
                        modifier = Modifier.offset {
                            IntOffset((pt.x - 95f).roundToInt(), (pt.y - 30f).roundToInt())
                        }
                    ) {
                        MinimalNodePill(
                            label = OntologyStyle.shortLabel(node.canonicalName, node.acronym, maxLength = 10),
                            dotColor = OntologyStyle.nodeColor(node.nodeType),
                            isCenter = isSel,
                            isSubtle = node.nodeId !in adjacent,
                            onClick = { selectedNodeId = node.nodeId }
                        )
                    }
                }
            }

            val selected = nodes.find { it.nodeId == activeId }
            if (selected != null) {
                Card(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp, vertical = 4.dp),
                    shape = RoundedCornerShape(14.dp),
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
                ) {
                    Row(
                        modifier = Modifier.padding(12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween
                    ) {
                        Column(modifier = Modifier.weight(1f)) {
                            Text(selected.acronym ?: selected.canonicalName, fontWeight = FontWeight.SemiBold)
                            Text(
                                "${selected.primaryDomain} · ${selected.nodeType} · ${selected.degree} links",
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant
                            )
                        }
                        Button(onClick = { onOpenConcept(selected.nodeId) }) {
                            Text("Open", fontSize = 12.sp)
                        }
                    }
                }
            }
        }
    }
}
