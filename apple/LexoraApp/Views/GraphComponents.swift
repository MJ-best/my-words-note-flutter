import SwiftUI

enum OntologyStyle {
    static func nodeColor(for nodeType: String) -> Color {
        switch nodeType.uppercased() {
        case "TECHNOLOGY", "COMPONENT", "PROTOCOL", "ARCHITECTURE":
            return .blue
        case "METHOD", "METRIC":
            return .teal
        case "CONCEPT":
            return .indigo
        case "PROCESS":
            return .purple
        case "ROLE", "ORGANIZATION":
            return .pink
        case "TERM", "ACRONYM":
            return .green
        default:
            return .accentColor
        }
    }

    static func shortPredicate(_ relationType: String) -> String {
        switch relationType.uppercased() {
        case "IS_A": return "is a"
        case "PART_OF": return "part of"
        case "DEPENDS_ON": return "depends on"
        case "USED_FOR": return "used for"
        case "RELATED_TO": return "related"
        case "CONTRASTS_WITH": return "≠ contrast"
        case "SYNONYM_OF": return "synonym"
        case "CAUSES": return "causes"
        default: return relationType.lowercased().replacingOccurrences(of: "_", with: " ")
        }
    }

    static func isContrast(_ relationType: String) -> Bool {
        relationType.uppercased() == "CONTRASTS_WITH"
    }

    static func shortLabel(canonicalName: String, acronym: String? = nil, maxLength: Int = 14) -> String {
        if let acr = acronym, !acr.isEmpty {
            return acr
        }
        if canonicalName.hasPrefix("Alignment (") && canonicalName.hasSuffix(")") {
            let inner = canonicalName.dropFirst("Alignment (".count).dropLast()
            return "Align · \(inner)"
        }
        if canonicalName.count > maxLength {
            return String(canonicalName.prefix(maxLength - 1)) + "…"
        }
        return canonicalName
    }
}

/// Minimalist hairline Bezier Ego-Graph rendered inside ConceptDetailView (1-Hop / 2-Hop).
struct ConceptEgoGraphView: View {
    @EnvironmentObject private var store: LexoraStore
    let detail: FfiConceptDetail

    @State private var maxHops: Int = 1
    @State private var hop2Nodes: [FfiRelatedConcept] = []

    private var leftRelations: [FfiRelatedConcept] {
        detail.relatedConcepts.filter {
            ($0.relationType == "IS_A" || $0.relationType == "PART_OF") && $0.direction == "outgoing"
        }.prefix(3).map { $0 }
    }

    private var rightRelations: [FfiRelatedConcept] {
        let leftIds = Set(leftRelations.map { $0.nodeId })
        return detail.relatedConcepts.filter { !leftIds.contains($0.nodeId) }.prefix(4).map { $0 }
    }

    private var visibleHop2: [FfiRelatedConcept] {
        guard maxHops == 2 else { return [] }
        let directIds = Set([detail.nodeId] + leftRelations.map(\.nodeId) + rightRelations.map(\.nodeId))
        return hop2Nodes.filter { !directIds.contains($0.nodeId) }.prefix(2).map { $0 }
    }

    var body: some View {
        let rowCount = max(leftRelations.count, rightRelations.count, visibleHop2.count, 1)
        let graphHeight = CGFloat(max(150, rowCount * 48 + 38))

        VStack(alignment: .leading, spacing: 0) {
            HStack {
                Text("Concept Graph")
                    .font(.caption.weight(.semibold))
                Text("\(detail.relatedConcepts.count) links")
                    .font(.caption)
                    .foregroundStyle(.secondary)
                Spacer()
                HStack(spacing: 2) {
                    hopButton(title: "1-Hop", value: 1)
                    hopButton(title: "2-Hop", value: 2)
                }
                .padding(2)
                .background(Color.lexoraTertiaryFill)
                .clipShape(RoundedRectangle(cornerRadius: 8))
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 8)

            Divider()

            GeometryReader { geo in
                let w = max(geo.size.width, 300)
                let h = graphHeight
                let hasLeft = !leftRelations.isEmpty
                let hasRight = !rightRelations.isEmpty
                let hasHop2 = !visibleHop2.isEmpty

                let centerX: CGFloat = {
                    if hasLeft && hasRight { return hasHop2 ? w * 0.40 : w * 0.46 }
                    if hasLeft { return w * 0.70 }
                    return w * 0.24
                }()
                let leftX = w * 0.17
                let rightX = hasHop2 ? w * 0.72 : w * 0.80
                let hop2X = w * 0.90
                let cy = h / 2

                let leftYs = distributeY(count: leftRelations.count, center: cy, gap: 46)
                let rightYs = distributeY(count: rightRelations.count, center: cy, gap: 46)
                let hop2Ys = distributeY(count: visibleHop2.count, center: cy, gap: 46)

                ZStack {
                    // Hairline curved edges layer
                    Canvas { ctx, _ in
                        for (idx, rel) in leftRelations.enumerated() {
                            drawBezier(
                                ctx: ctx,
                                from: CGPoint(x: centerX - 44, y: cy),
                                to: CGPoint(x: leftX + 46, y: leftYs[idx]),
                                relationType: rel.relationType,
                                subtle: false
                            )
                        }
                        for (idx, rel) in rightRelations.enumerated() {
                            drawBezier(
                                ctx: ctx,
                                from: CGPoint(x: centerX + 44, y: cy),
                                to: CGPoint(x: rightX - 46, y: rightYs[idx]),
                                relationType: rel.relationType,
                                subtle: false
                            )
                        }
                        for (idx, rel) in visibleHop2.enumerated() {
                            let parentY = rightYs.isEmpty ? cy : rightYs[min(idx, rightYs.count - 1)]
                            drawBezier(
                                ctx: ctx,
                                from: CGPoint(x: rightX + 34, y: parentY),
                                to: CGPoint(x: hop2X - 28, y: hop2Ys[idx]),
                                relationType: rel.relationType,
                                subtle: true
                            )
                        }
                    }

                    // Quiet borderless predicate labels
                    ForEach(Array(leftRelations.enumerated()), id: \.element.edgeId) { idx, rel in
                        predicateLabel(rel.relationType)
                            .position(x: (centerX - 44 + leftX + 46) / 2, y: (cy + leftYs[idx]) / 2)
                    }
                    ForEach(Array(rightRelations.enumerated()), id: \.element.edgeId) { idx, rel in
                        predicateLabel(rel.relationType)
                            .position(x: (centerX + 44 + rightX - 46) / 2, y: (cy + rightYs[idx]) / 2)
                    }

                    // Center Focus Pill
                    nodePill(
                        title: OntologyStyle.shortLabel(canonicalName: detail.canonicalName, maxLength: 14),
                        dotColor: .accentColor,
                        isCenter: true,
                        isSubtle: false
                    )
                    .position(x: centerX, y: cy)

                    // Left (Parent Taxonomy) tappable pills
                    ForEach(Array(leftRelations.enumerated()), id: \.element.edgeId) { idx, rel in
                        NavigationLink {
                            ConceptDetailView(nodeId: rel.nodeId)
                        } label: {
                            nodePill(
                                title: OntologyStyle.shortLabel(canonicalName: rel.canonicalName, maxLength: 12),
                                dotColor: OntologyStyle.nodeColor(for: rel.nodeType),
                                isCenter: false,
                                isSubtle: false
                            )
                        }
                        .buttonStyle(.plain)
                        .position(x: leftX, y: leftYs[idx])
                    }

                    // Right (Lateral & Contrast) tappable pills
                    ForEach(Array(rightRelations.enumerated()), id: \.element.edgeId) { idx, rel in
                        NavigationLink {
                            ConceptDetailView(nodeId: rel.nodeId)
                        } label: {
                            nodePill(
                                title: OntologyStyle.shortLabel(canonicalName: rel.canonicalName, maxLength: 12),
                                dotColor: OntologyStyle.isContrast(rel.relationType)
                                    ? .orange
                                    : OntologyStyle.nodeColor(for: rel.nodeType),
                                isCenter: false,
                                isSubtle: false
                            )
                        }
                        .buttonStyle(.plain)
                        .position(x: rightX, y: rightYs[idx])
                    }

                    // Optional 2-Hop outer pills
                    ForEach(Array(visibleHop2.enumerated()), id: \.element.edgeId) { idx, rel in
                        NavigationLink {
                            ConceptDetailView(nodeId: rel.nodeId)
                        } label: {
                            nodePill(
                                title: OntologyStyle.shortLabel(canonicalName: rel.canonicalName, maxLength: 9),
                                dotColor: OntologyStyle.nodeColor(for: rel.nodeType),
                                isCenter: false,
                                isSubtle: true
                            )
                        }
                        .buttonStyle(.plain)
                        .position(x: hop2X, y: hop2Ys[idx])
                    }
                }
            }
            .frame(height: graphHeight)
            .background(Color.lexoraSecondaryBackground.opacity(0.45))
        }
        .background(Color.lexoraCardBackground)
        .clipShape(RoundedRectangle(cornerRadius: 12))
        .overlay(
            RoundedRectangle(cornerRadius: 12)
                .stroke(Color.lexoraHairlineBorder.opacity(0.6), lineWidth: 1)
        )
        .onChange(of: maxHops) { _, newValue in
            if newValue == 2 && hop2Nodes.isEmpty {
                let traversed = store.traverseNeighborhood(startNodeId: detail.nodeId, maxDepth: 2, maxNodes: 10)
                hop2Nodes = traversed.filter { $0.hop == 2 }.map(\.concept)
            }
        }
    }

    private func hopButton(title: String, value: Int) -> some View {
        Button {
            maxHops = value
        } label: {
            Text(title)
                .font(.caption2.weight(.medium))
                .padding(.horizontal, 8)
                .padding(.vertical, 3)
                .background(maxHops == value ? Color.lexoraCardBackground : Color.clear)
                .foregroundStyle(maxHops == value ? .primary : .secondary)
                .clipShape(RoundedRectangle(cornerRadius: 6))
        }
        .buttonStyle(.plain)
    }

    private func predicateLabel(_ relationType: String) -> some View {
        let isContrast = OntologyStyle.isContrast(relationType)
        return Text(OntologyStyle.shortPredicate(relationType))
            .font(.caption2.weight(isContrast ? .semibold : .regular))
            .foregroundStyle(isContrast ? .orange : .secondary)
            .padding(.horizontal, 4)
            .padding(.vertical, 1)
            .background(Color.lexoraSecondaryBackground.opacity(0.85))
            .clipShape(RoundedRectangle(cornerRadius: 4))
    }

    private func nodePill(title: String, dotColor: Color, isCenter: Bool, isSubtle: Bool) -> some View {
        HStack(spacing: 5) {
            Circle()
                .fill(dotColor)
                .frame(width: isCenter ? 7 : 6, height: isCenter ? 7 : 6)
            Text(title)
                .font(.caption.weight(isCenter ? .semibold : .medium))
                .foregroundStyle(.primary)
                .lineLimit(1)
        }
        .padding(.horizontal, isCenter ? 12 : 9)
        .padding(.vertical, isCenter ? 7 : 5)
        .background(isCenter ? Color.accentColor.opacity(0.11) : Color.lexoraCardBackground)
        .clipShape(Capsule())
        .overlay(
            Capsule()
                .stroke(
                    isCenter ? Color.accentColor : Color.lexoraHairlineBorder,
                    style: StrokeStyle(lineWidth: isCenter ? 1.3 : 0.9, dash: isSubtle ? [3, 2] : [])
                )
        )
        .opacity(isSubtle ? 0.68 : 1.0)
    }

    private func distributeY(count: Int, center: CGFloat, gap: CGFloat) -> [CGFloat] {
        guard count > 1 else { return [center] }
        let total = CGFloat(count - 1) * gap
        let start = center - total / 2
        return (0..<count).map { start + CGFloat($0) * gap }
    }

    private func drawBezier(
        ctx: GraphicsContext,
        from: CGPoint,
        to: CGPoint,
        relationType: String,
        subtle: Bool
    ) {
        let isContrast = OntologyStyle.isContrast(relationType)
        let dx = (to.x - from.x) * 0.48
        var path = Path()
        path.move(to: from)
        path.addCurve(
            to: to,
            control1: CGPoint(x: from.x + dx, y: from.y),
            control2: CGPoint(x: to.x - dx, y: to.y)
        )

        let strokeColor: Color = isContrast ? .orange.opacity(0.85) : Color.lexoraHairlineBorder.opacity(subtle ? 0.5 : 0.9)
        let dash: [CGFloat] = (isContrast || subtle) ? [3, 3] : []
        ctx.stroke(path, with: .color(strokeColor), style: StrokeStyle(lineWidth: isContrast ? 1.3 : 1.05, dash: dash))

        let dotRect = CGRect(x: to.x - 2, y: to.y - 2, width: 4, height: 4)
        ctx.fill(Path(ellipseIn: dotRect), with: .color(isContrast ? .orange : .accentColor.opacity(0.75)))
    }
}

/// Minimalist S-curve Sense Fork shown in LookupView when multiple domain senses exist.
struct PolysemyForkView: View {
    @EnvironmentObject private var store: LexoraStore
    let query: String
    let hits: [FfiSearchHit]

    private var branches: [FfiSearchHit] {
        Array(hits.prefix(4))
    }

    var body: some View {
        let rowHeight: CGFloat = 34
        let height = max(92, CGFloat(branches.count) * rowHeight + 16)

        VStack(alignment: .leading, spacing: 0) {
            HStack {
                Text("Sense Fork · \(branches.count) senses")
                    .font(.caption.weight(.semibold))
                Spacer()
                Text("도메인 맥락 선택")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 7)

            Divider()

            GeometryReader { geo in
                let w = max(geo.size.width, 280)
                let rootX = w * 0.16
                let rootY = height / 2
                let branchStartX = w * 0.36
                let branchCenterX = w * 0.68

                ZStack {
                    Canvas { ctx, _ in
                        for (idx, hit) in branches.enumerated() {
                            let y = 24 + CGFloat(idx) * rowHeight
                            let from = CGPoint(x: rootX + 42, y: rootY)
                            let to = CGPoint(x: branchStartX, y: y)
                            let dx = (to.x - from.x) * 0.55
                            var p = Path()
                            p.move(to: from)
                            p.addCurve(
                                to: to,
                                control1: CGPoint(x: from.x + dx, y: from.y),
                                control2: CGPoint(x: to.x - dx, y: to.y)
                            )
                            ctx.stroke(p, with: .color(Color.lexoraHairlineBorder), lineWidth: 1.05)
                            let dot = CGRect(x: to.x - 2, y: to.y - 2, width: 4, height: 4)
                            ctx.fill(Path(ellipseIn: dot), with: .color(OntologyStyle.nodeColor(for: hit.nodeType)))
                        }
                    }

                    Text(query)
                        .font(.caption.weight(.semibold))
                        .lineLimit(1)
                        .padding(.horizontal, 10)
                        .padding(.vertical, 6)
                        .background(Color.accentColor.opacity(0.11))
                        .clipShape(Capsule())
                        .overlay(Capsule().stroke(Color.accentColor, lineWidth: 1.2))
                        .position(x: rootX, y: rootY)

                    ForEach(Array(branches.enumerated()), id: \.element.nodeId) { idx, hit in
                        let y = 24 + CGFloat(idx) * rowHeight
                        let topText = hit.preferredTranslation
                            ?? store.displayTranslationsForCard(hit: hit).first?.text
                            ?? hit.topTranslations.first?.text
                            ?? hit.canonicalName
                        NavigationLink {
                            ConceptDetailView(nodeId: hit.nodeId)
                        } label: {
                            HStack(spacing: 6) {
                                Circle()
                                    .fill(OntologyStyle.nodeColor(for: hit.nodeType))
                                    .frame(width: 6, height: 6)
                                Text(hit.primaryDomain)
                                    .font(.caption2.weight(.medium))
                                    .foregroundStyle(.secondary)
                                Text(topText)
                                    .font(.caption.weight(.semibold))
                                    .foregroundStyle(.primary)
                                    .lineLimit(1)
                                Spacer(minLength: 0)
                            }
                            .padding(.horizontal, 10)
                            .padding(.vertical, 5)
                            .frame(width: max(140, w * 0.56))
                            .background(Color.lexoraCardBackground)
                            .clipShape(Capsule())
                            .overlay(Capsule().stroke(Color.lexoraHairlineBorder, lineWidth: 0.9))
                        }
                        .buttonStyle(.plain)
                        .position(x: branchCenterX, y: y)
                    }
                }
            }
            .frame(height: height)
            .background(Color.lexoraSecondaryBackground.opacity(0.45))
        }
        .background(Color.lexoraCardBackground)
        .clipShape(RoundedRectangle(cornerRadius: 12))
        .overlay(
            RoundedRectangle(cornerRadius: 12)
                .stroke(Color.lexoraHairlineBorder.opacity(0.7), lineWidth: 1)
        )
    }
}

/// Interactive minimalist Ontology Graph Explorer shown inside Library -> Graph.
struct OntologyGraphExplorerView: View {
    @EnvironmentObject private var store: LexoraStore
    @State private var domainFilter: String? = nil
    @State private var hasInitializedFilter: Bool = false
    @State private var onlyContrast: Bool = false
    @State private var snapshot: FfiGraphSnapshot?
    @State private var selectedNodeId: String?

    private var visibleNodes: [FfiGraphNode] {
        Array((snapshot?.nodes ?? []).prefix(14))
    }

    private var visibleEdges: [FfiGraphEdge] {
        let ids = Set(visibleNodes.map(\.nodeId))
        return (snapshot?.edges ?? []).filter { edge in
            guard ids.contains(edge.sourceId), ids.contains(edge.targetId) else { return false }
            return onlyContrast ? OntologyStyle.isContrast(edge.relationType) : true
        }
    }

    var body: some View {
        VStack(spacing: 10) {
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 6) {
                    domainButton(title: "전체", value: nil)
                    ForEach(InterpreterDomain.allCases) { dom in
                        domainButton(title: dom.koreanTitle, value: dom.rawValue)
                    }
                    Divider().frame(height: 16)
                    Button {
                        onlyContrast.toggle()
                    } label: {
                        Text("≠ Contrast")
                            .font(.caption.weight(.medium))
                            .padding(.horizontal, 10)
                            .padding(.vertical, 5)
                            .background(onlyContrast ? Color.orange.opacity(0.18) : Color.lexoraTertiaryFill)
                            .foregroundStyle(onlyContrast ? .orange : .primary)
                            .clipShape(Capsule())
                    }
                    .buttonStyle(.plain)
                }
                .padding(.horizontal)
            }

            if visibleNodes.isEmpty {
                ContentUnavailableView(
                    "No Graph Nodes",
                    systemImage: "point.3.connected.trianglepath.dotted",
                    description: Text("Try selecting All domains or importing a Knowledge Pack.")
                )
            } else {
                GeometryReader { geo in
                    let w = max(geo.size.width, 300)
                    let h = max(geo.size.height, 300)
                    let coords = ringLayout(nodes: visibleNodes, width: w, height: h)
                    let active = selectedNodeId ?? visibleNodes.first?.nodeId
                    let connectedIds = adjacentIds(for: active, edges: visibleEdges)

                    ZStack {
                        Canvas { ctx, _ in
                            for edge in visibleEdges {
                                guard let p1 = coords[edge.sourceId], let p2 = coords[edge.targetId] else { continue }
                                let isHighlight = edge.sourceId == active || edge.targetId == active
                                let isContrast = OntologyStyle.isContrast(edge.relationType)
                                var path = Path()
                                path.move(to: p1)
                                let mid = CGPoint(x: (p1.x + p2.x) / 2, y: (p1.y + p2.y) / 2 - 12)
                                path.addQuadCurve(to: p2, control: mid)
                                let color: Color = isContrast
                                    ? .orange.opacity(isHighlight ? 0.9 : 0.45)
                                    : (isHighlight ? Color.accentColor.opacity(0.85) : Color.lexoraHairlineBorder.opacity(0.45))
                                ctx.stroke(
                                    path,
                                    with: .color(color),
                                    style: StrokeStyle(
                                        lineWidth: isHighlight ? 1.45 : 0.95,
                                        dash: isContrast ? [3, 3] : []
                                    )
                                )
                            }
                        }

                        ForEach(visibleNodes, id: \.nodeId) { node in
                            if let pt = coords[node.nodeId] {
                                let isSelected = node.nodeId == active
                                let isAdj = connectedIds.contains(node.nodeId)
                                Button {
                                    selectedNodeId = node.nodeId
                                } label: {
                                    HStack(spacing: 5) {
                                        Circle()
                                            .fill(OntologyStyle.nodeColor(for: node.nodeType))
                                            .frame(width: 6, height: 6)
                                        Text(OntologyStyle.shortLabel(canonicalName: node.canonicalName, acronym: node.acronym, maxLength: 11))
                                            .font(.caption.weight(isSelected ? .semibold : .medium))
                                            .foregroundStyle(.primary)
                                            .lineLimit(1)
                                    }
                                    .padding(.horizontal, 9)
                                    .padding(.vertical, 5)
                                    .background(isSelected ? Color.accentColor.opacity(0.12) : Color.lexoraCardBackground)
                                    .clipShape(Capsule())
                                    .overlay(
                                        Capsule().stroke(
                                            isSelected ? Color.accentColor : Color.lexoraHairlineBorder,
                                            lineWidth: isSelected ? 1.4 : 0.9
                                        )
                                    )
                                }
                                .buttonStyle(.plain)
                                .opacity(isAdj ? 1.0 : 0.55)
                                .position(pt)
                            }
                        }
                    }
                }
                .background(Color.lexoraSecondaryBackground.opacity(0.45))
                .clipShape(RoundedRectangle(cornerRadius: 14))
                .overlay(
                    RoundedRectangle(cornerRadius: 14)
                        .stroke(Color.lexoraHairlineBorder.opacity(0.6), lineWidth: 1)
                )
                .padding(.horizontal)

                if let activeId = selectedNodeId ?? visibleNodes.first?.nodeId,
                   let selected = visibleNodes.first(where: { $0.nodeId == activeId }) {
                    HStack {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(selected.acronym ?? selected.canonicalName)
                                .font(.subheadline.weight(.semibold))
                            Text("\(selected.primaryDomain) · \(selected.nodeType) · \(selected.degree) links")
                                .font(.caption)
                                .foregroundStyle(.secondary)
                        }
                        Spacer()
                        NavigationLink {
                            ConceptDetailView(nodeId: selected.nodeId)
                        } label: {
                            Text("Open Concept")
                                .font(.caption.weight(.semibold))
                                .padding(.horizontal, 12)
                                .padding(.vertical, 6)
                                .background(Color.accentColor)
                                .foregroundStyle(.white)
                                .clipShape(Capsule())
                        }
                        .buttonStyle(.plain)
                    }
                    .padding(12)
                    .background(Color.lexoraCardBackground)
                    .clipShape(RoundedRectangle(cornerRadius: 12))
                    .overlay(
                        RoundedRectangle(cornerRadius: 12)
                            .stroke(Color.lexoraHairlineBorder.opacity(0.6), lineWidth: 1)
                    )
                    .padding(.horizontal)
                    .padding(.bottom, 8)
                }
            }
        }
        .onAppear {
            if !hasInitializedFilter {
                domainFilter = InterpreterProfileHelpers.orderedDomains(from: store.selectedDomains).first?.rawValue
                hasInitializedFilter = true
            }
            reload()
        }
        .onChange(of: store.selectedDomains) { _, newDomains in
            domainFilter = InterpreterProfileHelpers.orderedDomains(from: newDomains).first?.rawValue
            reload()
        }
        .onChange(of: domainFilter) { _, _ in reload() }
    }

    private func reload() {
        snapshot = store.loadGraphSnapshot(domain: domainFilter, limit: 18)
        selectedNodeId = snapshot?.nodes.first?.nodeId
    }

    private func domainButton(title: String, value: String?) -> some View {
        let active = domainFilter == value
        return Button {
            domainFilter = value
        } label: {
            Text(title)
                .font(.caption.weight(.medium))
                .padding(.horizontal, 10)
                .padding(.vertical, 5)
                .background(active ? Color.accentColor : Color.lexoraTertiaryFill)
                .foregroundStyle(active ? .white : .primary)
                .clipShape(Capsule())
        }
        .buttonStyle(.plain)
    }

    private func ringLayout(nodes: [FfiGraphNode], width: CGFloat, height: CGFloat) -> [String: CGPoint] {
        var result: [String: CGPoint] = [:]
        guard !nodes.isEmpty else { return result }
        let cx = width / 2
        let cy = height / 2
        if nodes.count == 1 {
            result[nodes[0].nodeId] = CGPoint(x: cx, y: cy)
            return result
        }
        // Highest-degree hub in center, others evenly distributed around a calm ellipse
        result[nodes[0].nodeId] = CGPoint(x: cx, y: cy)
        let outer = Array(nodes.dropFirst())
        let rx = max(80, width * 0.36)
        let ry = max(72, height * 0.36)
        for (idx, node) in outer.enumerated() {
            let angle = (Double(idx) / Double(outer.count)) * (.pi * 2.0) - (.pi / 2.0)
            result[node.nodeId] = CGPoint(
                x: cx + CGFloat(cos(angle)) * rx,
                y: cy + CGFloat(sin(angle)) * ry
            )
        }
        return result
    }

    private func adjacentIds(for nodeId: String?, edges: [FfiGraphEdge]) -> Set<String> {
        guard let nodeId else { return [] }
        var set: Set<String> = [nodeId]
        for e in edges {
            if e.sourceId == nodeId { set.insert(e.targetId) }
            if e.targetId == nodeId { set.insert(e.sourceId) }
        }
        return set
    }
}
