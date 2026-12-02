import SwiftUI

/// Default Lookup screen adhering to PRD §6.1 & §8.2 (Low Cognitive Load, instant lookup)
/// across both iOS (iPhone/iPad) and macOS.
struct LookupView: View {
    @EnvironmentObject private var store: LexoraStore
    @FocusState private var searchFocused: Bool

    var body: some View {
        NavigationStack {
            VStack(spacing: 0) {
                // Search Bar + explicit Cancel/Done button so iOS keyboard is always trivially dismissible
                HStack(spacing: 8) {
                    HStack(spacing: 8) {
                        Image(systemName: "magnifyingglass")
                            .foregroundStyle(.secondary)
                        TextField("용어 · 약어 · 다국어 검색", text: $store.query)
                            .textFieldStyle(.plain)
                            .lexoraNoAutoCapitalization()
                            .autocorrectionDisabled()
                            .submitLabel(.search)
                            .focused($searchFocused)
                            .onSubmit {
                                dismissKeyboard()
                                store.performSearch()
                            }
                            .onChange(of: store.query) { _, _ in
                                store.performSearch()
                            }
                        if !store.query.isEmpty {
                            Button {
                                store.query = ""
                                store.searchHits = []
                                store.searchHitsAllDomainsCount = 0
                            } label: {
                                Image(systemName: "xmark.circle.fill")
                                    .foregroundStyle(.secondary)
                            }
                            .buttonStyle(.plain)
                        }
                    }
                    .padding(.horizontal, 12)
                    .padding(.vertical, 10)
                    .background(Color.lexoraSecondaryBackground)
                    .clipShape(RoundedRectangle(cornerRadius: 12))

                    if searchFocused {
                        Button("완료") {
                            dismissKeyboard()
                        }
                        .font(.subheadline.weight(.medium))
                        .foregroundStyle(Color.accentColor)
                        .buttonStyle(.plain)
                        .transition(.move(edge: .trailing).combined(with: .opacity))
                    }
                }
                .animation(.easeInOut(duration: 0.16), value: searchFocused)
                .padding(.horizontal)
                .padding(.top, 10)

                // Domain filter chips synchronized with user's selected domains
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 8) {
                        if store.selectedDomains.isEmpty {
                            domainChip(title: "전체", value: nil)
                            ForEach(InterpreterDomain.allCases) { dom in
                                domainChip(title: dom.koreanTitle, value: dom.rawValue)
                            }
                        } else {
                            let activeDomains = InterpreterProfileHelpers.orderedDomains(from: store.selectedDomains)
                            if activeDomains.count > 1 {
                                domainChip(title: "내 분야 (\(activeDomains.count))", value: nil)
                            }
                            ForEach(activeDomains) { dom in
                                let chipValue: String? = activeDomains.count == 1 ? nil : dom.rawValue
                                domainChip(title: dom.koreanTitle, value: chipValue)
                            }
                            domainChip(title: "전체 분야", value: LexoraStore.allDomainsOverride)
                        }
                    }
                    .padding(.horizontal)
                    .padding(.vertical, 10)
                }

                if store.query.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                    homeOverviewSection
                } else if store.searchHits.isEmpty {
                    emptySearchSection
                } else {
                    resultsList
                }
            }
            .navigationTitle("LEXORA")
            .lexoraInlineTitle()
            .toolbar {
                ToolbarItem(placement: .primaryAction) {
                    Button {
                        dismissKeyboard()
                        store.showingSetupSheet = true
                    } label: {
                        HStack(spacing: 4) {
                            Image(systemName: "slider.horizontal.3")
                            Text(InterpreterProfileHelpers.languageSummary(for: store.selectedLanguages))
                                .font(.caption.weight(.medium))
                        }
                    }
                }
                #if os(iOS)
                ToolbarItemGroup(placement: .keyboard) {
                    Spacer()
                    Button("완료") {
                        dismissKeyboard()
                    }
                    .fontWeight(.semibold)
                }
                #endif
            }
            .onChange(of: store.searchFocusToken) { _, _ in
                searchFocused = true
            }
            .onDisappear {
                dismissKeyboard()
            }
        }
    }

    private func dismissKeyboard() {
        searchFocused = false
        LexoraKeyboard.dismiss()
    }

    private func domainChip(title: String, value: String?) -> some View {
        let isSelected = store.selectedDomain == value
        return Button {
            dismissKeyboard()
            store.selectedDomain = value
            store.performSearch()
        } label: {
            Text(title)
                .font(.caption.weight(.medium))
                .padding(.horizontal, 12)
                .padding(.vertical, 6)
                .background(isSelected ? Color.accentColor : Color.lexoraTertiaryFill)
                .foregroundStyle(isSelected ? .white : .primary)
                .clipShape(Capsule())
        }
        .buttonStyle(.plain)
    }

    private var homeOverviewSection: some View {
        List {
            // 1. Active Language & Interpreting Domain Profile Strip
            Section {
                Button {
                    dismissKeyboard()
                    store.showingSetupSheet = true
                } label: {
                    HStack(spacing: 10) {
                        VStack(alignment: .leading, spacing: 4) {
                            HStack(spacing: 6) {
                                Text("언어")
                                    .font(.caption2.weight(.semibold))
                                    .foregroundStyle(.secondary)
                                ForEach(InterpreterProfileHelpers.orderedLanguages(from: store.selectedLanguages)) { lang in
                                    Text(lang.codeBadge)
                                        .font(.caption2.bold())
                                        .padding(.horizontal, 6)
                                        .padding(.vertical, 2)
                                        .background(Color.accentColor.opacity(0.12))
                                        .foregroundStyle(Color.accentColor)
                                        .clipShape(RoundedRectangle(cornerRadius: 4))
                                }
                            }
                            HStack(spacing: 6) {
                                Text("분야")
                                    .font(.caption2.weight(.semibold))
                                    .foregroundStyle(.secondary)
                                Text(InterpreterProfileHelpers.domainSummary(for: store.selectedDomains))
                                    .font(.caption.weight(.medium))
                                    .foregroundStyle(.primary)
                                    .lineLimit(1)
                            }
                        }
                        Spacer()
                        Text("변경")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(Color.accentColor)
                            .padding(.horizontal, 10)
                            .padding(.vertical, 5)
                            .background(Color.accentColor.opacity(0.10))
                            .clipShape(Capsule())
                    }
                    .padding(.vertical, 2)
                }
                .buttonStyle(.plain)
            }

            // 2. Interactive Quick Demo & Guide Card
            if store.showHomeGuide {
                Section {
                    VStack(alignment: .leading, spacing: 10) {
                        HStack {
                            Label("빠른 체험 · 사용 가이드", systemImage: "sparkles")
                                .font(.subheadline.weight(.semibold))
                                .foregroundStyle(.primary)
                            Spacer()
                            Button {
                                store.setShowHomeGuide(false)
                            } label: {
                                Image(systemName: "xmark")
                                    .font(.caption2.weight(.semibold))
                                    .foregroundStyle(.secondary)
                                    .padding(5)
                            }
                            .buttonStyle(.plain)
                        }

                        Text("아래 예시 용어를 탭하면 동음이의어 분기·다국어 대역어·지식 그래프를 오프라인에서 바로 체험할 수 있습니다.")
                            .font(.caption)
                            .foregroundStyle(.secondary)

                        let demos = InterpreterProfileHelpers.demoPrompts(
                            for: store.selectedDomains,
                            languages: store.selectedLanguages
                        )
                        ScrollView(.horizontal, showsIndicators: false) {
                            HStack(spacing: 8) {
                                ForEach(demos) { item in
                                    Button {
                                        dismissKeyboard()
                                        store.query = item.query
                                        store.performSearch()
                                    } label: {
                                        VStack(alignment: .leading, spacing: 1) {
                                            Text(item.query)
                                                .font(.caption.weight(.semibold))
                                                .foregroundStyle(.primary)
                                            Text(item.subtitle)
                                                .font(.caption2)
                                                .foregroundStyle(.secondary)
                                        }
                                        .padding(.horizontal, 10)
                                        .padding(.vertical, 6)
                                        .background(Color.lexoraSecondaryBackground)
                                        .clipShape(RoundedRectangle(cornerRadius: 9))
                                        .overlay(
                                            RoundedRectangle(cornerRadius: 9)
                                                .stroke(Color.lexoraHairlineBorder.opacity(0.7), lineWidth: 1)
                                        )
                                    }
                                    .buttonStyle(.plain)
                                }
                            }
                        }

                        HStack(spacing: 12) {
                            Label("개념 상세에서 ★ 고정", systemImage: "star")
                            Label("Library → Graph 탐색", systemImage: "point.3.connected.trianglepath.dotted")
                        }
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                    }
                    .padding(.vertical, 4)
                }
            } else {
                Section {
                    Button {
                        dismissKeyboard()
                        store.setShowHomeGuide(true)
                    } label: {
                        Label("빠른 체험 · 가이드 다시 보기", systemImage: "questionmark.circle")
                            .font(.caption.weight(.medium))
                            .foregroundStyle(Color.accentColor)
                    }
                    .buttonStyle(.plain)
                }
            }

            // 3. Clean Recent Lookups (only real matches with resultCount > 0)
            if !store.recentSearches.isEmpty {
                Section("최근 검색") {
                    ForEach(store.recentSearches, id: \.id) { item in
                        Button {
                            dismissKeyboard()
                            store.query = item.query
                            store.performSearch()
                        } label: {
                            HStack {
                                Image(systemName: "clock")
                                    .foregroundStyle(.secondary)
                                Text(item.query)
                                    .foregroundStyle(.primary)
                                Spacer()
                                Text("\(item.resultCount)")
                                    .font(.caption)
                                    .foregroundStyle(.secondary)
                            }
                        }
                        .buttonStyle(.plain)
                    }
                }
            }

            // 4. Featured Terms in User's Selected Domains
            if !store.featuredItems.isEmpty {
                Section(store.selectedDomains.isEmpty ? "주요 용어 미리보기" : "\(InterpreterProfileHelpers.domainSummary(for: store.selectedDomains)) 주요 용어") {
                    ForEach(store.featuredItems, id: \.nodeId) { item in
                        NavigationLink {
                            ConceptDetailView(nodeId: item.nodeId)
                        } label: {
                            HStack(spacing: 8) {
                                Circle()
                                    .fill(OntologyStyle.nodeColor(for: item.nodeType))
                                    .frame(width: 6, height: 6)
                                VStack(alignment: .leading, spacing: 2) {
                                    Text(item.acronym ?? item.canonicalName)
                                        .font(.subheadline.weight(.semibold))
                                    if let pref = item.preferredTranslation {
                                        Label(pref, systemImage: "star.fill")
                                            .font(.caption)
                                            .foregroundStyle(.orange)
                                    } else if let top = item.topTranslation {
                                        Text(top)
                                            .font(.caption)
                                            .foregroundStyle(.secondary)
                                            .lineLimit(1)
                                    }
                                }
                                Spacer()
                                Text(item.primaryDomain)
                                    .font(.caption2)
                                    .padding(.horizontal, 7)
                                    .padding(.vertical, 2)
                                    .background(Color.lexoraTertiaryFill)
                                    .clipShape(Capsule())
                            }
                            .padding(.vertical, 2)
                        }
                    }
                }
            }
        }
        .lexoraInsetListStyle()
        .scrollDismissesKeyboard(.interactively)
    }

    private var emptySearchSection: some View {
        ScrollView {
            VStack(spacing: 14) {
                ContentUnavailableView(
                    "일치하는 로컬 용어 없음",
                    systemImage: "magnifyingglass",
                    description: Text(
                        store.searchHitsAllDomainsCount > 0
                            ? "선택한 분야 외에 전체 분야에서 \(store.searchHitsAllDomainsCount)건의 결과가 있습니다."
                            : "Documents 탭에서 회의 PDF를 분석하거나 Settings에서 추가 도메인 Knowledge Pack을 가져올 수 있습니다."
                    )
                )
                if store.searchHitsAllDomainsCount > 0 {
                    Button {
                        dismissKeyboard()
                        store.selectedDomain = LexoraStore.allDomainsOverride
                        store.performSearch()
                    } label: {
                        Text("전체 분야에서 \(store.searchHitsAllDomainsCount)건 보기")
                            .font(.subheadline.weight(.semibold))
                            .padding(.horizontal, 16)
                            .padding(.vertical, 9)
                            .background(Color.accentColor)
                            .foregroundStyle(.white)
                            .clipShape(Capsule())
                    }
                    .buttonStyle(.plain)
                }
            }
            .padding(.top, 28)
        }
        .scrollDismissesKeyboard(.interactively)
        .onTapGesture {
            dismissKeyboard()
        }
    }

    private var resultsList: some View {
        List {
            if let first = store.searchHits.first, first.polysemyCount > 1, store.searchHits.count > 1 {
                PolysemyForkView(
                    query: store.query.trimmingCharacters(in: .whitespacesAndNewlines),
                    hits: store.searchHits
                )
                .listRowInsets(EdgeInsets(top: 6, leading: 14, bottom: 6, trailing: 14))
                .listRowSeparator(.hidden)
            }

            ForEach(store.searchHits, id: \.nodeId) { hit in
                NavigationLink {
                    ConceptDetailView(nodeId: hit.nodeId)
                } label: {
                    LookupCardView(
                        hit: hit,
                        translations: store.displayTranslationsForCard(hit: hit)
                    )
                }
            }
        }
        .listStyle(.plain)
        .scrollDismissesKeyboard(.interactively)
    }
}

struct LookupCardView: View {
    let hit: FfiSearchHit
    let translations: [FfiTranslationCandidate]

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack(alignment: .center, spacing: 6) {
                Circle()
                    .fill(OntologyStyle.nodeColor(for: hit.nodeType))
                    .frame(width: 7, height: 7)
                Text(hit.acronym ?? hit.canonicalName)
                    .font(.headline)
                    .fixedSize(horizontal: true, vertical: false)
                if hit.acronym != nil {
                    Text(hit.canonicalName)
                        .font(.subheadline)
                        .foregroundStyle(.secondary)
                        .lineLimit(1)
                }
                Spacer()
                Text(hit.primaryDomain)
                    .font(.caption2.weight(.semibold))
                    .padding(.horizontal, 8)
                    .padding(.vertical, 3)
                    .background(Color.accentColor.opacity(0.12))
                    .clipShape(Capsule())
            }

            if let pref = hit.preferredTranslation {
                Label(pref, systemImage: "star.fill")
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(.orange)
            }

            if !translations.isEmpty {
                VStack(alignment: .leading, spacing: 3) {
                    ForEach(Array(translations.enumerated()), id: \.offset) { _, tr in
                        HStack(spacing: 6) {
                            Text(tr.language.uppercased())
                                .font(.caption2.bold())
                                .padding(.horizontal, 5)
                                .padding(.vertical, 1.5)
                                .background(Color.lexoraTertiaryFill)
                                .foregroundStyle(.secondary)
                                .clipShape(RoundedRectangle(cornerRadius: 4))
                            Text(tr.text)
                                .font(.subheadline.weight(tr.isUserPreferred ? .semibold : .medium))
                                .foregroundStyle(.primary)
                                .lineLimit(1)
                        }
                    }
                }
            }

            if !hit.summary.isEmpty {
                Text(hit.summary)
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                    .lineLimit(2)
            }

            if !hit.relatedPreview.isEmpty {
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 6) {
                        ForEach(hit.relatedPreview.prefix(4), id: \.edgeId) { rel in
                            let isContrast = OntologyStyle.isContrast(rel.relationType)
                            HStack(spacing: 4) {
                                Text(OntologyStyle.shortPredicate(rel.relationType))
                                    .foregroundStyle(isContrast ? .orange : .secondary)
                                Text(rel.canonicalName)
                                    .foregroundStyle(isContrast ? .orange : .primary)
                            }
                            .font(.caption2.weight(isContrast ? .semibold : .regular))
                            .padding(.horizontal, 7)
                            .padding(.vertical, 3)
                            .background(isContrast ? Color.orange.opacity(0.12) : Color.lexoraSecondaryFill)
                            .clipShape(RoundedRectangle(cornerRadius: 6))
                        }
                    }
                }
            }
        }
        .padding(.vertical, 4)
    }
}
