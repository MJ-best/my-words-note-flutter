import SwiftUI

struct ConceptDetailView: View {
    @EnvironmentObject private var store: LexoraStore
    let nodeId: String

    @State private var detail: FfiConceptDetail?
    @State private var expandRelations: Bool = false
    @State private var showAllLanguages: Bool = false
    @State private var showingCustomPreference = false
    @State private var customLang = "ko"
    @State private var customText = ""

    var body: some View {
        Group {
            if let detail {
                let filteredCandidates = store.filteredTranslations(from: detail.translations)
                let visibleCandidates = showAllLanguages ? detail.translations : filteredCandidates
                let hiddenLanguageCount = max(0, detail.translations.count - filteredCandidates.count)

                List {
                    Section {
                        VStack(alignment: .leading, spacing: 8) {
                            HStack(spacing: 6) {
                                Text(detail.primaryDomain)
                                    .font(.caption.weight(.semibold))
                                    .padding(.horizontal, 8)
                                    .padding(.vertical, 3)
                                    .background(Color.accentColor.opacity(0.14))
                                    .clipShape(Capsule())
                                HStack(spacing: 4) {
                                    Circle()
                                        .fill(OntologyStyle.nodeColor(for: detail.nodeType))
                                        .frame(width: 6, height: 6)
                                    Text(detail.nodeType)
                                        .font(.caption.monospaced())
                                        .foregroundStyle(.secondary)
                                }
                                Spacer()
                                VerificationBadge(status: detail.verificationStatus)
                            }
                            if !detail.broaderConcepts.isEmpty {
                                ScrollView(.horizontal, showsIndicators: false) {
                                    HStack(spacing: 6) {
                                        ForEach(detail.broaderConcepts, id: \.edgeId) { parent in
                                            NavigationLink {
                                                ConceptDetailView(nodeId: parent.nodeId)
                                            } label: {
                                                Text("\(OntologyStyle.shortPredicate(parent.relationType)): \(parent.canonicalName)")
                                                    .font(.caption.weight(.medium))
                                                    .foregroundStyle(Color.accentColor)
                                            }
                                            .buttonStyle(.plain)
                                        }
                                    }
                                }
                            }
                            Text(detail.description)
                                .font(.body)
                                .textSelection(.enabled)
                        }
                        .padding(.vertical, 4)
                    }

                    if !detail.relatedConcepts.isEmpty {
                        Section {
                            ConceptEgoGraphView(detail: detail)
                                .listRowInsets(EdgeInsets(top: 4, leading: 0, bottom: 4, trailing: 0))
                                .listRowBackground(Color.clear)
                        }
                    }

                    Section {
                        ForEach(Array(visibleCandidates.enumerated()), id: \.offset) { _, tr in
                            HStack(alignment: .top, spacing: 10) {
                                VStack(alignment: .leading, spacing: 3) {
                                    HStack(spacing: 6) {
                                        Text(tr.language.uppercased())
                                            .font(.caption2.bold())
                                            .padding(.horizontal, 5)
                                            .padding(.vertical, 2)
                                            .background(Color.lexoraTertiaryFill)
                                            .clipShape(RoundedRectangle(cornerRadius: 4))
                                        Text(tr.text)
                                            .font(.body.weight(tr.isUserPreferred ? .semibold : .regular))
                                            .textSelection(.enabled)
                                        if let sit = tr.situation {
                                            Text("· \(sit)")
                                                .font(.caption)
                                                .foregroundStyle(.secondary)
                                        }
                                    }
                                    if let note = tr.note {
                                        Text(note)
                                            .font(.caption)
                                            .foregroundStyle(.secondary)
                                    }
                                }
                                Spacer()
                                Button {
                                    store.savePreference(
                                        nodeId: detail.nodeId,
                                        language: tr.language,
                                        preferredText: tr.text,
                                        domain: tr.domain,
                                        situation: tr.situation
                                    )
                                    reload()
                                } label: {
                                    Image(systemName: tr.isUserPreferred ? "star.fill" : "star")
                                        .foregroundStyle(tr.isUserPreferred ? .orange : .secondary)
                                }
                                .buttonStyle(.plain)
                                .help("Set as preferred translation")
                            }
                        }

                        if hiddenLanguageCount > 0 {
                            Button {
                                showAllLanguages.toggle()
                            } label: {
                                Text(showAllLanguages ? "선택한 언어만 보기" : "다른 언어 +\(hiddenLanguageCount)개 보기")
                                    .font(.footnote.weight(.medium))
                                    .foregroundStyle(.secondary)
                            }
                        }

                        Button {
                            customLang = InterpreterProfileHelpers.orderedLanguages(from: store.selectedLanguages).first?.rawValue ?? "ko"
                            showingCustomPreference = true
                        } label: {
                            Label("나만의 선호 표현 추가", systemImage: "plus.circle")
                                .font(.subheadline)
                        }
                    } header: {
                        HStack {
                            Text("Translation Candidates")
                            if !showAllLanguages && store.selectedLanguages.count < InterpreterLanguage.allCases.count {
                                Text("· \(InterpreterProfileHelpers.languageSummary(for: store.selectedLanguages))")
                                    .foregroundStyle(Color.accentColor)
                            }
                        }
                    }

                    if !detail.relatedConcepts.isEmpty {
                        Section {
                            ForEach(detail.relatedConcepts, id: \.edgeId) { rel in
                                NavigationLink {
                                    ConceptDetailView(nodeId: rel.nodeId)
                                } label: {
                                    VStack(alignment: .leading, spacing: 2) {
                                        HStack {
                                            Text(rel.canonicalName)
                                                .font(.subheadline.weight(.medium))
                                            Spacer()
                                            Text(rel.relationType)
                                                .font(.caption2)
                                                .foregroundStyle(.secondary)
                                        }
                                        if let note = rel.note {
                                            Text(note)
                                                .font(.caption)
                                                .foregroundStyle(.secondary)
                                        }
                                    }
                                }
                            }

                            if !expandRelations && Int(detail.totalRelationCount) > detail.relatedConcepts.count {
                                Button("Show all \(detail.totalRelationCount) relations") {
                                    expandRelations = true
                                    reload()
                                }
                                .font(.footnote.weight(.medium))
                            }
                        } header: {
                            Text("Related Concepts (\(detail.relatedConcepts.count)/\(detail.totalRelationCount))")
                        }
                    }

                    if !detail.sources.isEmpty {
                        Section("Provenance & Evidence") {
                            ForEach(detail.sources, id: \.id) { src in
                                VStack(alignment: .leading, spacing: 4) {
                                    HStack {
                                        Text(src.title)
                                            .font(.caption.weight(.semibold))
                                        Spacer()
                                        VerificationBadge(status: src.verificationStatus)
                                    }
                                    if let loc = src.location {
                                        Text(loc)
                                            .font(.caption2)
                                            .foregroundStyle(.secondary)
                                    }
                                    if let excerpt = src.excerpt {
                                        Text("\"\(excerpt)\"")
                                            .font(.caption)
                                            .foregroundStyle(.secondary)
                                            .textSelection(.enabled)
                                    }
                                    if let tr = src.translation {
                                        Text("→ \(tr)")
                                            .font(.caption)
                                            .foregroundStyle(.primary)
                                    }
                                }
                                .padding(.vertical, 2)
                            }
                        }
                    }
                }
                .lexoraInsetListStyle()
                .scrollDismissesKeyboard(.interactively)
                .navigationTitle(detail.canonicalName)
                .lexoraInlineTitle()
            } else {
                ProgressView()
            }
        }
        .onAppear { reload() }
        .sheet(isPresented: $showingCustomPreference) {
            NavigationStack {
                Form {
                    Picker("Language", selection: $customLang) {
                        Text("한국어 (ko)").tag("ko")
                        Text("English (en)").tag("en")
                        Text("Русский (ru)").tag("ru")
                        Text("日本語 (ja)").tag("ja")
                    }
                    TextField("선호 통역 표현 입력", text: $customText)
                }
                .formStyle(.grouped)
                .navigationTitle("Personal Preference")
                .toolbar {
                    ToolbarItem(placement: .cancellationAction) {
                        Button("Cancel") { showingCustomPreference = false }
                    }
                    ToolbarItem(placement: .confirmationAction) {
                        Button("Save") {
                            if let d = detail, !customText.trimmingCharacters(in: .whitespaces).isEmpty {
                                store.savePreference(
                                    nodeId: d.nodeId,
                                    language: customLang,
                                    preferredText: customText,
                                    domain: d.primaryDomain
                                )
                                customText = ""
                                showingCustomPreference = false
                                reload()
                            }
                        }
                    }
                }
            }
            #if os(macOS)
            .frame(minWidth: 380, minHeight: 220)
            #else
            .presentationDetents([.medium])
            #endif
        }
    }

    private func reload() {
        detail = store.loadConceptDetail(nodeId: nodeId, expandRelations: expandRelations)
    }
}

struct VerificationBadge: View {
    let status: String

    var color: Color {
        switch status {
        case "Verified": return .green
        case "UserPreferred": return .orange
        case "SourceDerived": return .blue
        case "Inferred": return .purple
        default: return .gray
        }
    }

    var body: some View {
        Text(status)
            .font(.caption2.weight(.semibold))
            .padding(.horizontal, 7)
            .padding(.vertical, 2)
            .background(color.opacity(0.14))
            .foregroundStyle(color)
            .clipShape(Capsule())
    }
}
