import SwiftUI

/// Default Lookup screen adhering to PRD §6.1 & §8.2 (Low Cognitive Load, instant lookup)
/// across both iOS (iPhone/iPad) and macOS.
struct LookupView: View {
    @EnvironmentObject private var store: LexoraStore
    @FocusState private var searchFocused: Bool

    private let quickDomains = ["Networking", "AI / ML", "Business", "Medicine", "Law"]

    var body: some View {
        NavigationStack {
            VStack(spacing: 0) {
                HStack(spacing: 10) {
                    Image(systemName: "magnifyingglass")
                        .foregroundStyle(.secondary)
                    TextField("Search terminology, acronyms, or concepts", text: $store.query)
                        .textFieldStyle(.plain)
                        .lexoraNoAutoCapitalization()
                        .autocorrectionDisabled()
                        .focused($searchFocused)
                        .onChange(of: store.query) { _, _ in
                            store.performSearch()
                        }
                    if !store.query.isEmpty {
                        Button {
                            store.query = ""
                            store.searchHits = []
                        } label: {
                            Image(systemName: "xmark.circle.fill")
                                .foregroundStyle(.secondary)
                        }
                        .buttonStyle(.plain)
                    }
                }
                .padding(12)
                .background(Color.lexoraSecondaryBackground)
                .clipShape(RoundedRectangle(cornerRadius: 12))
                .padding(.horizontal)
                .padding(.top, 10)

                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 8) {
                        domainChip(title: "All", value: nil)
                        ForEach(quickDomains, id: \.self) { dom in
                            domainChip(title: dom, value: dom)
                        }
                    }
                    .padding(.horizontal)
                    .padding(.vertical, 10)
                }

                if store.query.trimmingCharacters(in: .whitespaces).isEmpty {
                    recentSearchesSection
                } else if store.searchHits.isEmpty {
                    ContentUnavailableView(
                        "No local match",
                        systemImage: "magnifyingglass",
                        description: Text("Import a meeting PDF in Documents or add a domain Knowledge Pack in Settings.")
                    )
                } else {
                    resultsList
                }
            }
            .navigationTitle("LEXORA")
            .lexoraInlineTitle()
            .onAppear {
                searchFocused = true
            }
            .onChange(of: store.searchFocusToken) { _, _ in
                searchFocused = true
            }
        }
    }

    private func domainChip(title: String, value: String?) -> some View {
        let isSelected = store.selectedDomain == value
        return Button {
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

    private var recentSearchesSection: some View {
        List {
            if !store.recentSearches.isEmpty {
                Section("Recent Lookups") {
                    ForEach(store.recentSearches, id: \.id) { item in
                        Button {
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
            } else {
                Section {
                    VStack(alignment: .leading, spacing: 6) {
                        Text("Instant Offline Interpreter Lookup")
                            .font(.headline)
                        Text("Try searching ECMP, RDMA, Alignment, defendant, or painkiller.")
                            .font(.footnote)
                            .foregroundStyle(.secondary)
                    }
                    .padding(.vertical, 6)
                }
            }
        }
        .lexoraInsetListStyle()
    }

    private var resultsList: some View {
        List {
            if let first = store.searchHits.first, first.polysemyCount > 1 {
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
                    LookupCardView(hit: hit)
                }
            }
        }
        .listStyle(.plain)
    }
}

struct LookupCardView: View {
    let hit: FfiSearchHit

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
            } else if let top = hit.topTranslations.first {
                Text("[\(top.language)] \(top.text)")
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(.primary)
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
