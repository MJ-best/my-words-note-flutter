import SwiftUI

struct LibraryView: View {
    @EnvironmentObject private var store: LexoraStore
    @State private var mode: FilterMode = .all

    enum FilterMode: String, CaseIterable, Identifiable {
        case all = "All"
        case graph = "Graph"
        case preferred = "Preferred ★"
        case documents = "From Docs"
        var id: String { rawValue }
    }

    var body: some View {
        NavigationStack {
            VStack(spacing: 0) {
                Picker("Filter", selection: $mode) {
                    ForEach(FilterMode.allCases) { m in
                        Text(m.rawValue).tag(m)
                    }
                }
                .pickerStyle(.segmented)
                .padding()
                .onChange(of: mode) { _, newVal in
                    if newVal != .graph {
                        store.filterLibrary(
                            domain: nil,
                            onlyPreferred: newVal == .preferred,
                            onlyFromDocs: newVal == .documents
                        )
                    }
                }

                if mode == .graph {
                    OntologyGraphExplorerView()
                } else {
                    List(store.libraryItems, id: \.nodeId) { item in
                        NavigationLink {
                            ConceptDetailView(nodeId: item.nodeId)
                        } label: {
                            HStack {
                                VStack(alignment: .leading, spacing: 3) {
                                    HStack(spacing: 6) {
                                        Circle()
                                            .fill(OntologyStyle.nodeColor(for: item.nodeType))
                                            .frame(width: 6, height: 6)
                                        Text(item.acronym ?? item.canonicalName)
                                            .font(.headline)
                                        if item.acronym != nil {
                                            Text(item.canonicalName)
                                                .font(.caption)
                                                .foregroundStyle(.secondary)
                                        }
                                    }
                                    if let pref = item.preferredTranslation {
                                        Label(pref, systemImage: "star.fill")
                                            .font(.caption)
                                            .foregroundStyle(.orange)
                                    } else if let top = item.topTranslation {
                                        Text(top)
                                            .font(.caption)
                                            .foregroundStyle(.secondary)
                                    }
                                }
                                Spacer()
                                Text(item.primaryDomain)
                                    .font(.caption2)
                                    .padding(.horizontal, 8)
                                    .padding(.vertical, 3)
                                    .background(Color.lexoraTertiaryFill)
                                    .clipShape(Capsule())
                            }
                        }
                    }
                    .listStyle(.plain)
                }
            }
            .navigationTitle("Library")
            .onAppear {
                if mode != .graph {
                    store.filterLibrary(
                        domain: nil,
                        onlyPreferred: mode == .preferred,
                        onlyFromDocs: mode == .documents
                    )
                }
            }
        }
    }
}
