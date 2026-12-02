import SwiftUI

struct LibraryView: View {
    @EnvironmentObject private var store: LexoraStore
    @State private var mode: FilterMode = .all
    @State private var showAllDomains: Bool = false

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
                .padding(.horizontal)
                .padding(.top, 12)
                .padding(.bottom, 10)
                .onChange(of: mode) { _, _ in
                    reloadLibrary()
                }

                if !store.selectedDomains.isEmpty && mode != .graph {
                    HStack(spacing: 8) {
                        Image(systemName: "line.3.horizontal.decrease.circle")
                            .font(.caption)
                            .foregroundStyle(showAllDomains ? Color.secondary : Color.accentColor)
                        Text(showAllDomains ? "전체 분야 표시 중" : "분야: \(InterpreterProfileHelpers.domainSummary(for: store.selectedDomains))")
                            .font(.caption.weight(.medium))
                            .foregroundStyle(showAllDomains ? Color.secondary : Color.primary)
                            .lineLimit(1)
                        Spacer()
                        Button(showAllDomains ? "내 분야만" : "전체 보기") {
                            showAllDomains.toggle()
                        }
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(Color.accentColor)
                        .buttonStyle(.plain)
                    }
                    .padding(.horizontal, 14)
                    .padding(.vertical, 7)
                    .background(Color.lexoraSecondaryBackground)
                    Divider()
                }

                if mode == .graph {
                    OntologyGraphExplorerView()
                } else if store.libraryItems.isEmpty {
                    ContentUnavailableView(
                        "표시할 용어가 없습니다",
                        systemImage: "books.vertical",
                        description: Text(
                            !store.selectedDomains.isEmpty && !showAllDomains
                                ? "선택한 통역 분야에 해당하는 항목이 없습니다. 상단에서 '전체 보기'를 눌러 확인할 수 있습니다."
                                : "검색에서 ★ 선호 표현을 고정하거나 Documents 탭에서 회의 문서를 추가해 보세요."
                        )
                    )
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
            .toolbar {
                ToolbarItem(placement: .primaryAction) {
                    Button {
                        store.showingSetupSheet = true
                    } label: {
                        Image(systemName: "slider.horizontal.3")
                    }
                }
            }
            .onAppear {
                reloadLibrary()
            }
            .onChange(of: store.selectedDomains) { _, _ in
                showAllDomains = false
                reloadLibrary()
            }
            .onChange(of: showAllDomains) { _, _ in
                reloadLibrary()
            }
        }
    }

    private func reloadLibrary() {
        guard mode != .graph else { return }
        store.filterLibrary(
            domainOverride: nil,
            onlyPreferred: mode == .preferred,
            onlyFromDocs: mode == .documents,
            respectProfileDomains: !showAllDomains
        )
    }
}
